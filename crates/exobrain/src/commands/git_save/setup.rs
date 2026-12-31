//! `setup`: put the script in front of git, and take it back.
//!
//! It owns the script and, until somebody edits it, the user file that it
//! wrote. The first line of that file holds the checksum of the rest. An
//! edited script leaves its place too, because it stops each git call once
//! exobrain is gone. Its text moves to the state folder.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs::Permissions;
use std::io::{IsTerminal as _, Write as _};
use std::os::unix::fs::{OpenOptionsExt as _, PermissionsExt as _};
use std::path::{Path, PathBuf};

use serde::Serialize;
use sha2::{Digest as _, Sha256};

use super::config::{Config, Entry, home, line_for, quoted, user_file};
use super::git::{Places, SCRIPT_MARK, is_script, on_path};
use super::run::locate;
use crate::cli::git_save::SetupArgs;
use crate::created::{self, Created};
use crate::error::{Failure, Kind};
use crate::output::{self, json};

/// The exit code of a setup whose folder is still off, or that kept an edited
/// uninstall script.
const UNDONE: u8 = 1;

/// Each text of the script that a release wrote, for the paths of its exobrain
/// and of its git.
/// If a change of the text breaks the test that holds its bytes, keep the old
/// text here as a second entry. An old script then still counts as unedited.
const TEXTS: [fn(&Path, &Path) -> String; 2] = [script_text, script_text_4_2_0];

/// The name of an edited script in the state folder.
const EDITED: &str = "edited-git";

/// The text of a new user file.
const EXAMPLE: &str = include_str!("../../../git-save.example.toml");

/// The first words of a user file that `setup` wrote.
const OWN: &str = "# exobrain git-save setup wrote this file, and removes it while this checksum \
    of the rest is right: ";

#[derive(Serialize)]
struct Object<'a> {
    dry_run: bool,
    on: bool,
    changed: Vec<Changed<'a>>,
    lines: &'a [String],
    kept: &'a [Kept],
}

/// A file that the user must look at, and that stays as it is.
#[derive(Serialize)]
struct Kept {
    path: PathBuf,
    reason: String,
    /// The same for a person.
    #[serde(skip)]
    note: String,
}

#[derive(Serialize)]
struct Changed<'a> {
    path: &'a Path,
    action: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    to: Option<&'a Path>,
}

/// One change of a file.
struct Change {
    path: PathBuf,
    action: Action,
}

enum Action {
    /// Write this text, with these permissions.
    Write(String, u32),
    Delete,
    /// Move the file to this new path.
    Move(PathBuf),
    /// Copy the file to this new path. The next change replaces the file, so
    /// each call of git finds a script.
    Copy(PathBuf),
}

/// Run `exobrain git-save setup`.
pub(super) fn setup(args: &SetupArgs) -> Result<u8, Failure> {
    let script = script_path()?;
    let config = Config::load();
    if config.as_ref().is_ok_and(|config| config.file.is_none()) {
        let message = "no home folder: HOME is not set";
        return Err(Failure::new(Kind::BadUsage, message));
    }
    match config {
        // A fault in the user file does not keep the script in its place.
        Err(failure) if args.remove && !args.local => {
            remove(args, &script, &Config::empty()?, Some(&failure))
        }
        config if args.remove => remove(args, &script, &config?, None),
        config => install(args, &script, &config?),
    }
}

/// The path of the script.
pub(super) fn script_path() -> Result<PathBuf, Failure> {
    created::data_folder()
        .map(|folder| folder.join("git-save/bin/git"))
        .map_err(|_| Failure::new(Kind::BadUsage, "no home folder: HOME is not set"))
}

/// Whether the script, or another file, stands in the place of the script.
pub fn has_script() -> bool {
    script_path().is_ok_and(|script| script.symlink_metadata().is_ok())
}

