//! Give the parts of a save back. It writes nothing before the present work
//! is in a save.

use std::collections::BTreeSet;
use std::fs::File;
use std::os::unix::ffi::OsStrExt as _;
use std::path::{Component, Path, PathBuf};

use serde::Serialize;

use super::create::{create, present};
use super::git::{Place, Temporary, feed, fields, git_in, line, path, place, run};
use super::project::Project;
use super::store::{Change, Save, Saved, Store, fetch, short};
use crate::error::{Failure, Kind};

/// The parts that a restore gives back.
pub(super) enum Part {
    /// Files, by their paths from the top folder. No path means all of them.
    Files(Vec<PathBuf>),
    /// The stash entry with this number.
    Stash(usize),
    /// A ref: `refs/heads/` or `refs/tags/`, and the name.
    Ref(&'static str, String),
}

/// A part that a limit stopped.
#[derive(Debug, Serialize)]
pub(super) struct LeftOut {
    /// The name of the part.
    pub name: String,
    /// The limit.
    pub reason: String,
}

/// What a restore wrote, or will write.
#[derive(Default)]
pub(super) struct Restored {
    /// The save before the restore.
    pub saved: Option<String>,
    /// The names of the parts that came back.
    pub parts: Vec<String>,
    /// The parts that did not.
    pub left_out: Vec<LeftOut>,
    /// What `create` had to say.
    pub notes: Vec<String>,
}

/// The paths of a call, from the top folder of the worktree.
pub(super) fn from_top(project: &Project, paths: &[PathBuf]) -> Result<Vec<PathBuf>, Failure> {
    let here = std::env::current_dir().map_err(|e| Failure::folder(Path::new("."), &e))?;
    let top = &project.current.top;
    let below = |named: &PathBuf| {
        let whole = lexical(&here.join(named));
        whole.strip_prefix(top).map(Path::to_path_buf).map_err(|_| {
            let message = format!(
                "{} is outside the worktree {}",
                named.display(),
                top.display()
            );
            Failure::new(Kind::BadUsage, message)
        })
    };
    paths.iter().map(below).collect()
}

/// A path with no `.` and no `..`. It reads no file, so no link moves it.
pub(super) fn lexical(path: &Path) -> PathBuf {
    let mut clean = PathBuf::new();
    for part in path.components() {
        match part {
            Component::CurDir => {}
            Component::ParentDir => {
                clean.pop();
            }
            part => clean.push(part),
        }
    }
    clean
}

/// Whether one of `paths` names `file` or a folder above it.
pub(super) fn named(paths: &[PathBuf], file: &Path) -> bool {
    paths.is_empty() || paths.iter().any(|path| file.starts_with(path))
}

/// Require that each of `paths` names a file in one of `trees`.
pub(super) fn require(store: &Store, trees: &[&str], paths: &[PathBuf]) -> Result<(), Failure> {
    if paths.is_empty() {
        return Ok(());
    }
    let mut files = BTreeSet::new();
    for tree in trees {
        let list = ["ls-tree", "-r", "-z", "--name-only", tree];
        files.extend(fields(&run(store.git().args(list))?).map(path));
    }
    for named in paths {
        if !files.iter().any(|file| file.starts_with(named)) {
            let message = format!("the save holds no {}", named.display());
            return Err(Failure::new(Kind::NotInSave, message)
                .next("`exobrain git-save view` names the changed files of a save"));
        }
    }
    Ok(())
}

/// The files that a save holds for the current worktree.
pub(super) fn of_current(project: &Project, store: &Store, save: &Save) -> Result<Saved, Failure> {
    // The main checkout can have another path now, and `--of` names it.
    let wanted = if project.in_main_checkout() {
        &store.project
    } else {
        &project.current.top
    };
    let wanted = wanted.to_string_lossy();
    let mut trees = store.saved(&save.worktrees)?.into_iter();
    trees.find(|tree| tree.path() == wanted).ok_or_else(|| {
        let message = format!("the save {} holds no worktree {wanted}", short(&save.id));
        Failure::new(Kind::NotInSave, message)
            .next("`exobrain git-save view` names the worktrees of a save")
    })
}

/// Restore `part` of `save`, which is in `source`. The save before it goes
/// into `own`. `lock` is the one of `source`, held since `save` was found.
pub(super) fn restore(
    project: &Project,
    source: &Store,
    own: &Store,
    save: &Save,
    lock: Option<File>,
    part: &Part,
    dry_run: bool,
) -> Result<Restored, Failure> {
    let first = || save_first(project, source, own, save, lock, dry_run);
    match part {
        Part::Files(paths) => files(project, source, own, save, first, paths, dry_run),
        Part::Stash(number) => {
            let entry = source.named(save, "stashes")?.into_iter().nth(*number);
            let entry = entry.ok_or_else(|| absent(save, &format!("stash entry {number}")))?;
            let (mut done, _lock) = first()?;
            let list = ["stash", "list", "--no-show-signature", "--format=%H"];
            let present = line(git_in(&project.current.top).args(list), b"")?;
            if !present.lines().any(|object| object == entry.object) {
                if !dry_run {
                    take(project, source, &entry.object)?;
                    let store = ["stash", "store", "-q", "-m", &entry.name, &entry.object];
                    run(git_in(&project.current.top).args(store))?;
                }
                done.parts.push(number.to_string());
            }
            Ok(done)
        }
        Part::Ref(kind, name) => {
            let whole = format!("{kind}{name}");
            let refs = source.named(save, "refs")?;
            let found = refs.into_iter().find(|entry| entry.name == whole);
            let found = found.ok_or_else(|| absent(save, &whole))?;
            let (mut done, _lock) = first()?;
            let show = ["for-each-ref", "--format=%(objectname)", &whole];
            let present = line(git_in(&project.current.top).args(show), b"")?;
            if present.is_empty() {
                if !dry_run {
                    take(project, source, &found.object)?;
                    // The empty text makes git refuse a ref that exists.
                    let update = ["update-ref", &whole, &found.object, ""];
                    run(git_in(&project.current.top).args(update))?;
                }
                done.parts.push(name.clone());
            } else if present != found.object {
                done.left_out.push(LeftOut {
                    name: name.clone(),
                    reason: format!("it names another object now, {}", short(&present)),
                });
            }
            Ok(done)
        }
    }
}

fn absent(save: &Save, part: &str) -> Failure {
    let message = format!("the save {} holds no {part}", short(&save.id));
    Failure::new(Kind::NotInSave, message)
        .next("`exobrain git-save view` names the stash entries, branches, and tags of a save")
}

/// Save the present work, and start the report with that save.
///
/// A call holds one lock at a time, or two calls can wait for each other. So
/// `lock` goes before `create` takes its own, and `save` can be gone after it.
fn save_first(
    project: &Project,
    source: &Store,
    own: &Store,
    save: &Save,
    lock: Option<File>,
    dry_run: bool,
) -> Result<(Restored, Option<File>), Failure> {
    if dry_run {
        return Ok((Restored::default(), lock));
    }
    drop(lock);
    let created = create(project, own)?;
    let lock = source.share()?;
    source.find(&save.id)?;
    let done = Restored {
        saved: Some(created.id),
        notes: created.notes,
        ..Restored::default()
    };
    Ok((done, lock))
}

/// Copy an object with its history from the store into the project.
fn take(project: &Project, source: &Store, object: &str) -> Result<(), Failure> {
    fetch(&mut git_in(&project.current.top), object, &source.path)
}

fn files(
    project: &Project,
    source: &Store,
    own: &Store,
    save: &Save,
    first: impl FnOnce() -> Result<(Restored, Option<File>), Failure>,
    paths: &[PathBuf],
    dry_run: bool,
) -> Result<Restored, Failure> {
    let target = of_current(project, source, save)?;
    require(source, &[&target.commit], paths)?;
    let (mut done, _lock) = first()?;
    let temporary = Temporary::new()?;
    let (reader, now) = if let Some(id) = &done.saved {
        let saved = of_current(project, own, &own.find(id)?)?;
        (source.beside(None, &[&own.path]), saved.commit)
    } else {
        present(project, source, &temporary)?
    };
    let top = &project.current.top;
    let mut write = Vec::new();
    for change in reader.changes(&now, &target.commit)? {
        // A file that the save does not hold stays.
        if change.status == b'D' || !named(paths, &change.path) {
            continue;
        }
        let name = change.path.to_string_lossy().into_owned();
        match stopped(top, &change, source)? {
            Verdict::Write => {
                write.extend_from_slice(change.path.as_os_str().as_bytes());
                write.push(0);
                done.parts.push(name);
            }
            Verdict::Equal => {}
            Verdict::LeaveOut(reason) => done.left_out.push(LeftOut { name, reason }),
        }
    }
    if !dry_run && !write.is_empty() {
        let git = || {
            let mut git = source.git_from(top);
            git.arg("--work-tree").arg(top);
            for setting in project.file_settings() {
                git.args(["-c", &setting]);
            }
            git.env("GIT_INDEX_FILE", temporary.0.join("target"));
            git
        };
        run(git().args(["read-tree", &target.commit]))?;
        feed(
            git().args(["checkout-index", "-f", "-z", "--stdin"]),
            &write,
        )?;
    }
    Ok(done)
}

/// What a restore does with one file.
enum Verdict {
    Write,
    Equal,
    LeaveOut(String),
}

/// Judge one file that differs between the present state and the save.
fn stopped(top: &Path, change: &Change, source: &Store) -> Result<Verdict, Failure> {
    if change.submodule {
        return Ok(Verdict::LeaveOut(
            "no save holds the work of a submodule".to_owned(),
        ));
    }
    Ok(match place(top, &change.path) {
        Place::Blocked(reason) | Place::Special(reason) => Verdict::LeaveOut(reason),
        // The save before this one holds the file, unless it is new to it.
        Place::File if change.status == b'A' => {
            let file = top.join(&change.path);
            let hash = ["hash-object", "--no-filters", "--"];
            if !file.is_symlink() && line(source.git().args(hash).arg(&file), b"")? == change.object
            {
                Verdict::Equal
            } else {
                let reason = "git ignores the present file or a nested repository holds it, \
                    so no save has it";
                Verdict::LeaveOut(reason.to_owned())
            }
        }
        Place::File | Place::Absent => Verdict::Write,
    })
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    use super::{lexical, named};

    #[test]
    fn a_path_names_a_file_and_each_file_below_a_folder() {
        let paths = [PathBuf::from("src"), PathBuf::from("a.md")];
        for (file, expected) in [("src/b", true), ("a.md", true), ("srcs/b", false)] {
            assert_eq!(named(&paths, Path::new(file)), expected, "{file}");
        }
        assert!(named(&[], Path::new("any")));
        assert!(named(&[PathBuf::new()], Path::new("any")));
    }

    #[test]
    fn a_lexical_path_has_no_dots() {
        assert_eq!(lexical(Path::new("/a/./b/../c")), Path::new("/a/c"));
    }
}
