//! Make a save: the tree of each worktree, its commit, and the save itself.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::os::unix::ffi::OsStrExt as _;
use std::path::Path;

use super::git::{Place, Temporary, feed, fields, git_in, line, path, place, run};
use super::project::{Checkout, Project, Worktree, checkout};
use super::store::{Change, Save, Saved, Store, empty_tree, parse_changes};
use crate::error::{Failure, Kind};

/// How long a save stands for an unchanged state, in seconds. A prune goes by
/// the date of a save, so an older one gets a new date.
const DAY: i64 = 86_400;

/// The changed, the new, and the deleted files.
pub(super) type Counts = [usize; 3];

/// What `create` did.
pub(super) struct Created {
    /// The id of the save that holds the present state.
    pub id: String,
    /// Whether this call made it.
    pub is_new: bool,
    /// How many files are changed, new, and deleted, in all worktrees.
    pub counts: Counts,
    /// One line for each worktree that has no files to save.
    pub notes: Vec<String>,
}

/// Save the whole repository, or find that a new save holds it already.
pub(super) fn create(project: &Project, store: &Store) -> Result<Created, Failure> {
    let _lock = store.open(&project.current.format)?;
    let top = &project.current.top;
    let (worktrees, gone) = project.worktrees()?;
    let refs = run(git_in(top).args([
        "for-each-ref",
        "--format=%(objectname) %(refname)",
        "refs/heads",
        "refs/tags",
    ]))?;
    let stashes =
        run(git_in(top).args(["stash", "list", "--no-show-signature", "--format=%H %gs"]))?;
    let tips = [&refs, &stashes].map(|list| String::from_utf8_lossy(list));
    let mut objects: BTreeSet<&str> = tips
        .iter()
        .flat_map(|list| list.lines())
        .filter_map(|line| line.split(' ').next())
        .collect();
    objects.extend(worktrees.iter().filter_map(|tree| tree.head.as_deref()));
    store.keep(&objects, &project.current.common)?;

    let tip = store.tip()?;
    let newest = store.saves()?.into_iter().next();
    let known = match &newest {
        Some(save) => store.saved(&save.worktrees)?,
        None => Vec::new(),
    };
    let temporary = Temporary::new()?;
    let settings = project.file_settings();
    let work = Work {
        project,
        store,
        settings: &settings,
        temporary: &temporary.0,
    };
    let made = work.commits(&worktrees, &known, tips[1].lines().count())?;
    let mut counts = Counts::default();
    for (_, own) in &made {
        for (sum, count) in counts.iter_mut().zip(own) {
            *sum += count;
        }
    }
    let commits: Vec<String> = made.into_iter().map(|(commit, _)| commit).collect();

    let [refs, stashes] =
        [refs, stashes].map(|list| line(store.git().args(["hash-object", "-w", "--stdin"]), &list));
    let listing = format!(
        "100644 blob {}\trefs\n100644 blob {}\tstashes\n",
        refs?, stashes?
    );
    let tree = line(store.git().arg("mktree"), listing.as_bytes())?;
    let notes = gone
        .iter()
        .map(|entry| {
            format!(
                "{}: its folder is gone, so no save holds its files",
                entry.path.display()
            )
        })
        .collect();
    let now = jiff::Timestamp::now().as_second();
    let holds =
        |save: &Save| save.tree == tree && save.worktrees == commits && now - save.time < DAY;
    if let Some(save) = newest.filter(holds) {
        return Ok(Created {
            id: save.id,
            is_new: false,
            counts,
            notes,
        });
    }
    let mut commit = store.git();
    commit.args(["commit-tree", &tree, "-p", &tip]);
    for parent in &commits {
        commit.args(["-p", parent]);
    }
    let about = format!("save {}", store.name);
    let id = line(commit.args(["-m", &about]), b"")?;
    store.add(&id, &tip)?;
    // git packs the store when it holds many loose objects. The save stands
    // already, so a failure here is no failure of the save.
    let _ = run(store
        .git()
        .args(["-c", "gc.autoDetach=false", "gc", "--auto", "-q"]));
    Ok(Created {
        id,
        is_new: true,
        counts,
        notes,
    })
}

