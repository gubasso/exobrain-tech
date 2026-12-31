//! `exobrain git-save`: save the whole work of a git repository outside it,
//! and give it back.
//!
//! git does the work, in one bare repository for each project. `git` starts
//! each process, `project` reads the repository of the working folder,
//! `store` owns the parallel repository, and `create` and `restore` hold the
//! two commands that write. This file reads the call and prints the result.
//!
//! `config` holds the rules of the automatic save, `run` saves by them and
//! becomes git, `show` returns them for `exobrain config`, and `setup` puts the script in place.
//! `prune` deletes old saves, and all of them for `exobrain uninstall`.

mod config;
mod create;
mod git;
mod project;
mod prune;
mod restore;
mod run;
mod setup;
mod show;
mod store;

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use serde::Serialize;

use self::git::{Temporary, run as run_git};
use self::project::Project;
pub(super) use self::prune::AllSaves;
use self::restore::{LeftOut, Part, from_top, lexical, named, of_current, require};
pub(super) use self::setup::{ask, has_script, uninstall};
pub(super) use self::show::{AutomaticSave, Git, in_use};
use self::store::{Change, Save, Saved, Store, short};
use crate::cli::git_save::{
    CreateArgs, DiffArgs, GitSaveArgs, GitSaveCommand, ListArgs, PathArgs, RestoreArgs, SourceArgs,
    ViewArgs,
};
use crate::error::{Error, Failure};
use crate::output::{self, json};

/// The exit code of a restore that left something out.
pub const LEFT_OUT: u8 = 1;

#[derive(Serialize)]
struct WorktreeObject<'a> {
    path: &'a str,
    branch: Option<&'a str>,
    head: Option<&'a str>,
    commit: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    files: Option<Vec<FileObject>>,
}

#[derive(Serialize)]
struct FileObject {
    path: String,
    state: &'static str,
}

#[derive(Serialize)]
struct SaveObject<'a> {
    id: &'a str,
    time: String,
    worktrees: Vec<WorktreeObject<'a>>,
}

#[derive(Serialize)]
struct ViewObject<'a> {
    #[serde(flatten)]
    save: SaveObject<'a>,
    stashes: Vec<StashObject>,
    branches: Vec<RefObject>,
    tags: Vec<RefObject>,
}

#[derive(Serialize)]
struct StashObject {
    number: usize,
    message: String,
    commit: String,
}

#[derive(Serialize)]
struct RefObject {
    name: String,
    commit: String,
}

#[derive(Serialize)]
struct RestoreObject<'a> {
    id: &'a str,
    saved: Option<&'a str>,
    dry_run: bool,
    restored: &'a [String],
    left_out: &'a [LeftOut],
}

impl From<&Change> for FileObject {
    fn from(change: &Change) -> Self {
        Self {
            path: change.path.to_string_lossy().into_owned(),
            state: match change.status {
                b'A' => "new",
                b'D' => "deleted",
                _ => "changed",
            },
        }
    }
}

impl<'a> From<&'a Saved> for WorktreeObject<'a> {
    fn from(saved: &'a Saved) -> Self {
        Self {
            path: saved.path(),
            branch: saved.trailer("Branch"),
            head: saved.head.as_deref(),
            commit: &saved.commit,
            files: None,
        }
    }
}

/// Run a `git-save` command and return its exit code.
///
/// # Errors
///
/// The [`Failure`] of the command.
pub fn run(args: &GitSaveArgs) -> Result<u8, Error> {
    Ok(match &args.command {
        GitSaveCommand::Create(args) => create(args),
        GitSaveCommand::List(args) => list(args),
        GitSaveCommand::View(args) => view(args),
        GitSaveCommand::Diff(args) => diff(args),
        GitSaveCommand::Restore(args) => restore(args),
        GitSaveCommand::Path(args) => path(args),
        GitSaveCommand::Run(args) => run::run(args),
        GitSaveCommand::Prune(args) => prune::prune(args),
        GitSaveCommand::Setup(args) => setup::setup(args),
    }?)
}

