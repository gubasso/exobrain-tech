//! `prune`: delete old saves, of one project or of all.
//!
//! It makes a plan for each project, asks, and then deletes no more than the
//! plan names. A project whose folder is gone loses all of its saves or none.
//! [`AllSaves`] does the same work for `exobrain uninstall --delete-saves`.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use serde::Serialize;

use super::config::Config;
use super::project::Project;
use super::setup::ask;
use super::store::{Save, Store, root, size};
use super::{paths_in, shown};
use crate::cli::git_save::PruneArgs;
use crate::error::{Failure, Kind, USAGE};
use crate::output::{self, json, megabytes};

/// How the name of a parallel repository ends that waits for its deletion.
const DELETED: &str = "deleted";

/// What `prune` does in one parallel repository, or did.
#[derive(Default, Serialize)]
struct Entry {
    project: Option<String>,
    store: String,
    gone: bool,
    deleted: usize,
    kept: usize,
    bytes: u64,
    error: Option<Failure>,
    /// The parallel repository, where it names its project.
    #[serde(skip)]
    at: Option<Store>,
    /// The newest save that goes.
    #[serde(skip)]
    cut: Option<String>,
}

/// Run `exobrain git-save prune`.
pub(super) fn prune(args: &PruneArgs) -> Result<u8, Failure> {
    let config = Config::load()?;
    let mut entries = if args.all {
        let mut entries = all()?;
        if !args.dry_run {
            entries.extend(sweep_deleted()?);
        }
        entries
    } else {
        let project = Project::find()?;
        let store = Store::of(&project.folder, project.bare)?;
        vec![Entry::new(&store.path.clone(), Ok(store))]
    };
    let now = jiff::Timestamp::now().as_second();
    for entry in &mut entries {
        let Some(store) = entry.at.clone() else {
            continue;
        };
        let own = config.prune(&store.project);
        let age = args.older_than.as_ref().unwrap_or(&own.older_than.value);
        let keep = args.keep.unwrap_or(own.keep.value).get();
        let gone = args.gone || (own.gone.value && !args.no_gone);
        entry.error = entry.plan(&store, now - age.seconds, keep, gone).err();
    }
    if !args.dry_run {
        if !args.yes && entries.iter().any(|entry| entry.cut.is_some()) {
            confirm(&entries)?;
        }
        for entry in entries.iter_mut().filter(|entry| entry.error.is_none()) {
            if let Some(store) = entry.at.clone() {
                entry.error = entry.delete(&store).err();
            }
        }
    }
    report(args, entries)
}

/// Every save of the user, for `exobrain uninstall --delete-saves`.
pub struct AllSaves {
    entries: Vec<Entry>,
    /// What a stopped `prune` left.
    rests: BTreeSet<PathBuf>,
}

impl AllSaves {
    /// Find the saves. It deletes nothing and reads no policy.
    pub fn find() -> Result<Self, Failure> {
        let mut entries = all()?;
        for entry in &mut entries {
            if let Some(store) = entry.at.clone() {
                entry.error = entry.plan_all(&store).err();
            }
        }
        let rests = ending_in(DELETED)?;
        Ok(Self { entries, rests })
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty() && self.rests.is_empty()
    }

    /// One line for each project and each rest, before the yes.
    pub fn plan(&self) -> String {
        let mut text = String::new();
        for entry in &self.entries {
            let _ = if entry.error.is_some() {
                writeln!(text, "{}: an error, so its saves stay", entry.name())
            } else {
                writeln!(text, "{}", entry.line(true))
            };
            if entry.gone {
                text += "    these saves are possibly the only copy of that project\n";
            }
        }
        for rest in &self.rests {
            let rest = rest.display();
            let _ = writeln!(text, "{rest}: will delete this rest of a stopped prune");
        }
        text
    }

    /// Delete the saves of the plan, and then the folder if nothing else is in
    /// it. It returns whether each deletion worked.
    pub fn delete(self) -> Result<bool, Failure> {
        let mut entries = self.entries;
        entries.extend(sweep_deleted()?);
        for entry in entries.iter_mut().filter(|entry| entry.error.is_none()) {
            if let Some(store) = entry.at.clone() {
                entry.error = entry.delete_all(&store).err();
            }
        }
        // It fails where another file is in the folder, and that file stays.
        let _ = std::fs::remove_dir(root()?);
        output::result(&lines(&entries, false));
        Ok(entries.iter().all(|entry| entry.error.is_none()))
    }
}