/// The present files of the current worktree as a tree. Its new objects go
/// into the temporary folder, so the store does not change.
pub(super) fn present(
    project: &Project,
    store: &Store,
    temporary: &Temporary,
) -> Result<(Store, String), Failure> {
    let objects = temporary.0.join("objects");
    super::git::private_folder(&objects, false)?;
    let reader = store.beside(Some(&objects), &[&project.current.common]);
    let (worktrees, _) = project.worktrees()?;
    let current = worktrees
        .iter()
        .find(|entry| entry.path == project.current.top)
        .and_then(|entry| entry.head.as_deref());
    let settings = project.file_settings();
    let work = Work {
        project,
        store: &reader,
        settings: &settings,
        temporary: &temporary.0,
    };
    let tree = work.tree(&project.current, current, "index")?;
    Ok((reader, tree))
}

/// What the work on each worktree shares.
struct Work<'a> {
    project: &'a Project,
    store: &'a Store,
    settings: &'a [String],
    temporary: &'a Path,
}

impl Work<'_> {
    /// The commit of each worktree. The worktrees run side by side.
    fn commits(
        &self,
        worktrees: &[Worktree],
        known: &[Saved],
        stashes: usize,
    ) -> Result<Vec<(String, Counts)>, Failure> {
        let at_once = std::thread::available_parallelism().map_or(4, usize::from);
        let mut commits = Vec::new();
        for (batch, some) in worktrees.chunks(at_once).enumerate() {
            let made = std::thread::scope(|scope| {
                let mut threads = Vec::new();
                for (at, entry) in some.iter().enumerate() {
                    let index = format!("index-{batch}-{at}");
                    threads.push(scope.spawn(move || self.commit(entry, known, stashes, &index)));
                }
                let joined = threads.into_iter().map(std::thread::ScopedJoinHandle::join);
                joined.collect::<Vec<_>>()
            });
            for commit in made {
                let stopped = || Failure::new(Kind::GitFailed, "the work on a worktree stopped");
                commits.push(commit.map_err(|_| stopped())??);
            }
        }
        Ok(commits)
    }

    /// The commit with the files of one worktree. Where the newest save has
    /// an equal one, it is that commit.
    fn commit(
        &self,
        entry: &Worktree,
        known: &[Saved],
        stashes: usize,
        index: &str,
    ) -> Result<(String, Counts), Failure> {
        let found = checkout(&entry.path)?;
        let tree = self.tree(&found, entry.head.as_deref(), index)?;
        let (message, counts) = self.message(entry, &found, &tree, stashes)?;
        let equal = known.iter().find(|saved| {
            saved.tree == tree && saved.head == entry.head && saved.message == message
        });
        if let Some(saved) = equal {
            return Ok((saved.commit.clone(), counts));
        }
        let mut commit = self.store.git();
        commit.args(["commit-tree", &tree, "-F", "-"]);
        if let Some(head) = &entry.head {
            commit.args(["-p", head]);
        }
        Ok((line(&mut commit, message.as_bytes())?, counts))
    }

    /// The present files of a worktree as a tree.
    ///
    /// It starts from a copy of the index of the project, so git reads only
    /// the files that changed, and the index of the project stays as it is.
    fn tree(&self, found: &Checkout, head: Option<&str>, index: &str) -> Result<String, Failure> {
        let copy = self.temporary.join(index);
        copy_index(found, &copy)?;
        let git = || {
            let mut git = self.store.git_from(&found.top);
            git.arg("--work-tree").arg(&found.top);
            for setting in self.settings {
                git.args(["-c", setting]);
            }
            git.env("GIT_INDEX_FILE", &copy);
            git
        };
        let (forget, read) = self.unindexed(found, head)?;
        if !forget.is_empty() {
            let from_stdin = ["update-index", "-z", "--stdin"];
            let drop = ["update-index", "-z", "--force-remove", "--stdin"];
            feed(git().args(drop), &forget)?;
            let [update, z, stdin] = from_stdin;
            feed(git().args([update, z, "--add", "--replace", stdin]), &read)?;
        }
        run(git().args(["add", "-u"]))?;
        line(git().arg("write-tree"), b"")
    }

    /// The files that git must read again, whatever the index says: each new
    /// file, each file whose changes the index hides, and each file with a
    /// staged version, because its object is only in the project.
    ///
    /// The first list holds all of them, and the second one those that exist.
    fn unindexed(
        &self,
        found: &Checkout,
        head: Option<&str>,
    ) -> Result<(Vec<u8>, Vec<u8>), Failure> {
        let top = &found.top;
        let exists = |file: &Path| place(top, file) == Place::File;
        let listed = run(git_in(top).args([
            "ls-files",
            "-z",
            "-v",
            "--cached",
            "--others",
            "--exclude-standard",
        ]))?;
        let mut files: BTreeSet<_> = fields(&listed)
            .filter_map(|entry| Some((*entry.first()?, path(entry.get(2..)?))))
            .filter(|(tag, file)| match tag {
                // A new nested repository is a folder, and a sparse checkout
                // leaves a file with `S` out of the worktree.
                b'?' | b'S' | b's' => exists(file),
                tag => tag.is_ascii_lowercase(),
            })
            .map(|(_, file)| file)
            .collect();
        let from = head.unwrap_or_else(|| empty_tree(&self.project.current.format));
        let staged = [
            "diff-index",
            "--cached",
            "-z",
            "--raw",
            "--no-renames",
            from,
        ];
        let staged = parse_changes(&run(git_in(top).args(staged))?);
        files.extend(
            staged
                .into_iter()
                // A file that only left the index is new or ignored now, and
                // the list above knows which.
                .filter(|change| !change.submodule && change.status != b'D')
                .map(|change| change.path),
        );
        let (mut forget, mut read) = (Vec::new(), Vec::new());
        for file in files {
            let mut name = file.as_os_str().as_bytes().to_vec();
            name.push(0);
            if exists(&file) {
                read.extend_from_slice(&name);
            }
            forget.append(&mut name);
        }
        Ok((forget, read))
    }

    /// The message of a commit: the counts against `HEAD`, and the trailers.
    fn message(
        &self,
        entry: &Worktree,
        found: &Checkout,
        tree: &str,
        stashes: usize,
    ) -> Result<(String, Counts), Failure> {
        let head = entry.head.as_deref();
        let from = head.unwrap_or_else(|| empty_tree(&found.format));
        let changes = self.store.changes(from, tree)?;
        let count = |test: fn(&Change) -> bool| changes.iter().filter(|c| test(c)).count();
        let counts = [
            count(|change| !b"AD".contains(&change.status)),
            count(|change| change.status == b'A'),
            count(|change| change.status == b'D'),
        ];
        let branch = entry.branch.as_deref();
        let mut text = format!(
            "save {}: {} changed, {} new, {} deleted on {}\n\nWorktree: {}\n",
            self.store.name,
            counts[0],
            counts[1],
            counts[2],
            branch.unwrap_or("a detached HEAD"),
            entry.path.display()
        );
        if let Some(branch) = branch {
            let _ = writeln!(text, "Branch: {branch}");
        }
        if let Some(head) = head {
            let log = [
                "log",
                "-1",
                "--no-show-signature",
                "--format=%s",
                head,
                "--",
            ];
            let subject = line(self.store.git().args(log), b"")?;
            let _ = writeln!(text, "Head: {head} {subject}");
        }
        let _ = writeln!(text, "Stashes: {stashes}");
        let during = |file: &str| found.git_dir.join(file).exists();
        if during("rebase-merge") || during("rebase-apply/rebasing") {
            text.push_str("In-progress: rebase\n");
        } else if during("MERGE_HEAD") {
            text.push_str("In-progress: merge\n");
        }
        Ok((text, counts))
    }
}

/// Copy the index of a worktree, where it has one. The copy keeps the time
/// of the file, by which git knows an entry that it must read again.
fn copy_index(found: &Checkout, copy: &Path) -> Result<(), Failure> {
    let index = found.git_dir.join("index");
    if !index.exists() {
        return Ok(());
    }
    std::fs::copy(&index, copy)
        .and_then(|_| std::fs::metadata(&index)?.modified())
        .and_then(|time| {
            std::fs::File::options()
                .write(true)
                .open(copy)?
                .set_modified(time)
        })
        .map_err(|e| Failure::folder(copy, &e))?;
    if found.split_index {
        let whole = ["update-index", "--no-split-index"];
        run(git_in(&found.top).args(whole).env("GIT_INDEX_FILE", copy))?;
    }
    Ok(())
}