/// The store of the current project, or of the one that `--of` names, which
/// needs no current project.
fn source(args: &SourceArgs) -> Result<Store, Failure> {
    let Some(of) = &args.of else {
        let project = Project::find()?;
        return Store::of(&project.folder, project.bare);
    };
    let here = std::env::current_dir().map_err(|e| Failure::folder(Path::new("."), &e))?;
    let whole = lexical(&here.join(of));
    // The folder itself can be gone, and the one above it can be a link.
    let real = whole.canonicalize().unwrap_or_else(|_| {
        let above = whole.parent().and_then(|above| above.canonicalize().ok());
        match (above, whole.file_name()) {
            (Some(above), Some(name)) => above.join(name),
            _ => whole,
        }
    });
    Store::of(&real, false)
}

fn time(save: &Save) -> String {
    jiff::Timestamp::from_second(save.time)
        .map_or_else(|_| save.time.to_string(), |t| t.to_string())
}

/// Text for one line: a name with a line break or an escape stays on it.
fn shown(name: &str) -> String {
    if name.chars().any(char::is_control) {
        format!("{name:?}")
    } else {
        name.to_owned()
    }
}

fn create(args: &CreateArgs) -> Result<u8, Failure> {
    #[derive(Serialize)]
    struct Object<'a> {
        id: &'a str,
        created: bool,
    }
    let project = Project::find()?;
    let store = Store::of(&project.folder, project.bare)?;
    let done = create::create(&project, &store)?;
    for note in &done.notes {
        output::note(&format!("exobrain git-save: {note}"));
    }
    let id = short(&done.id);
    output::result(&if args.json {
        json(Object {
            id: &done.id,
            created: done.is_new,
        })
    } else {
        let what = if done.is_new {
            "saved"
        } else {
            "nothing changed since"
        };
        format!("{what} {id}\nnext: exobrain git-save view {id}\n")
    });
    Ok(0)
}

fn list(args: &ListArgs) -> Result<u8, Failure> {
    #[derive(Serialize)]
    struct Object<'a> {
        total: usize,
        saves: Vec<SaveObject<'a>>,
    }
    let store = source(&args.source)?;
    let lock = store.share()?;
    let mut saves = store.saves()?;
    let total = saves.len();
    saves.truncate(args.limit);
    let commits: Vec<String> = saves.iter().flat_map(|s| s.worktrees.clone()).collect();
    let worktrees = store.saved(&commits)?;
    drop(lock);
    let mut rest = worktrees.as_slice();
    let mut each = Vec::new();
    for save in &saves {
        let (own, others) = rest.split_at(save.worktrees.len().min(rest.len()));
        rest = others;
        each.push((save, own));
    }
    if args.source.json {
        let saves = each
            .iter()
            .map(|(save, trees)| SaveObject {
                id: &save.id,
                time: time(save),
                worktrees: trees.iter().map(WorktreeObject::from).collect(),
            })
            .collect();
        output::result(&json(Object { total, saves }));
        return Ok(0);
    }
    let mut text = String::new();
    for (save, trees) in &each {
        let _ = writeln!(text, "{}  {}", short(&save.id), time(save));
        for tree in *trees {
            let first = tree.message.lines().next().unwrap_or_default();
            let counts = first.rsplit_once(": ").map_or(first, |(_, counts)| counts);
            let _ = writeln!(text, "  {}: {counts}", shown(tree.path()));
        }
    }
    if total > saves.len() {
        let _ = writeln!(
            text,
            "{} of {total} saves, --limit <n> shows more",
            saves.len()
        );
    }
    text.push_str(match saves.first() {
        Some(_) => "next: exobrain git-save view <id>\n",
        None if total == 0 => "no saves\nnext: exobrain git-save create\n",
        None => "",
    });
    output::result(&text);
    Ok(0)
}