/// Each parallel repository of the user.
fn all() -> Result<Vec<Entry>, Failure> {
    let paths = ending_in("git")?;
    let entry = |path: PathBuf| Entry::new(&path, Store::at(&path));
    Ok(paths.into_iter().map(entry).collect())
}

/// Delete what a stopped `prune` left, and return an entry for each error.
fn sweep_deleted() -> Result<Vec<Entry>, Failure> {
    let sweep = |path: PathBuf| {
        let error = std::fs::remove_dir_all(&path).err()?;
        Some(Entry::new(&path, Err(Failure::folder(&path, &error))))
    };
    Ok(ending_in(DELETED)?.into_iter().filter_map(sweep).collect())
}

/// The paths in the folder of the saves that end in `.<end>`.
fn ending_in(end: &str) -> Result<BTreeSet<PathBuf>, Failure> {
    let mut paths = paths_in(&root()?)?;
    paths.retain(|path| has_end(path, end));
    Ok(paths)
}

fn has_end(path: &Path, end: &str) -> bool {
    path.extension().is_some_and(|own| own == end)
}

/// Whether a path in the folder of the saves holds saves, or their rest.
pub(super) fn is_store(path: &Path) -> bool {
    has_end(path, "git") || has_end(path, DELETED)
}

/// Whether the folder of a project is gone, and not only out of reach.
fn is_gone(project: &Path) -> Result<bool, Failure> {
    let found = project.try_exists().map_err(|e| {
        Failure::new(
            Kind::StateFolder,
            "cannot look at the folder of the project",
        )
        .at(&project.display())
        .because(&e)
    })?;
    Ok(!found)
}

impl Entry {
    fn new(path: &Path, store: Result<Store, Failure>) -> Self {
        let (at, error) = match store {
            Ok(store) => (Some(store), None),
            Err(failure) => (None, Some(failure)),
        };
        Self {
            project: at.as_ref().map(|at| at.project.display().to_string()),
            store: path.display().to_string(),
            error,
            at,
            ..Self::default()
        }
    }

    /// Find the saves that go. It deletes nothing. A save is old if its time
    /// is not after `until`.
    fn plan(&mut self, store: &Store, until: i64, keep: usize, gone: bool) -> Result<(), Failure> {
        let _lock = store.share()?;
        self.gone = is_gone(&store.project)?;
        let saves = store.saves()?;
        let old = |save: &&Save| save.time <= until;
        self.kept = if self.gone {
            let goes = gone && saves.first().as_ref().is_some_and(old);
            if goes { 0 } else { saves.len() }
        } else {
            let row = saves.iter().rev().take_while(old).count();
            (saves.len() - row).max(keep.min(saves.len()))
        };
        let (stay, go) = saves.split_at(self.kept);
        self.deleted = go.len();
        self.cut = go.first().map(|save| save.id.clone());
        if self.cut.is_some() {
            self.bytes = if self.gone {
                size(&store.path)?
            } else {
                store.only_in(go, stay)?
            };
        }
        Ok(())
    }

    /// Plan the deletion of the whole parallel repository.
    fn plan_all(&mut self, store: &Store) -> Result<(), Failure> {
        let _lock = store.share()?;
        self.gone = is_gone(&store.project)?;
        let saves = store.saves()?;
        self.deleted = saves.len();
        self.cut = saves.into_iter().next().map(|save| save.id);
        self.bytes = size(&store.path)?;
        Ok(())
    }

    /// Delete the parallel repository, unless a save is new since the plan.
    fn delete_all(&mut self, store: &Store) -> Result<(), Failure> {
        let _lock = store.own()?;
        if !store.path.exists() {
            // Another `prune` was faster.
            (self.deleted, self.bytes) = (0, 0);
            return Ok(());
        }
        let saves = store.saves()?;
        if saves.first().map(|save| &save.id) != self.cut.as_ref() {
            let message = "the project got a new save after the plan, so its saves stay";
            return Err(Failure::new(Kind::StateFolder, message).next("run the command again"));
        }
        self.remove(store, saves.len())
    }