/// Take the automatic save back for `exobrain uninstall`, or only show the
/// changes. Returns whether there is one.
pub fn uninstall(dry_run: bool) -> Result<bool, Failure> {
    let script = script_path()?;
    let file = user_file().unwrap_or_default();
    // That file can call exobrain too, and only its owner knows.
    if has_script() && !is_script(&script) {
        return Err(another_file(&script));
    }
    let changes = is_script(&script) || is_unchanged(&file);
    if changes || file.exists() {
        setup(&SetupArgs {
            folder: None,
            local: false,
            remove: true,
            yes: !dry_run,
            dry_run,
            json: false,
        })?;
    }
    Ok(changes)
}

/// The folder of the call, as a line of `folders`.
fn wanted(args: &SetupArgs) -> Result<(PathBuf, String), Failure> {
    let folder = if args.local {
        let at = locate(&[]).ok_or_else(|| {
            Failure::new(
                Kind::NotARepository,
                "the current folder is in no git repository",
            )
            .next("run the command in the project, or name a folder with --folder")
        })?;
        at.folder
    } else {
        let named = args.folder.clone().or_else(|| {
            let folder = ask("The folder of all projects, such as ~/Projects: ")?;
            Some(match (folder.strip_prefix("~/"), home()) {
                (Some(below), Some(home)) => home.join(below),
                _ => PathBuf::from(folder),
            })
        });
        let named = named.ok_or_else(|| {
            Failure::new(Kind::BadUsage, "the call names no folder")
                .next("name one with --folder <path>, or the current project with --local")
        })?;
        let real = named.canonicalize().map_err(|e| no_folder(&named, &e))?;
        if !real.is_dir() {
            return Err(no_folder(&named, &"it is no folder"));
        }
        real
    };
    let line = line_for(&folder, home().as_deref())
        .ok_or_else(|| no_folder(&folder, &"its name is no UTF-8, so no file can name it"))?;
    Ok((folder, line))
}

fn no_folder(folder: &Path, why: &impl ToString) -> Failure {
    Failure::new(Kind::BadUsage, "the folder cannot be used")
        .at(&folder.display())
        .because(why)
}

fn install(args: &SetupArgs, script: &Path, config: &Config) -> Result<u8, Failure> {
    let (folder, line) = wanted(args)?;
    if script.exists() && !is_script(script) {
        return Err(another_file(script));
    }
    let program = on_path("exobrain").map_or_else(std::env::current_exe, Ok);
    let program = program.map_err(|e| Failure::folder(Path::new("exobrain"), &e))?;
    if program.starts_with(crate::variables::store_dir().value) {
        let message = "exobrain is on the PATH only by its path in the Nix store";
        return Err(Failure::new(Kind::BadUsage, message)
            .at(&program.display())
            .because(&"a clean-up of the store can delete that path, and git then fails")
            .next("install exobrain in a profile, and put the profile first on the PATH"));
    }
    let mut changes = Vec::new();
    let git = Places::find(true).git_to_record();
    if git.is_none() {
        output::note(
            "exobrain git-save: the script names no git, because the PATH holds none that stays; \
            git then fails where the PATH holds only the script",
        );
    }
    let text = script_text(&program, &git.unwrap_or_default());
    let created = Created::plan(
        BTreeMap::from([(script.to_path_buf(), checksum(&text))]),
        Vec::new(),
    )?;
    if std::fs::read_to_string(script).ok().as_ref() != Some(&text) {
        let edited = free_name(script)?;
        changes.extend(edited.map(|to| Change {
            path: script.to_path_buf(),
            action: Action::Copy(to),
        }));
        changes.push(Change {
            path: script.to_path_buf(),
            action: Action::Write(text, 0o755),
        });
    }
    let file = config.file.clone().unwrap_or_default();
    let is_absent = file.symlink_metadata().is_err();
    let on = is_absent || config.folder(&folder).is_some_and(Entry::adds);
    if is_absent {
        changes.push(Change {
            path: file.clone(),
            action: Action::Write(file_text(&line), 0o644),
        });
    }
    let lines = match (on, config.folders.is_empty()) {
        (true, _) => Vec::new(),
        (false, true) => vec![format!("folders = [{}]", quoted(&line))],
        (false, false) => vec![format!("{},", quoted(&line))],
    };
    apply(args, &changes, Some(&created))?;
    let mut after = String::new();
    if let Some(line) = lines.first() {
        let place = if config.folders.is_empty() {
            "at the top"
        } else {
            "at the end of folders"
        };
        let _ = writeln!(
            after,
            "add this line {place} in {}:\n{line}",
            file.display()
        );
    }
    let bin = script.parent().unwrap_or(script).display().to_string();
    let _ = writeln!(
        after,
        "add this line to the profile of your shell, after each other line for the PATH:\n\
        export PATH=\"{}:$PATH\"",
        in_double_quotes(&bin)
    );
    let kept = created.kept().map(|path| Kept {
        path: path.to_path_buf(),
        reason: "it is edited".to_owned(),
        note: format!(
            "{} is edited and stays; to take the current one, move it away and run the command \
            again",
            path.display()
        ),
    });
    let kept: Vec<Kept> = kept.into_iter().collect();
    let done = on && kept.is_empty();
    report(args, on, &changes, Some(&created), &lines, &kept, &after);
    Ok(if done { 0 } else { UNDONE })
}

