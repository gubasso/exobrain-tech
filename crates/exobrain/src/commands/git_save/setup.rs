//! `setup`: put the script in front of git, and take it back.
//!
//! It owns the script and, until somebody edits it, the user file that it
//! wrote. The first line of that file holds the checksum of the rest.

use std::fmt::Write as _;
use std::fs::Permissions;
use std::io::{IsTerminal as _, Write as _};
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};

use serde::Serialize;
use sha2::{Digest as _, Sha256};

use super::config::{Config, Entry, folder_in, home, line_for, quoted};
use super::git::{SCRIPT_MARK, is_script, on_path};
use super::run::locate;
use crate::cli::git_save::SetupArgs;
use crate::error::{Failure, Kind};
use crate::output::{self, json};

/// The exit code of a setup whose folder is still off.
const OFF: u8 = 1;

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
}

#[derive(Serialize)]
struct Changed<'a> {
    path: &'a Path,
    action: &'static str,
}

/// A file to write, or to delete where there is no text.
struct Change {
    path: PathBuf,
    text: Option<String>,
    mode: u32,
}

/// Run `exobrain git-save setup`.
pub(super) fn setup(args: &SetupArgs) -> Result<u8, Failure> {
    let script = folder_in("XDG_DATA_HOME")
        .or_else(|| Some(folder_in("HOME")?.join(".local/share")))
        .map(|folder| folder.join("exobrain/git-save/bin/git"));
    let config = Config::load();
    let file = config.as_ref().ok().and_then(|config| config.file.clone());
    let (Some(script), false) = (script, config.is_ok() && file.is_none()) else {
        let message = "no home folder: HOME is not set";
        return Err(Failure::new(Kind::BadUsage, message));
    };
    if args.remove {
        remove(args, &script, &config?)
    } else {
        install(args, &script, &config?)
    }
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
    if program.starts_with(crate::store::store_dir()) {
        let message = "exobrain is on the PATH only by its path in the Nix store";
        return Err(Failure::new(Kind::BadUsage, message)
            .at(&program.display())
            .because(&"a clean-up of the store can delete that path, and git then fails")
            .next("install exobrain in a profile, and put the profile first on the PATH"));
    }
    let mut changes = Vec::new();
    let text = script_text(&program);
    if std::fs::read_to_string(script).ok().as_ref() != Some(&text) {
        changes.push(Change {
            path: script.to_path_buf(),
            text: Some(text),
            mode: 0o755,
        });
    }
    let file = config.file.clone().unwrap_or_default();
    let is_absent = file.symlink_metadata().is_err();
    let on = is_absent || config.folder(&folder).is_some_and(Entry::adds);
    if is_absent {
        changes.push(Change {
            path: file.clone(),
            text: Some(file_text(&line)),
            mode: 0o644,
        });
    }
    let lines = match (on, config.folders.is_empty()) {
        (true, _) => Vec::new(),
        (false, true) => vec![format!("folders = [{}]", quoted(&line))],
        (false, false) => vec![format!("{},", quoted(&line))],
    };
    apply(args, &changes)?;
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
    report(args, on, &changes, &lines, &after);
    Ok(if on { 0 } else { OFF })
}

fn remove(args: &SetupArgs, script: &Path, config: &Config) -> Result<u8, Failure> {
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
    let mut delete = |path: &Path| {
        changes.push(Change {
            path: path.to_path_buf(),
            text: None,
            mode: 0,
        });
    };
    if !others && is_script(script) {
        delete(script);
    }
    let file = config.file.clone().unwrap_or_default();
    let unchanged = !others && is_unchanged(&file);
    if unchanged {
        delete(&file);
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
    apply(args, &changes)?;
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
    report(args, on, &changes, &lines, &after);
    Ok(0)
}

fn another_file(path: &Path) -> Failure {
    Failure::new(
        Kind::StateFolder,
        "another file stands in place of the script",
    )
    .at(&path.display())
    .next("look at that file, and move it away")
}

/// The script. It names itself where its exobrain is gone.
fn script_text(program: &Path) -> String {
    let program = program.to_string_lossy().replace('\'', r"'\''");
    format!(
        r#"#!/bin/sh
{SCRIPT_MARK}
# It makes a save before a git command that can lose work.
exobrain='{program}'
if [ -x "$exobrain" ]; then
    exec "$exobrain" git-save run -- "$@"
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
pub(super) fn ask(question: &str) -> Option<String> {
    if !std::io::stdin().is_terminal() {
        return None;
    }
    let _ = write!(std::io::stderr(), "{question}");
    let mut answer = String::new();
    std::io::stdin().read_line(&mut answer).ok()?;
    Some(answer.trim().to_owned()).filter(|answer| !answer.is_empty())
}

/// Make the changes after a yes.
fn apply(args: &SetupArgs, changes: &[Change]) -> Result<(), Failure> {
    if args.dry_run || changes.is_empty() {
        return Ok(());
    }
    if !args.yes {
        for change in changes {
            output::note(&format!(
                "will {} {}",
                change.action(),
                change.path.display()
            ));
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
        change.make().map_err(|e| {
            Failure::folder(&change.path, &e)
                .next("make sure that you can write there, and run the command again")
        })?;
    }
    Ok(())
}

impl Change {
    const fn action(&self) -> &'static str {
        if self.text.is_some() {
            "write"
        } else {
            "delete"
        }
    }

    fn make(&self) -> std::io::Result<()> {
        let Some(text) = &self.text else {
            return std::fs::remove_file(&self.path);
        };
        std::fs::create_dir_all(self.path.parent().unwrap_or(&self.path))?;
        // A rename replaces the file at once, so each call of git finds one.
        let new = self.path.with_extension("new");
        std::fs::write(&new, text)?;
        std::fs::set_permissions(&new, Permissions::from_mode(self.mode))?;
        std::fs::rename(&new, &self.path)
    }
}

fn report(args: &SetupArgs, on: bool, changes: &[Change], lines: &[String], after: &str) {
    if args.json {
        let made = changes.iter().map(|change| Changed {
            path: &change.path,
            action: change.action(),
        });
        output::result(&json(Object {
            dry_run: args.dry_run,
            on,
            changed: made.collect(),
            lines,
        }));
        return;
    }
    let mut text = String::new();
    for change in changes {
        let done = match (args.dry_run, &change.text) {
            (true, _) => format!("will {}", change.action()),
            (false, Some(_)) => "wrote".to_owned(),
            (false, None) => "deleted".to_owned(),
        };
        let _ = writeln!(text, "{done} {}", change.path.display());
    }
    if changes.is_empty() && lines.is_empty() {
        text.push_str("nothing to change\n");
    }
    output::result(&(text + after));
}
