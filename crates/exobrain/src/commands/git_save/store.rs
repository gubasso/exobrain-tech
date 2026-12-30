//! The parallel repository of a project, and the saves in it.
//!
//! Its one branch `saves` holds one commit for each save. The first parent
//! is the save before it, and each other parent is the commit of one
//! worktree. The tree holds two files: `refs` with the branches and the tags,
//! and `stashes` with the stash entries. `refs/keep/<object>` keeps each
//! object that a save names, so `git gc` removes none.

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsString;
use std::fmt::Write as _;
use std::fs::File;
use std::os::unix::ffi::{OsStrExt as _, OsStringExt as _};
use std::path::{Path, PathBuf};
use std::process::Command;

use sha2::{Digest as _, Sha256};

use super::git::{feed, fields, git_in, line, path, private_folder, run};
use crate::cli::git_save::LATEST;
use crate::error::{Failure, Kind};

/// The attributes of the parallel repository. `info/attributes` overrides
/// each `.gitattributes`, so no filter runs, and a file keeps each byte.
pub(super) const ATTRIBUTES: &str = "* -filter -text -ident -working-tree-encoding\n";

/// The branch that holds the saves.
const SAVES: &str = "refs/heads/saves";

/// The file that stands in a parallel repository while a prune works there.
const UNFINISHED: &str = "prune-unfinished";

/// The digits of an id in the text for a person.
const SHORT: usize = 12;

/// The short form of an id.
pub(super) fn short(id: &str) -> &str {
    id.get(..SHORT).unwrap_or(id)
}

/// The parallel repository of one project. It does not have to exist.
#[derive(Clone)]
pub(super) struct Store {
    /// The folder of the parallel repository.
    pub path: PathBuf,
    /// The name of the project folder.
    pub name: String,
    /// The main checkout that the saves belong to.
    pub project: PathBuf,
    /// Where git finds and writes objects besides the store.
    objects: Vec<(&'static str, OsString)>,
}

/// One save.
pub(super) struct Save {
    /// The commit on the branch `saves`.
    pub id: String,
    /// The tree with `refs` and `stashes`.
    pub tree: String,
    /// The time in seconds since 1970.
    pub time: i64,
    /// The commit of each worktree, the main checkout first.
    pub worktrees: Vec<String>,
}

/// The files of one worktree in a save.
#[derive(Clone)]
pub(super) struct Saved {
    /// The commit in the parallel repository.
    pub commit: String,
    /// The tree with the files.
    pub tree: String,
    /// The commit of `HEAD`.
    pub head: Option<String>,
    /// The whole message.
    pub message: String,
}

/// A stash entry, a branch, or a tag of a save.
pub(super) struct Named {
    /// The object in the parallel repository.
    pub object: String,
    /// The message of the stash entry, or the whole name of the ref.
    pub name: String,
}

impl Saved {
    /// The value of a trailer of the message.
    pub(super) fn trailer(&self, name: &str) -> Option<&str> {
        let mut lines = self.message.lines().skip(1);
        lines.find_map(|line| line.strip_prefix(name)?.strip_prefix(": "))
    }

    /// The path of the worktree.
    pub(super) fn path(&self) -> &str {
        self.trailer("Worktree").unwrap_or_default()
    }
}

/// How a file differs between two trees.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Change {
    /// The path from the top folder.
    pub path: PathBuf,
    /// `A` for new, `D` for deleted, and another letter for changed.
    pub status: u8,
    /// Whether one side is a submodule.
    pub submodule: bool,
    /// The object in the second tree.
    pub object: String,
}