/// `fault` is the error of a user file that no configuration comes from.
fn remove(
    args: &SetupArgs,
    script: &Path,
    config: &Config,
    fault: Option<&Failure>,
) -> Result<u8, Failure> {
    let own = if args.local {
        Some(wanted(args)?)
    } else {
        None
    };
    let is_own = |value: &str| {
        let own = own.as_ref().map(|(_, line)| line.trim_end_matches('/'));
        own.is_none_or(|own| own == value.trim_end_matches('/'))
    };
    let values = || config.folders.iter().map(|line| line.value.value.as_str());
    let others = config
        .folders
        .iter()
        .any(|line| line.value.adds() && !is_own(&line.value.value));
    let mut changes = Vec::new();
    let delete = |path: &Path| Change {
        path: path.to_path_buf(),
        action: Action::Delete,
    };
    let created = if !others && is_script(script) {
        changes.push(Change {
            path: script.to_path_buf(),
            action: free_name(script)?.map_or(Action::Delete, Action::Move),
        });
        Some(Created::plan_removal(vec![script.to_path_buf()])?)
    } else {
        None
    };
    let file = config.file.clone().unwrap_or_default();
    let unchanged = !others && is_unchanged(&file);
    if unchanged {
        changes.push(delete(&file));
    }
    let on = !unchanged
        && match &own {
            Some((folder, _)) => config.folder(folder).is_some_and(Entry::adds),
            None => config.folders.iter().any(|line| line.value.adds()),
        };
    // The line that keeps the save on here with no line of the project.
    let above = own.as_ref().filter(|_| on).and_then(|(folder, own)| {
        let mut lines = config.folders.iter().rev();
        let last = lines.find(|line| !is_own(&line.value.value) && line.covers(folder));
        Some((&last.filter(|line| line.value.adds())?.value, own))
    });
    let lines: Vec<String> = match above {
        Some((_, own)) => vec![format!("{},", quoted(&format!("!{own}")))],
        None if unchanged => Vec::new(),
        None => values().filter(|value| is_own(value)).map(quoted).collect(),
    };
    apply(args, &changes, created.as_ref())?;
    if !args.dry_run {
        // Each of these folders goes only where it is empty.
        for folder in script.ancestors().skip(1).take(3).chain(file.parent()) {
            let _ = std::fs::remove_dir(folder);
        }
    }
    let mut after = String::new();
    if let Some((line, _)) = above {
        let _ = writeln!(
            after,
            "the automatic save stays on in this project, by {} in {}\n\
            to switch it off here, add this line at the end of folders:",
            quoted(&line.value),
            line.place()
        );
    } else if !lines.is_empty() {
        let _ = writeln!(
            after,
            "take these lines out of folders in {}:",
            file.display()
        );
    }
    if !lines.is_empty() {
        for line in &lines {
            let _ = writeln!(after, "{line}");
        }
    }
    if !others {
        after.push_str("take the line for the PATH out of the profile of your shell\n");
    }
    let kept: Vec<Kept> = [
        fault
            .filter(|_| !unchanged)
            .map(|fault| faulty(file, fault)),
        (!others && created.is_none() && script.symlink_metadata().is_ok())
            .then(|| foreign(script)),
    ]
    .into_iter()
    .flatten()
    .collect();
    report(args, on, &changes, created.as_ref(), &lines, &kept, &after);
    Ok(0)
}