fn view(args: &ViewArgs) -> Result<u8, Failure> {
    let store = source(&args.source)?;
    let lock = store.share()?;
    let save = store.find(&args.id)?;
    let trees = store.saved(&save.worktrees)?;
    let mut worktrees = Vec::new();
    for tree in &trees {
        let files = store.work(tree)?.iter().map(FileObject::from).collect();
        worktrees.push(WorktreeObject {
            files: Some(files),
            ..WorktreeObject::from(tree)
        });
    }
    let stashes = store.named(&save, "stashes")?.into_iter().enumerate();
    let refs = store.named(&save, "refs")?;
    drop(lock);
    let below = |kind: &str| {
        let own = refs.iter().filter_map(|entry| {
            Some(RefObject {
                name: entry.name.strip_prefix(kind)?.to_owned(),
                commit: entry.object.clone(),
            })
        });
        own.collect::<Vec<_>>()
    };
    let object = ViewObject {
        save: SaveObject {
            id: &save.id,
            time: time(&save),
            worktrees,
        },
        stashes: stashes
            .map(|(number, entry)| StashObject {
                number,
                message: entry.name,
                commit: entry.object,
            })
            .collect(),
        branches: below("refs/heads/"),
        tags: below("refs/tags/"),
    };
    output::result(&if args.source.json {
        json(object)
    } else {
        view_text(&object, args.source.of.as_deref())
    });
    Ok(0)
}

fn view_text(view: &ViewObject, of: Option<&Path>) -> String {
    let mut text = format!("{}  {}\n", short(view.save.id), view.save.time);
    for tree in &view.save.worktrees {
        let branch = tree.branch.unwrap_or("a detached HEAD");
        let head = tree.head.map_or("no commit", short);
        let _ = writeln!(text, "worktree {} on {branch}, {head}", shown(tree.path));
        for file in tree.files.iter().flatten() {
            let _ = writeln!(text, "  {:<8} {}", file.state, shown(&file.path));
        }
    }
    for stash in &view.stashes {
        let _ = writeln!(text, "stash {}  {}", stash.number, shown(&stash.message));
    }
    for (kind, refs) in [("branch", &view.branches), ("tag", &view.tags)] {
        for entry in refs {
            let _ = writeln!(text, "{kind} {}  {}", entry.name, short(&entry.commit));
        }
    }
    let of = of.map(of_option).unwrap_or_default();
    for (part, held) in [
        ("[<path>...]", true),
        ("--stash <n>", !view.stashes.is_empty()),
        ("--branch <name>", !view.branches.is_empty()),
        ("--tag <name>", !view.tags.is_empty()),
    ] {
        if held {
            let id = short(view.save.id);
            let _ = writeln!(text, "next: exobrain git-save restore {id} {part}{of}");
        }
    }
    text
}

/// The option that names a project which is not the current one.
fn of_option(project: &Path) -> String {
    format!(" --of {}", shell_word(&project.to_string_lossy()))
}

/// A word that a shell reads as it is.
fn shell_word(word: &str) -> String {
    let plain = |c: char| c.is_alphanumeric() || "/._-+@:,=".contains(c);
    if !word.is_empty() && word.chars().all(plain) {
        word.to_owned()
    } else {
        format!("'{}'", word.replace('\'', r"'\''"))
    }
}

fn diff(args: &DiffArgs) -> Result<u8, Failure> {
    #[derive(Serialize)]
    struct Object<'a> {
        id: &'a str,
        files: Vec<FileObject>,
    }
    let project = Project::find()?;
    let store = source(&args.source)?;
    let lock = store.share()?;
    let save = store.find(&args.id)?;
    let paths = from_top(&project, &args.paths)?;
    let target = of_current(&project, &store, &save)?;
    let temporary = Temporary::new()?;
    let (reader, now) = create::present(&project, &store, &temporary)?;
    require(&reader, &[&target.commit, &now], &paths)?;
    if args.source.json {
        let changes = reader.changes(&target.commit, &now)?;
        drop(lock);
        let files = changes.iter().filter(|change| named(&paths, &change.path));
        output::result(&json(Object {
            id: &save.id,
            files: files.map(FileObject::from).collect(),
        }));
        return Ok(0);
    }
    let mut patch = reader.git();
    patch.args(["diff", "--no-ext-diff", "--no-textconv"]);
    patch.args([&target.commit, &now]).arg("--");
    // An empty path is the top folder, which needs no limit.
    patch.args(paths.iter().filter(|path| !path.as_os_str().is_empty()));
    let patch = run_git(&mut patch)?;
    drop(lock);
    output::bytes(&patch);
    Ok(0)
}

