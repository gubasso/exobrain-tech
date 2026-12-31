//! Make a save: the tree of each worktree, its commit, and the save itself.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::os::unix::ffi::OsStrExt as _;
use std::path::{Path, PathBuf};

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

/// The files whose entry in the index does not count.
#[derive(Default)]
struct Unindexed {
    /// All of them, each name with a NUL after it.
    forget: Vec<u8>,
    /// Those that exist, in the same form.
    read: Vec<u8>,
    /// Those that a special file hides. The version of `HEAD` stands for them.
    hidden: BTreeSet<PathBuf>,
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
        let Unindexed {
            forget,
            read,
            hidden,
        } = {
            // This git knows no filter of the project, and it compares no
            // content where the size or the time of a file tells enough.
            let changed = run(git().args(["diff-files", "-z", "--name-only"]))?;
            self.unindexed(found, head, &changed)?
        };
        if !forget.is_empty() {
            let from_stdin = ["update-index", "-z", "--stdin"];
            let drop = ["update-index", "-z", "--force-remove", "--stdin"];
            feed(git().args(drop), &forget)?;
            let [update, z, stdin] = from_stdin;
            feed(git().args([update, z, "--add", "--replace", stdin]), &read)?;
        }
        run(git().args(["add", "-u"]))?;
        if let (Some(head), false) = (head, hidden.is_empty()) {
            let listed = run(git_in(&found.top).args(["ls-tree", "-r", "-z", head]))?;
            let mut entries = Vec::new();
            for entry in fields(&listed) {
                let name = entry.splitn(2, |byte| *byte == b'\t').nth(1);
                if name.is_some_and(|name| hidden.contains(&path(name))) {
                    entries.extend_from_slice(entry);
                    entries.push(0);
                }
            }
            let put = ["update-index", "-z", "--add", "--replace", "--index-info"];
            feed(git().args(put), &entries)?;
        }
        line(git().arg("write-tree"), b"")
    }

    /// The files that git must read again, whatever the index says: each new
    /// file, each file whose changes the index hides, and each file with a
    /// staged version, because its object is only in the project. And each
    /// file that a special file hides, because git cannot read it.
    fn unindexed(
        &self,
        found: &Checkout,
        head: Option<&str>,
        changed: &[u8],
    ) -> Result<Unindexed, Failure> {
        let top = &found.top;
        let exists = |file: &Path| place(top, file) == Place::File;
        let is_hidden = |file: &Path| matches!(place(top, file), Place::Special(_));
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
                b'?' => exists(file),
                b'S' | b's' => exists(file) || is_hidden(file),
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
                .filter(|change| {
                    (!change.submodule && change.status != b'D') || is_hidden(&change.path)
                })
                .map(|change| change.path),
        );
        files.extend(fields(changed).map(path).filter(|file| is_hidden(file)));
        let mut found = Unindexed::default();
        for file in files {
            let mut name = file.as_os_str().as_bytes().to_vec();
            name.push(0);
            if exists(&file) {
                found.read.extend_from_slice(&name);
            }
            found.forget.append(&mut name);
            if is_hidden(&file) {
                found.hidden.insert(file);
            }
        }
        Ok(found)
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
