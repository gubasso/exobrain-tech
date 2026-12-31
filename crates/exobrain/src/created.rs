//! The list of the files that the CLI creates, and the uninstall script.
//!
//! The list stands in `$XDG_STATE_HOME/exobrain/created-files`, in the form
//! of `sha256sum`. The script comes from the template that the crate embeds.
//! It reads the list and nothing else, so its form binds both.
//!
//! [`Created::open`] holds the lock of the state folder and works out what
//! changes. The caller then makes its own changes, and [`Created::finish`]
//! writes the script and the list.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use crate::error::Error;
use crate::landing::{digest, write_whole};

/// The name of the folders and of the program.
const NAME: &str = "exobrain";

/// The uninstall script of exobrain, for the name in it.
const TEMPLATE: &str = include_str!("../uninstall.template");

/// The one name of a temporary file. The lock covers it.
const TEMPORARY: &str = ".created-files.tmp";

/// Each listed file with its checksum.
type Lines = BTreeMap<PathBuf, String>;

/// The list and the script, under the lock, with the changes to come.
#[derive(Debug)]
pub struct Created {
    list: PathBuf,
    script: PathBuf,
    /// The new text of the list, where it changes.
    text: Option<String>,
    writes_script: bool,
    keeps_script: bool,
    _lock: fs::File,
}

/// The home as the environment names it. The script compares each path of the
/// list with this text, so a link in it stays a link.
pub(crate) fn home() -> Option<PathBuf> {
    folder("HOME")
}

/// The absolute folder that `variable` names, with no slash at its end.
fn folder(variable: &str) -> Option<PathBuf> {
    let value = std::env::var_os(variable).map(PathBuf::from)?;
    // `components` drops the slash at the end.
    value.is_absolute().then(|| value.components().collect())
}

/// The folder of exobrain below the XDG folder `variable`, as the script
/// finds it.
fn own_folder(variable: &str, default: &str) -> Result<PathBuf, Error> {
    folder(variable)
        .or_else(|| Some(home()?.join(default)))
        .map(|folder| folder.join(NAME))
        .ok_or_else(|| Error::Landing("HOME is not an absolute path".to_owned()))
}

fn script_text() -> String {
    TEMPLATE.replacen("{{name}}", NAME, 1)
}

impl Created {
    /// Work out the list after a run that writes each file of `new` and
    /// deletes each one of `gone`. It changes neither the list nor the script.
    ///
    /// # Errors
    ///
    /// A list with another form, or a folder that cannot be used.
    pub fn open(new: Lines, gone: &[PathBuf]) -> Result<Self, Error> {
        let state = own_folder("XDG_STATE_HOME", ".local/state")?;
        fs::create_dir_all(&state).map_err(|e| failed("create", &state, e))?;
        let script = own_folder("XDG_DATA_HOME", ".local/share")?.join("uninstall.sh");
        Self::read(&state, script, new, gone, true)
    }

    /// Work out the list after a run that deletes each file of `gone`. There
    /// is nothing to do where no list exists.
    ///
    /// # Errors
    ///
    /// The same as for [`Created::open`].
    pub fn open_to_remove(gone: &[PathBuf]) -> Result<Option<Self>, Error> {
        let state = own_folder("XDG_STATE_HOME", ".local/state")?;
        let script = own_folder("XDG_DATA_HOME", ".local/share")?.join("uninstall.sh");
        if state.join("created-files").symlink_metadata().is_err() {
            return Ok(None);
        }
        Self::read(&state, script, Lines::new(), gone, false).map(Some)
    }