fn restore(args: &RestoreArgs) -> Result<u8, Failure> {
    let project = Project::find()?;
    let own = Store::of(&project.folder, project.bare)?;
    let source = source(&args.source)?;
    let lock = source.share()?;
    let save = source.find(&args.id)?;
    let part = match (args.stash, &args.branch, &args.tag) {
        (Some(number), _, _) => Part::Stash(number),
        (_, Some(name), _) => Part::Ref("refs/heads/", name.clone()),
        (_, _, Some(name)) => Part::Ref("refs/tags/", name.clone()),
        _ => Part::Files(from_top(&project, &args.paths)?),
    };
    let done = restore::restore(&project, &source, &own, &save, lock, &part, args.dry_run)?;
    for note in &done.notes {
        output::note(&format!("exobrain git-save: {note}"));
    }
    if args.source.json {
        output::result(&json(RestoreObject {
            id: &save.id,
            saved: done.saved.as_deref(),
            dry_run: args.dry_run,
            restored: &done.parts,
            left_out: &done.left_out,
        }));
    } else {
        let what = if args.dry_run {
            "will restore"
        } else {
            "restored"
        };
        let mut text = String::new();
        for name in &done.parts {
            let _ = writeln!(text, "{what} {}", shown(name));
        }
        if done.parts.is_empty() {
            text.push_str("nothing to restore\n");
        }
        let _ = writeln!(text, "from {}", short(&save.id));
        if let Some(saved) = &done.saved {
            let _ = writeln!(text, "the work before it is in {}", short(saved));
        }
        output::result(&text);
        for part in &done.left_out {
            output::note(&format!("left out {}: {}", shown(&part.name), part.reason));
        }
    }
    Ok(if done.left_out.is_empty() {
        0
    } else {
        LEFT_OUT
    })
}

fn path(args: &PathArgs) -> Result<u8, Failure> {
    #[derive(Serialize)]
    struct Object {
        path: PathBuf,
    }
    let path = source(&args.source)?.path;
    output::result(&if args.source.json {
        json(Object { path })
    } else {
        format!("{}\n", path.display())
    });
    Ok(0)
}

/// What `exobrain uninstall` leaves: the user file, the saves, each other file
/// beside them, and a schedule of the user. Only a schedule with the name that the skill proposes shows.
pub(super) fn what_stays() -> Result<String, Failure> {
    let mut text = String::new();
    let file = config::user_file().filter(|file| file.symlink_metadata().is_ok());
    if let Some(file) = &file {
        let _ = writeln!(text, "the user file stays: {}", file.display());
    }
    let saves = store::root()?;
    let saves = std::path::absolute(&saves).unwrap_or(saves);
    let (stores, others): (Vec<_>, Vec<_>) = paths_in(&saves)?
        .into_iter()
        .partition(|path| prune::is_store(path));
    if !stores.is_empty() {
        let word = shell_word(&saves.to_string_lossy());
        let _ = writeln!(text, "the saves stay: {}", saves.display());
        let _ = writeln!(text, "to delete all of them for good: rm -rf {word}");
    }
    for path in setup::moved_scripts()?.iter().chain(&others) {
        let _ = writeln!(text, "another file stays: {}", path.display());
    }
    let units = config::folder_or("XDG_CONFIG_HOME", ".config");
    for name in ["timer", "service"].map(|kind| format!("exobrain-git-save-prune.{kind}")) {
        let unit = units.as_ref().map(|at| at.join("systemd/user").join(&name));
        if let Some(unit) = unit.filter(|unit| unit.symlink_metadata().is_ok()) {
            let _ = writeln!(text, "your schedule stays: {}", unit.display());
            let _ = writeln!(text, "to stop it: systemctl --user disable --now {name}");
        }
    }
    Ok(text)
}

/// The paths in `folder`, in order. An absent folder has none.
fn paths_in(folder: &Path) -> Result<BTreeSet<PathBuf>, Failure> {
    let list = match std::fs::read_dir(folder) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(BTreeSet::new()),
        list => list.and_then(|list| list.map(|entry| Ok(entry?.path())).collect()),
    };
    list.map_err(|e| Failure::folder(folder, &e))
}

#[cfg(test)]
mod tests {
    use super::shell_word;

    #[test]
    fn a_shell_reads_the_word_as_it_is() {
        for (word, expected) in [
            ("/a/b-c", "/a/b-c"),
            ("/a b", "'/a b'"),
            ("/a'b", r"'/a'\''b'"),
            ("", "''"),
        ] {
            assert_eq!(shell_word(word), expected);
        }
    }
}
