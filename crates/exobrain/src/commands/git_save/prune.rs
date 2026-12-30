//! `prune`: delete old saves, of one project or of all.
//!
//! It makes a plan for each project, asks, and then deletes no more than the
//! plan names. A project whose folder is gone loses all of its saves or none.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use serde::Serialize;

use super::config::Config;
use super::project::Project;
use super::setup::ask;
use super::shown;
use super::store::{Save, Store, root, size};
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
        all(args.dry_run)?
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

/// Each parallel repository of the user. It first deletes what a stopped
/// `prune` left.
fn all(dry_run: bool) -> Result<Vec<Entry>, Failure> {
    let root = root()?;
    let paths = match std::fs::read_dir(&root) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        list => list.and_then(|list| list.map(|entry| Ok(entry?.path())).collect()),
    };
    let paths: BTreeSet<PathBuf> = paths.map_err(|e| Failure::folder(&root, &e))?;
    let mut entries = Vec::new();
    for path in paths {
        let ends = |end: &str| path.extension().is_some_and(|own| own == end);
        if ends("git") {
            entries.push(Entry::new(&path, Store::at(&path)));
        } else if ends(DELETED)
            && !dry_run
            && let Err(e) = std::fs::remove_dir_all(&path)
        {
            entries.push(Entry::new(&path, Err(Failure::folder(&path, &e))));
        }
    }
    Ok(entries)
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
        let before = size(&store.path)?;
        if self.gone && !go.is_empty() {
            // Under its new name, no call finds the half of it.
            let name = store.path.with_extension(DELETED);
            std::fs::rename(&store.path, &name).map_err(|e| Failure::folder(&store.path, &e))?;
            (self.deleted, self.kept) = (go.len(), 0);
            std::fs::remove_dir_all(&name).map_err(|e| Failure::folder(&name, &e))?;
            self.bytes = before;
            return Ok(());
        }
        if let Some(newest) = go.first() {
            store.cut(&newest.id)?;
            (self.deleted, self.kept) = (go.len(), stay.len());
        }
        store.sweep(stay)?;
        self.bytes = before.saturating_sub(size(&store.path)?);
        Ok(())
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
            shown(self.project.as_ref().unwrap_or(&self.store)),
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
        let mut text = String::new();
        for entry in &entries {
            if let Some(failure) = &entry.error {
                let name = shown(entry.project.as_ref().unwrap_or(&entry.store));
                output::note(&format!("exobrain git-save: {name}: {failure}"));
            } else {
                let _ = writeln!(text, "{}", entry.line(args.dry_run));
            }
        }
        output::result(&text);
    }
    Ok(if failed { USAGE } else { 0 })
}