/// Parse the raw form of `git diff-tree -z` and `git diff-index -z`.
pub(super) fn parse_changes(out: &[u8]) -> Vec<Change> {
    let mut parts = fields(out);
    let mut changes = Vec::new();
    while let (Some(about), Some(name)) = (parts.next(), parts.next()) {
        let about = String::from_utf8_lossy(about);
        let mut words = about.trim_start_matches(':').split(' ');
        let modes = [words.next(), words.next()];
        let submodule = modes.contains(&Some("160000"));
        changes.push(Change {
            path: path(name),
            submodule,
            object: words.nth(1).unwrap_or_default().to_owned(),
            status: words.next().map_or(b'M', |s| s.as_bytes()[0]),
        });
    }
    changes
}

/// The tree with no file, which git knows in each repository.
pub(super) fn empty_tree(format: &str) -> &'static str {
    if format == "sha256" {
        "6ef19b41225c5369f1c104d45d8d85efa9b057b53b14b4b9b939dd74decc5321"
    } else {
        "4b825dc642cb6eb9a060e54bf8d69288fbee4904"
    }
}

/// Folders in the form of `GIT_ALTERNATE_OBJECT_DIRECTORIES`: a colon between
/// two, and quotes around each, so a colon in a name splits none.
fn quoted_list(folders: &[PathBuf]) -> OsString {
    let mut list = Vec::new();
    for folder in folders {
        if !list.is_empty() {
            list.push(b':');
        }
        list.push(b'"');
        for byte in folder.as_os_str().as_bytes() {
            if matches!(byte, b'"' | b'\\') {
                list.push(b'\\');
            }
            list.push(*byte);
        }
        list.push(b'"');
    }
    OsString::from_vec(list)
}

impl Store {
    /// The parallel repository of the project at `folder`.
    pub(super) fn of(folder: &Path, bare: bool) -> Result<Self, Failure> {
        let digest = Sha256::digest(folder.as_os_str().as_encoded_bytes());
        let mut id = String::new();
        for byte in digest.iter().take(6) {
            let _ = write!(id, "{byte:02x}");
        }
        let saves = root()?;
        let name = |folder: Option<&Path>| {
            let name = folder.and_then(Path::file_name).unwrap_or_default();
            name.to_string_lossy().into_owned()
        };
        let at = |name: &str| saves.join(format!("{name}-{id}.git"));
        let (own, above) = (name(Some(folder)), name(folder.parent()));
        // A bare folder such as `.bare` says nothing about the project. The
        // folder that `--of` names can be one too, and can be gone.
        let hidden = own.starts_with('.');
        let name = if hidden && (bare || (!at(&own).exists() && at(&above).exists())) {
            above
        } else {
            own
        };
        Ok(Self {
            path: at(&name),
            name,
            project: folder.to_path_buf(),
            objects: Vec::new(),
        })
    }

    /// The parallel repository that stands at `path`.
    pub(super) fn at(path: &Path) -> Result<Self, Failure> {
        let file = path.join("description");
        let text = std::fs::read(&file).map_err(|e| Failure::folder(&file, &e))?;
        let project = super::git::path(text.strip_suffix(b"\n").unwrap_or(&text));
        let store = Self::of(&project, false)?;
        if project.is_absolute() && store.path == path {
            return Ok(store);
        }
        let message = "the parallel repository does not name its project";
        Err(Failure::new(Kind::StateFolder, message)
            .at(&file.display())
            .next("the next `exobrain git-save create` in that project corrects the file"))
    }

    /// The same store, where git writes each new object to `write` and also
    /// finds the objects of `read`.
    pub(super) fn beside(&self, write: Option<&Path>, read: &[&Path]) -> Self {
        let mut folders = vec![self.path.join("objects")];
        folders.extend(read.iter().map(|folder| folder.join("objects")));
        let list = quoted_list(&folders);
        let mut objects = vec![("GIT_ALTERNATE_OBJECT_DIRECTORIES", list)];
        if let Some(folder) = write {
            objects.push(("GIT_OBJECT_DIRECTORY", folder.into()));
        }
        Self {
            objects,
            ..self.clone()
        }
    }