    fn read(
        state: &Path,
        script: PathBuf,
        new: Lines,
        gone: &[PathBuf],
        installs: bool,
    ) -> Result<Self, Error> {
        let lock = fs::File::open(state)
            .and_then(|lock| lock.lock().map(|()| lock))
            .map_err(|e| failed("lock", state, e))?;
        let list = state.join("created-files");
        let before = match fs::read_to_string(&list) {
            Ok(text) => Some(text),
            Err(e) if e.kind() == ErrorKind::NotFound => None,
            Err(e) => return Err(failed("read", &list, e)),
        };
        let mut lines = parse(before.as_deref().unwrap_or_default()).ok_or_else(|| {
            Error::Landing(format!(
                "{} is no list of created files; move it away, and run the command again",
                list.display()
            ))
        })?;
        let (mut writes_script, mut keeps_script) = (false, false);
        if installs {
            let wanted = digest(script_text().as_bytes());
            let found = match fs::symlink_metadata(&script) {
                Ok(meta) if meta.is_file() => {
                    let bytes = fs::read(&script).map_err(|e| failed("read", &script, e))?;
                    Some(digest(&bytes))
                }
                Ok(_) => Some(String::new()),
                Err(e) if e.kind() == ErrorKind::NotFound => None,
                Err(e) => return Err(failed("read", &script, e)),
            };
            let is_wanted = found.as_ref() == Some(&wanted);
            keeps_script = !is_wanted && found.is_some() && found.as_ref() != lines.get(&script);
            writes_script = !is_wanted && !keeps_script;
            if !keeps_script {
                lines.insert(script.clone(), wanted);
            }
        }
        // A listed file that is absent has nothing left to remove.
        lines.retain(|path, _| {
            !gone.contains(path)
                && (path.symlink_metadata().is_ok() || (writes_script && *path == script))
        });
        lines.extend(new);
        let text = render(&lines)?;
        Ok(Self {
            list,
            script,
            text: (before.as_ref() != Some(&text)).then_some(text),
            writes_script,
            keeps_script,
            _lock: lock,
        })
    }

    /// Each file that [`Created::finish`] writes.
    pub fn writes(&self) -> impl Iterator<Item = &Path> {
        let script = self.writes_script.then_some(self.script.as_path());
        let list = self.text.as_ref().map(|_| self.list.as_path());
        script.into_iter().chain(list)
    }

    /// The script, where somebody edited it and it stays.
    #[must_use]
    pub fn kept(&self) -> Option<&Path> {
        self.keeps_script.then_some(self.script.as_path())
    }

    /// Write the script, and then the list that names it.
    ///
    /// # Errors
    ///
    /// The first write that fails. The next run repeats it.
    pub fn finish(self) -> Result<(), Error> {
        if self.writes_script {
            let temporary = self.script.with_extension("tmp");
            write_whole(&self.script, &temporary, &script_text(), 0o755)?;
        }
        if let Some(text) = &self.text {
            write_whole(
                &self.list,
                &self.list.with_file_name(TEMPORARY),
                text,
                0o644,
            )?;
        }
        Ok(())
    }
}

fn failed(verb: &str, path: &Path, source: std::io::Error) -> Error {
    Error::Io {
        what: format!("{verb} {}", path.display()),
        source,
    }
}

/// Read the list, or nothing where one line has another form.
fn parse(text: &str) -> Option<Lines> {
    let line = |line: &str| {
        let (sum, path) = line.split_once("  ")?;
        let is_sum = sum.len() == 64 && sum.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'));
        (is_sum && !path.is_empty()).then(|| (PathBuf::from(path), sum.to_owned()))
    };
    text.lines().map(line).collect()
}

/// The text of the list. The script refuses a list with a control character,
/// so a path with one stops the run.
fn render(lines: &Lines) -> Result<String, Error> {
    let mut text = String::new();
    for (path, sum) in lines {
        let shown = path
            .to_str()
            .filter(|path| !path.contains(char::is_control))
            .ok_or_else(|| {
                Error::Landing(format!(
                    "the list of created files cannot hold the path {}",
                    path.display()
                ))
            })?;
        let _ = writeln!(text, "{sum}  {shown}");
    }
    Ok(text)
}