    /// Delete a parallel repository with its `saves`, under its lock.
    fn remove(&mut self, store: &Store, saves: usize) -> Result<(), Failure> {
        let bytes = size(&store.path)?;
        // Under its new name, no call finds the half of it.
        let name = store.path.with_extension(DELETED);
        std::fs::rename(&store.path, &name).map_err(|e| Failure::folder(&store.path, &e))?;
        (self.deleted, self.kept) = (saves, 0);
        std::fs::remove_dir_all(&name).map_err(|e| Failure::folder(&name, &e))?;
        self.bytes = bytes;
        Ok(())
    }

    /// Delete the saves of the plan. A save that is new since then stays.
    fn delete(&mut self, store: &Store) -> Result<(), Failure> {
        let _lock = store.own()?;
        let saves = store.saves()?;
        let mut from = saves
            .iter()
            .position(|save| Some(&save.id) == self.cut.as_ref());
        if self.gone && (from != Some(0) || !is_gone(&store.project)?) {
            from = None;
        }
        (self.deleted, self.kept, self.bytes) = (0, saves.len(), 0);
        let (stay, go) = saves.split_at(from.unwrap_or(saves.len()));
        if go.is_empty() && !store.is_unfinished() {
            return Ok(());
        }
        if self.gone && !go.is_empty() {
            return self.remove(store, go.len());
        }
        let before = size(&store.path)?;
        if let Some(newest) = go.first() {
            store.cut(&newest.id)?;
            (self.deleted, self.kept) = (go.len(), stay.len());
        }
        store.sweep(stay)?;
        self.bytes = before.saturating_sub(size(&store.path)?);
        Ok(())
    }

    /// The project, or its parallel repository where that names none.
    fn name(&self) -> String {
        shown(self.project.as_ref().unwrap_or(&self.store))
    }

    /// The one line of a project.
    fn line(&self, is_plan: bool) -> String {
        let (verb, about, keep) = if is_plan {
            ("will delete", "about ", "keep")
        } else {
            ("deleted", "", "kept")
        };
        let gone = if self.gone { ", which is gone" } else { "" };
        let saves = if self.deleted == 1 { "save" } else { "saves" };
        format!(
            "{}{gone}: {verb} {} {saves}, {about}{}, and {keep} {}",
            self.name(),
            self.deleted,
            megabytes(self.bytes),
            self.kept,
        )
    }
}

/// Show the plan, and require a yes.
fn confirm(entries: &[Entry]) -> Result<(), Failure> {
    for entry in entries.iter().filter(|entry| entry.error.is_none()) {
        output::note(&entry.line(true));
    }
    let answer = ask("Delete these saves for good? [y/N] ").unwrap_or_default();
    if matches!(answer.as_str(), "y" | "Y" | "yes") {
        return Ok(());
    }
    let message = "deleted nothing, because no yes came";
    Err(Failure::new(Kind::BadUsage, message)
        .next("--yes deletes the saves with no question, and --dry-run only shows them"))
}

fn report(args: &PruneArgs, mut entries: Vec<Entry>) -> Result<u8, Failure> {
    #[derive(Serialize)]
    struct Object {
        dry_run: bool,
        projects: Vec<Entry>,
    }
    if !args.all
        && let Some(failure) = entries.iter_mut().find_map(|entry| entry.error.take())
    {
        return Err(failure);
    }
    let failed = entries.iter().any(|entry| entry.error.is_some());
    if args.json {
        output::result(&json(Object {
            dry_run: args.dry_run,
            projects: entries,
        }));
    } else {
        output::result(&lines(&entries, args.dry_run));
    }
    Ok(if failed { USAGE } else { 0 })
}

/// The line of each project. The errors go to stderr.
fn lines(entries: &[Entry], is_plan: bool) -> String {
    let mut text = String::new();
    for entry in entries {
        if let Some(failure) = &entry.error {
            output::note(&format!("exobrain git-save: {}: {failure}", entry.name()));
        } else {
            let _ = writeln!(text, "{}", entry.line(is_plan));
        }
    }
    text
}