/// A user file with an error, which `--remove` leaves.
fn faulty(path: PathBuf, fault: &Failure) -> Kept {
    let parts = [&fault.place, &fault.why].into_iter().flatten();
    Kept {
        path,
        reason: parts.fold(fault.message.clone(), |reason, part| {
            format!("{reason}: {part}")
        }),
        note: format!("the user file stays, and its lines cannot be named: {fault}"),
    }
}

/// A file in place of the script that `setup` did not write.
fn foreign(script: &Path) -> Kept {
    Kept {
        path: script.to_path_buf(),
        reason: "`setup` did not write it".to_owned(),
        note: format!(
            "{} stays, because `setup` did not write it; look at that file, and move it away if \
            it calls exobrain",
            script.display()
        ),
    }
}

fn another_file(path: &Path) -> Failure {
    Failure::new(
        Kind::StateFolder,
        "another file stands in place of the script",
    )
    .at(&path.display())
    .next("look at that file, and move it away")
}

/// The new path for an edited script. An unedited one needs none, and equals a
/// text of `TEXTS` for the path that stands in it.
fn free_name(script: &Path) -> Result<Option<PathBuf>, Failure> {
    let bytes = match std::fs::read(script) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        bytes => bytes.map_err(|e| Failure::folder(script, &e))?,
    };
    let is_unedited = std::str::from_utf8(&bytes).is_ok_and(|text| {
        let program = path_in(text, "exobrain").unwrap_or_default();
        let git = path_in(text, "git").unwrap_or_default();
        TEXTS.iter().any(|known| known(&program, &git) == text)
    });
    if is_unedited {
        return Ok(None);
    }
    let state = created::state_folder()?;
    let names = (2..).map(|number| format!("{EDITED}-{number}"));
    let mut names = std::iter::once(EDITED.to_owned()).chain(names);
    // A run that stopped can have left the same text there.
    Ok(names.find_map(|name| {
        let path = state.join(name);
        let is_free = path.symlink_metadata().is_err() || holds(&path, &bytes);
        is_free.then_some(path)
    }))
}

/// Each edited script that a removal moved into the state folder.
pub(super) fn moved_scripts() -> Result<Vec<PathBuf>, Failure> {
    let is_moved = |path: &PathBuf| {
        let name = path.file_name().unwrap_or_default();
        name.as_encoded_bytes().starts_with(EDITED.as_bytes())
    };
    let paths = super::paths_in(&created::state_folder()?)?;
    Ok(paths.into_iter().filter(is_moved).collect())
}

/// Whether the file at `path` has this content.
fn holds(path: &Path, bytes: &[u8]) -> bool {
    std::fs::read(path).is_ok_and(|found| found == bytes)
}

/// The git that a script names.
pub(super) fn git_in(script: &str) -> Option<PathBuf> {
    path_in(script, "git").filter(|git| git.is_absolute())
}

/// The path in the line `<name>='<path>'` of a script.
fn path_in(script: &str, name: &str) -> Option<PathBuf> {
    let (_, rest) = script.split_once(&format!("\n{name}='"))?;
    let (path, _) = rest.split_once("'\n")?;
    Some(PathBuf::from(path.replace(r"'\''", "'")))
}

/// A path inside single quotes of a shell.
fn in_quotes(path: &Path) -> String {
    path.to_string_lossy().replace('\'', r"'\''")
}