    /// A git command on the parallel repository, started in `dir`.
    pub(super) fn git_from(&self, dir: &Path) -> Command {
        let mut git = git_in(dir);
        git.envs(self.objects.iter().cloned())
            // A reflog keeps the saves that a prune deletes.
            .args(["-c", "core.logAllRefUpdates=false"])
            .args(["-c", "core.splitIndex=false", "--git-dir"])
            .arg(&self.path);
        git
    }

    /// A git command on the parallel repository.
    pub(super) fn git(&self) -> Command {
        self.git_from(&self.path)
    }

    /// Share the lock with other readers until the file drops, so no save
    /// goes in between. Where no parallel repository exists, there is none.
    pub(super) fn share(&self) -> Result<Option<File>, Failure> {
        self.lock(File::lock_shared)
    }

    /// Hold the lock alone, where the parallel repository exists.
    pub(super) fn own(&self) -> Result<Option<File>, Failure> {
        self.lock(File::lock)
    }

    fn lock(&self, hold: impl Fn(&File) -> std::io::Result<()>) -> Result<Option<File>, Failure> {
        let error = |e| Failure::folder(&self.path, &e);
        match File::open(&self.path) {
            Ok(lock) => hold(&lock).map_err(error).map(|()| Some(lock)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(error(e)),
        }
    }

    /// Make the parallel repository where it is absent, and hold its lock
    /// until the file drops.
    pub(super) fn open(&self, format: &str) -> Result<File, Failure> {
        let info = self.path.join("info");
        private_folder(&info, true)?;
        let lock = File::open(&self.path).map_err(|e| Failure::folder(&self.path, &e))?;
        lock.lock().map_err(|e| Failure::folder(&self.path, &e))?;
        if !self.path.join("HEAD").exists() || self.tip()?.is_empty() {
            let file = info.join("attributes");
            std::fs::write(&file, ATTRIBUTES).map_err(|e| Failure::folder(&file, &e))?;
            let init = ["init", "-q", "--bare", "--template=", "-b", "saves"];
            run(self
                .git()
                .args(init)
                .arg(format!("--object-format={format}")))?;
            let tree = line(self.git().arg("mktree"), b"")?;
            let about = format!("the saves of {}", self.project.display());
            let root = line(self.git().args(["commit-tree", &tree, "-m", &about]), b"")?;
            run(self.git().args(["update-ref", SAVES, &root]))?;
        }
        // git reserves this file for a text that says what a repository is.
        let file = self.path.join("description");
        let text = [self.project.as_os_str().as_bytes(), b"\n"].concat();
        if std::fs::read(&file).ok().as_ref() != Some(&text) {
            std::fs::write(&file, text).map_err(|e| Failure::folder(&file, &e))?;
        }
        Ok(lock)
    }

    /// The newest commit of the branch `saves`, or an empty text.
    pub(super) fn tip(&self) -> Result<String, Failure> {
        let format = "--format=%(objectname)";
        line(self.git().args(["for-each-ref", format, SAVES]), b"")
    }

    /// Add a save after `tip`. This is the last step, so a save that fails
    /// is in no list.
    pub(super) fn add(&self, commit: &str, tip: &str) -> Result<(), Failure> {
        run(self.git().args(["update-ref", SAVES, commit, tip])).map(drop)
    }

    /// Copy each of `objects` with its history from the git folder `from`,
    /// and keep it for good.
    pub(super) fn keep(&self, objects: &BTreeSet<&str>, from: &Path) -> Result<(), Failure> {
        let kept = self.kept()?;
        let kept: BTreeSet<&str> = kept.lines().collect();
        let mut absent = String::new();
        for object in objects.difference(&kept) {
            let _ = writeln!(absent, "+{object}:refs/keep/{object}");
        }
        if absent.is_empty() {
            return Ok(());
        }
        fetch(&mut self.git(), &absent, from)
    }

    /// Each object that `keep` keeps, one on a line.
    fn kept(&self) -> Result<String, Failure> {
        let refs = ["for-each-ref", "--format=%(refname:lstrip=2)", "refs/keep"];
        line(self.git().args(refs), b"")
    }

    /// Each object that one of `saves` names: the commits of the worktrees,
    /// the branches, the tags, and the stash entries.
    fn objects(&self, saves: &[Save]) -> Result<BTreeSet<String>, Failure> {
        let files = saves.iter().fold(String::new(), |list, Save { tree, .. }| {
            list + tree + ":refs\n" + tree + ":stashes\n"
        });
        let out = feed(self.git().args(["cat-file", "--batch"]), files.as_bytes())?;
        // An object starts each line: of a file, and of the line before it.
        let mut objects: BTreeSet<String> = String::from_utf8_lossy(&out)
            .lines()
            .filter_map(|line| line.split(' ').next())
            .filter(|object| !object.is_empty())
            .map(str::to_owned)
            .collect();
        if let Some(absent) = objects.iter().find(|object| object.contains(':')) {
            let why = format!("{absent} is absent");
            return Err(Failure::new(Kind::GitFailed, "a save is not whole").because(&why));
        }
        objects.extend(saves.iter().flat_map(|save| save.worktrees.clone()));
        Ok(objects)
    }

    /// About how many bytes only the saves `go` need, and none of `stay`.
    pub(super) fn only_in(&self, go: &[Save], stay: &[Save]) -> Result<u64, Failure> {
        let mut list = String::new();
        for object in self.objects(go)? {
            let _ = writeln!(list, "{object}");
        }
        for object in self.objects(stay)? {
            let _ = writeln!(list, "^{object}");
        }
        let count = ["rev-list", "--objects", "--disk-usage", "--stdin"];
        let bytes = line(self.git().args(count), list.as_bytes())?;
        Ok(bytes.parse().unwrap_or_default())
    }

    /// Whether a prune stopped here.
    pub(super) fn is_unfinished(&self) -> bool {
        self.path.join(UNFINISHED).exists()
    }

    /// Take the save `id` and each older one off the list: git reads a commit
    /// in the file `shallow` as one with no parent.
    pub(super) fn cut(&self, id: &str) -> Result<(), Failure> {
        let [file, new, mark] =
            ["shallow", "shallow.new", UNFINISHED].map(|name| self.path.join(name));
        let write = || {
            File::create(mark)?.sync_all()?;
            let mut text = std::fs::read(&file).or_else(|e| match e.kind() {
                std::io::ErrorKind::NotFound => Ok(Vec::new()),
                _ => Err(e),
            })?;
            text.extend_from_slice(format!("{id}\n").as_bytes());
            std::fs::write(&new, text)?;
            // The old saves are gone after this, so the text must be on the
            // disk before git deletes an object.
            File::open(&new)?.sync_all()?;
            std::fs::rename(&new, &file)
        };
        write().map_err(|e| Failure::folder(&file, &e))
    }

    /// Delete each object that none of `saves`, all that are left, needs.
    pub(super) fn sweep(&self, saves: &[Save]) -> Result<(), Failure> {
        let needed = self.objects(saves)?;
        let mut old = String::new();
        for object in self.kept()?.lines().filter(|kept| !needed.contains(*kept)) {
            let _ = writeln!(old, "delete refs/keep/{object}");
        }
        feed(self.git().args(["update-ref", "--stdin"]), old.as_bytes())?;
        // A setting of the user, such as `gc.bigPackThreshold`, can keep an
        // object, and so can a reflog.
        let mut gc = self.git();
        gc.env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .args(["-c", "gc.reflogExpire=now"])
            .args(["-c", "gc.reflogExpireUnreachable=now"])
            .args(["gc", "-q", "--prune=now"]);
        run(&mut gc)?;
        let mark = self.path.join(UNFINISHED);
        std::fs::remove_file(&mark).map_err(|e| Failure::folder(&mark, &e))
    }

    /// Every save, the newest first.
    pub(super) fn saves(&self) -> Result<Vec<Save>, Failure> {
        if !self.path.join("HEAD").exists() || self.tip()?.is_empty() {
            return Ok(Vec::new());
        }
        let log = ["log", "--first-parent", "-z", "--no-show-signature"];
        let format = "--format=%H %T %ct %P";
        let out = run(self.git().args(log).args([format, SAVES, "--"]))?;
        Ok(String::from_utf8_lossy(&out)
            .split('\0')
            .filter_map(|save| {
                let mut words = save.split(' ').map(str::to_owned);
                let (id, tree) = (words.next()?, words.next()?);
                let time = words.next()?.parse().ok()?;
                // The first commit of the branch has no parent and is no save.
                words.next().filter(|before| !before.is_empty())?;
                Some(Save {
                    id,
                    tree,
                    time,
                    worktrees: words.collect(),
                })
            })
            .collect())
    }

    /// Find the save that `id` names.
    pub(super) fn find(&self, id: &str) -> Result<Save, Failure> {
        let mut saves = self.saves()?;
        let none = |message| Failure::new(Kind::NoSuchSave, message);
        if saves.is_empty() {
            let message = format!("no save of {}", self.project.display());
            return Err(none(message).next("`exobrain git-save create` makes one"));
        }
        if id == LATEST {
            return Ok(saves.swap_remove(0));
        }
        let long_enough = id.len() >= 4;
        saves.retain(|save| long_enough && save.id.starts_with(id));
        match saves.len() {
            1 => Ok(saves.swap_remove(0)),
            0 => Err(none(format!("no save has the id {id}"))
                .next("`exobrain git-save list` prints the ids")),
            n => Err(none(format!("{n} saves have an id that starts with {id}"))
                .next("give more digits of the id")),
        }
    }

    /// The worktrees of a save, or of several: one for each of `commits`, in
    /// that order. Two saves with the same files share one commit.
    pub(super) fn saved(&self, commits: &[String]) -> Result<Vec<Saved>, Failure> {
        if commits.is_empty() {
            return Ok(Vec::new());
        }
        let log = ["log", "--no-walk=unsorted", "-z", "--no-show-signature"];
        let format = "--format=%H%n%T%n%P%n%B";
        let out = feed(
            self.git().args(log).args([format, "--stdin"]),
            commits.join("\n").as_bytes(),
        )?;
        let out = String::from_utf8_lossy(&out);
        // git prints a commit once, however often the input names it.
        let found: BTreeMap<&str, Saved> = out
            .split('\0')
            .filter_map(|record| {
                let mut parts = record.splitn(4, '\n');
                let commit = parts.next()?;
                let saved = Saved {
                    commit: commit.to_owned(),
                    tree: parts.next()?.to_owned(),
                    head: Some(parts.next()?.to_owned()).filter(|head| !head.is_empty()),
                    message: parts.next()?.to_owned(),
                };
                Some((commit, saved))
            })
            .collect();
        let each = commits.iter();
        Ok(each
            .filter_map(|commit| found.get(commit.as_str()).cloned())
            .collect())
    }

    /// The branches and tags (`refs`) or the stash entries (`stashes`) of a
    /// save.
    pub(super) fn named(&self, save: &Save, file: &str) -> Result<Vec<Named>, Failure> {
        let blob = format!("{}:{file}", save.tree);
        let out = run(self.git().args(["cat-file", "blob", &blob]))?;
        Ok(String::from_utf8_lossy(&out)
            .lines()
            .filter_map(|line| line.split_once(' '))
            .map(|(object, name)| Named {
                object: object.to_owned(),
                name: name.to_owned(),
            })
            .collect())
    }

    /// The files that differ from the tree or commit `from` to `to`.
    pub(super) fn changes(&self, from: &str, to: &str) -> Result<Vec<Change>, Failure> {
        let raw = ["diff-tree", "-r", "-z", "--raw", "--no-renames"];
        run(self.git().args(raw).args([from, to])).map(|out| parse_changes(&out))
    }

    /// The files of a worktree in a save that differ from its `HEAD`.
    pub(super) fn work(&self, saved: &Saved) -> Result<Vec<Change>, Failure> {
        let format = if saved.commit.len() == 64 {
            "sha256"
        } else {
            "sha1"
        };
        let from = saved.head.as_deref().unwrap_or_else(|| empty_tree(format));
        self.changes(from, &saved.commit)
    }
}

/// The folder with the parallel repository of each project.
pub(super) fn root() -> Result<PathBuf, Failure> {
    let state = crate::stamp::state_root().ok_or_else(|| {
        Failure::new(Kind::StateFolder, "no state folder: HOME is not set")
            .next("set XDG_STATE_HOME to a folder")
    })?;
    Ok(state.join("exobrain/git-save"))
}

/// The bytes of all files below `folder`.
pub(super) fn size(folder: &Path) -> Result<u64, Failure> {
    let error = |e| Failure::folder(folder, &e);
    let mut sum = 0;
    for entry in std::fs::read_dir(folder).map_err(error)? {
        let entry = entry.map_err(error)?;
        let about = entry.metadata().map_err(error)?;
        sum += if about.is_dir() {
            size(&entry.path())?
        } else {
            about.len()
        };
    }
    Ok(sum)
}

/// Fetch `wants`, one refspec for each line, from a repository on this
/// machine. `git` is the command that receives them.
pub(super) fn fetch(git: &mut Command, wants: &str, from: &Path) -> Result<(), Failure> {
    // The objects are the user's own, so an old flaw in one stops no save.
    git.args(["-c", "protocol.version=2", "-c", "fetch.fsckObjects=false"])
        .args(["fetch", "-q", "--stdin"])
        .args(["--no-tags", "--no-write-fetch-head", "--no-prune"])
        .args(["--no-recurse-submodules", "--no-auto-maintenance"])
        .arg("--update-shallow")
        .arg(from);
    feed(git, wants.as_bytes()).map(drop).map_err(|e| {
        let partial = ["config", "--get-regexp", r"^remote\..*\.promisor$"];
        if run(git_in(from).args(partial)).is_err() {
            return e;
        }
        let message = "the repository is a partial clone, and some of its objects are absent";
        Failure::new(Kind::GitFailed, message)
            .next("`git fetch --refetch --no-filter` gets every object from the remote")
    })
}

#[cfg(test)]
mod tests {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt as _;
    use std::path::{Path, PathBuf};

