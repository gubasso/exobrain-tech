//! The list of the files that the CLI creates, and the uninstall script.
//!
//! The list stands in `$XDG_STATE_HOME/exobrain/created-files`, in the form
//! of `sha256sum`. The script comes from the template that the crate embeds.
//! It reads the list and nothing else, so its form binds both.
//!
//! [`Created::plan`] works out what changes, for the output. The caller then
//! makes its own changes, and [`Created::finish`] writes the script and the
//! list under the lock of the state folder.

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
pub type Lines = BTreeMap<PathBuf, String>;

/// The files that a run creates and deletes, and what that changes in the
/// list and the script.
#[derive(Debug)]
pub struct Created {
    new: Lines,
    gone: Vec<PathBuf>,
    /// Whether the run creates files, and with them the script.
    installs: bool,
    changes: Changes,
}

/// What a run changes in the list and the script.
#[derive(Debug)]
struct Changes {
    list: PathBuf,
    script: PathBuf,
    /// The new text of the list, where it changes.
    text: Option<String>,
    writes_script: bool,
    keeps_script: bool,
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

/// The folder in the state folder, which also holds the saves.
pub(crate) fn state_folder() -> Result<PathBuf, Error> {
    own_folder("XDG_STATE_HOME", ".local/state")
}

/// The folder in the data folder.
pub(crate) fn data_folder() -> Result<PathBuf, Error> {
    own_folder("XDG_DATA_HOME", ".local/share")
}

impl Created {
    /// Plan the list for a run that writes each file of `new` and deletes
    /// each one of `gone`. It changes nothing.
    ///
    /// # Errors
    ///
    /// A list with another form, or a file that cannot be read.
    pub fn plan(new: Lines, gone: Vec<PathBuf>) -> Result<Self, Error> {
        let changes = Changes::find(&new, &gone, true)?;
        Ok(Self {
            new,
            gone,
            installs: true,
            changes,
        })
    }

    /// Plan the list for a run that only deletes each file of `gone`. Where no
    /// list exists, it makes none.
    ///
    /// # Errors
    ///
    /// The same as for [`Created::plan`].
    pub fn plan_removal(gone: Vec<PathBuf>) -> Result<Self, Error> {
        let new = Lines::new();
        let changes = Changes::find(&new, &gone, false)?;
        Ok(Self {
            new,
            gone,
            installs: false,
            changes,
        })
    }

    /// Each file that [`Created::finish`] writes.
    pub fn writes(&self) -> impl Iterator<Item = &Path> {
        let changes = &self.changes;
        let script = changes.writes_script.then_some(changes.script.as_path());
        let list = changes.text.as_ref().map(|_| changes.list.as_path());
        script.into_iter().chain(list)
    }

    /// The script, where somebody edited it and it stays.
    #[must_use]
    pub fn kept(&self) -> Option<&Path> {
        let changes = &self.changes;
        changes.keeps_script.then_some(changes.script.as_path())
    }

    /// Write the script, and then the list that names it. The caller made its
    /// own changes before.
    ///
    /// Another command can change the list at the same time. So this takes the
    /// lock of the state folder and reads the list again.
    ///
    /// # Errors
    ///
    /// The first write that fails. The next run repeats it.
    pub fn finish(&self) -> Result<(), Error> {
        if self.writes().next().is_none() {
            return Ok(());
        }
        let state = state_folder()?;
        fs::create_dir_all(&state).map_err(|e| failed("create", &state, e))?;
        let _lock = fs::File::open(&state)
            .and_then(|lock| lock.lock().map(|()| lock))
            .map_err(|e| failed("lock", &state, e))?;
        let changes = Changes::find(&self.new, &self.gone, self.installs)?;
        if changes.writes_script {
            let temporary = changes.script.with_extension("tmp");
            write_whole(&changes.script, &temporary, &script_text(), 0o755)?;
        }
        if let Some(text) = &changes.text {
            let temporary = changes.list.with_file_name(TEMPORARY);
            write_whole(&changes.list, &temporary, text, 0o644)?;
        }
        Ok(())
    }
}

impl Changes {
    fn find(new: &Lines, gone: &[PathBuf], installs: bool) -> Result<Self, Error> {
        let list = state_folder()?.join("created-files");
        let script = data_folder()?.join("uninstall.sh");
        let mut changes = Self {
            list,
            script,
            text: None,
            writes_script: false,
            keeps_script: false,
        };
        let before = match fs::read_to_string(&changes.list) {
            Ok(text) => Some(text),
            Err(e) if e.kind() == ErrorKind::NotFound && !installs => return Ok(changes),
            Err(e) if e.kind() == ErrorKind::NotFound => None,
            Err(e) => return Err(failed("read", &changes.list, e)),
        };
        let mut lines = parse(before.as_deref().unwrap_or_default()).ok_or_else(|| {
            Error::Landing(format!(
                "{} is no list of created files; move it away, and run the command again",
                changes.list.display()
            ))
        })?;
        if installs {
            let wanted = digest(script_text().as_bytes());
            let found = checksum(&changes.script)?;
            let is_own = [Some(&wanted), lines.get(&changes.script)].contains(&found.as_ref());
            changes.keeps_script = found.is_some() && !is_own;
            changes.writes_script = !changes.keeps_script && found.as_ref() != Some(&wanted);
            if !changes.keeps_script {
                lines.insert(changes.script.clone(), wanted);
            }
        }
        // A listed file that is absent has nothing left to remove.
        lines.retain(|path, _| {
            let is_there = path.symlink_metadata().is_ok();
            !gone.contains(path) && (is_there || changes.writes_script && *path == changes.script)
        });
        lines.extend(new.clone());
        let text = render(&lines)?;
        changes.text = (before.as_ref() != Some(&text)).then_some(text);
        Ok(changes)
    }
}

/// The checksum of the file at `path`, or nothing where there is none. The
/// one of a link or a folder is empty, so it matches no other.
fn checksum(path: &Path) -> Result<Option<String>, Error> {
    match fs::symlink_metadata(path) {
        Ok(about) if about.is_file() => fs::read(path)
            .map(|bytes| Some(digest(&bytes)))
            .map_err(|e| failed("read", path, e)),
        Ok(_) => Ok(Some(String::new())),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(e) => Err(failed("read", path, e)),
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