/// The script. It holds the path of a git, and names itself to exobrain.
fn script_text(program: &Path, git: &Path) -> String {
    let git = format!(
        "# exobrain reads this path where the PATH holds no other git.\ngit='{}'\n",
        in_quotes(git)
    );
    let name = "    export EXOBRAIN_GIT_SAVE_SCRIPT=\"$0\"\n";
    script_with(program, &git, name)
}

/// The script of release 4.2.0.
fn script_text_4_2_0(program: &Path, _: &Path) -> String {
    script_with(program, "", "")
}

/// The script with these lines about git. It says so where its exobrain is
/// gone.
fn script_with(program: &Path, git: &str, name: &str) -> String {
    let program = in_quotes(program);
    format!(
        r#"#!/bin/sh
{SCRIPT_MARK}
# It makes a save before a git command that can lose work.
exobrain='{program}'
{git}if [ -x "$exobrain" ]; then
{name}    exec "$exobrain" git-save run -- "$@"
fi
{{
    echo "exobrain git-save: $exobrain is gone, so git did not run"
    echo "  where: $0"
    echo "  hint:  install exobrain again, or delete the file above"
}} >&2
exit 127
"#
    )
}

fn file_text(line: &str) -> String {
    let text = EXAMPLE.replace(r#"["~/Projects/"]"#, &format!("[{}]", quoted(line)));
    format!("{OWN}{}\n{text}", checksum(&text))
}

fn checksum(text: &str) -> String {
    let digest = Sha256::digest(text);
    digest.iter().fold(String::new(), |mut hex, byte| {
        let _ = write!(hex, "{byte:02x}");
        hex
    })
}

/// Whether `setup` wrote the user file, and nobody edited it.
fn is_unchanged(file: &Path) -> bool {
    let text = std::fs::read_to_string(file).unwrap_or_default();
    let own = text
        .strip_prefix(OWN)
        .and_then(|rest| rest.split_once('\n'));
    !file.is_symlink() && own.is_some_and(|(sum, rest)| sum == checksum(rest))
}

/// A text inside double quotes of a shell.
fn in_double_quotes(text: &str) -> String {
    let mut quoted = String::new();
    for c in text.chars() {
        if matches!(c, '"' | '\\' | '$' | '`') {
            quoted.push('\\');
        }
        quoted.push(c);
    }
    quoted
}

/// Read one line from the terminal, where there is one.
pub fn ask(question: &str) -> Option<String> {
    if !std::io::stdin().is_terminal() {
        return None;
    }
    let _ = write!(std::io::stderr(), "{question}");
    let mut answer = String::new();
    std::io::stdin().read_line(&mut answer).ok()?;
    Some(answer.trim().to_owned()).filter(|answer| !answer.is_empty())
}

/// Make the changes after a yes.
fn apply(args: &SetupArgs, changes: &[Change], created: Option<&Created>) -> Result<(), Failure> {
    let lists: Vec<&Path> = created
        .iter()
        .flat_map(|created| created.writes())
        .collect();
    if args.dry_run || (changes.is_empty() && lists.is_empty()) {
        return Ok(());
    }
    if !args.yes {
        for change in changes {
            output::note(&format!("will {}", change.line(change.action.verb())));
        }
        for path in lists {
            output::note(&format!("will write {}", path.display()));
        }
        let answer = ask("Make these changes? [y/N] ").unwrap_or_default();
        if !matches!(answer.as_str(), "y" | "Y" | "yes") {
            return Err(
                Failure::new(Kind::BadUsage, "nothing changed, because no yes came")
                    .next("--yes makes the changes with no question"),
            );
        }
    }
    for change in changes {
        change.make()?;
    }
    created.map_or(Ok(()), |created| Ok(created.finish()?))
}

impl Action {
    const fn verb(&self) -> &'static str {
        match self {
            Self::Write(..) => "write",
            Self::Delete => "delete",
            Self::Move(_) | Self::Copy(_) => "move",
        }
    }

    const fn past(&self) -> &'static str {
        match self {
            Self::Write(..) => "wrote",
            Self::Delete => "deleted",
            Self::Move(_) | Self::Copy(_) => "moved",
        }
    }
}