    use super::{Saved, parse_changes, quoted_list};

    #[test]
    fn a_quoted_list_keeps_each_byte_of_a_folder() {
        let folders = [&b"/a:b"[..], b"/q\"\\", b"/\xff"];
        let folders = folders.map(|name| PathBuf::from(OsStr::from_bytes(name)));
        let list = quoted_list(&folders);
        assert_eq!(list.as_bytes(), b"\"/a:b\":\"/q\\\"\\\\\":\"/\xff\"");
    }

    #[test]
    fn a_change_keeps_its_path_its_state_and_its_object() {
        let out = b":100644 000000 aa 00 D\0a b\0:000000 160000 00 bb A\0sub\0";
        let found = parse_changes(out);
        assert_eq!(found[0].path, Path::new("a b"));
        assert_eq!((found[0].status, found[0].submodule), (b'D', false));
        assert_eq!((found[1].status, found[1].submodule), (b'A', true));
        assert_eq!(found[1].object, "bb");
        assert_eq!(found.len(), 2);
    }

    #[test]
    fn a_trailer_is_read_after_the_first_line() {
        let saved = Saved {
            commit: String::new(),
            tree: String::new(),
            head: None,
            message: "Branch: a name\n\nWorktree: /p/a: b\nBranch: x\n".to_owned(),
        };
        assert_eq!(saved.path(), "/p/a: b");
        assert_eq!(saved.trailer("Branch"), Some("x"));
        assert_eq!(saved.trailer("Head"), None);
    }
}