impl Change {
    /// The change in one line, which starts with `verb`.
    fn line(&self, verb: &str) -> String {
        let path = self.path.display();
        match &self.action {
            Action::Move(to) | Action::Copy(to) => {
                format!("{verb} {path}, which is edited, to {}", to.display())
            }
            _ => format!("{verb} {path}"),
        }
    }

    fn make(&self) -> Result<(), Failure> {
        let done = match &self.action {
            Action::Write(text, mode) => self.write(text, *mode),
            Action::Delete => std::fs::remove_file(&self.path),
            Action::Move(to) | Action::Copy(to) => {
                let deletes = matches!(self.action, Action::Move(_));
                copy_file(&self.path, to, deletes).map_err(|e| {
                    Failure::new(Kind::StateFolder, "the edited script cannot move")
                        .at(&to.display())
                        .because(&e)
                        .next("make sure that you can write there, and run the command again")
                })?;
                Ok(())
            }
        };
        done.map_err(|e| {
            Failure::folder(&self.path, &e)
                .next("make sure that you can write there, and run the command again")
        })
    }

    fn write(&self, text: &str, mode: u32) -> std::io::Result<()> {
        std::fs::create_dir_all(self.path.parent().unwrap_or(&self.path))?;
        // A rename replaces the file at once, so each call of git finds one.
        let new = self.path.with_extension("new");
        std::fs::write(&new, text)?;
        std::fs::set_permissions(&new, Permissions::from_mode(mode))?;
        std::fs::rename(&new, &self.path)
    }
}

/// Copy a file to a free path, and then delete it where `deletes` is set. A
/// rename fails between two disks. The copy is not executable.
fn copy_file(from: &Path, to: &Path, deletes: bool) -> std::io::Result<()> {
    let bytes = std::fs::read(from)?;
    if !holds(to, &bytes) {
        std::fs::create_dir_all(to.parent().unwrap_or(to))?;
        let mut copy = std::fs::File::options()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(to)?;
        let written = copy.write_all(&bytes).and_then(|()| copy.sync_all());
        let whole = written.and_then(|()| {
            let error = || std::io::Error::other("the copy is not complete");
            holds(to, &bytes).then_some(()).ok_or_else(error)
        });
        if whole.is_err() {
            let _ = std::fs::remove_file(to);
            return whole;
        }
    }
    if deletes {
        std::fs::remove_file(from)?;
    }
    Ok(())
}

fn report(
    args: &SetupArgs,
    on: bool,
    changes: &[Change],
    created: Option<&Created>,
    lines: &[String],
    kept: &[Kept],
    after: &str,
) {
    let lists: Vec<&Path> = created
        .iter()
        .flat_map(|created| created.writes())
        .collect();
    if args.json {
        let made = changes.iter().map(|change| Changed {
            path: &change.path,
            action: change.action.verb(),
            to: match &change.action {
                Action::Move(to) | Action::Copy(to) => Some(to),
                _ => None,
            },
        });
        let made = made.chain(lists.iter().map(|path| Changed {
            path,
            action: "write",
            to: None,
        }));
        output::result(&json(Object {
            dry_run: args.dry_run,
            on,
            changed: made.collect(),
            lines,
            kept,
        }));
        return;
    }
    let mut text = String::new();
    for change in changes {
        let _ = if args.dry_run {
            writeln!(text, "will {}", change.line(change.action.verb()))
        } else {
            writeln!(text, "{}", change.line(change.action.past()))
        };
    }
    let write = if args.dry_run { "will write" } else { "wrote" };
    for path in &lists {
        let _ = writeln!(text, "{write} {}", path.display());
    }
    if changes.is_empty() && lists.is_empty() && lines.is_empty() {
        text.push_str("nothing to change\n");
    }
    output::result(&(text + after));
    for Kept { note, .. } in kept {
        output::note(&format!("exobrain git-save: {note}"));
    }
}
