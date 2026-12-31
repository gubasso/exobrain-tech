//! A scratch home with scratch git repositories, for the suites of `git-save`.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::time::SystemTime;

use serde_json::Value;
use sha2::{Digest as _, Sha256};

/// A home, a state root, and a `PATH` for `exobrain` that holds only `git`,
/// all below one scratch folder.
pub struct Scratch {
    dir: tempfile::TempDir,
}

impl Scratch {
    pub fn new() -> Self {
        let scratch = Self {
            dir: tempfile::tempdir().unwrap(),
        };
        for folder in ["home", "path"] {
            std::fs::create_dir(scratch.root().join(folder)).unwrap();
        }
        let git = super::which("git").unwrap();
        symlink(git, scratch.root().join("path/git")).unwrap();
        scratch
    }

    pub fn root(&self) -> PathBuf {
        std::fs::canonicalize(self.dir.path()).unwrap()
    }

    pub fn state(&self) -> PathBuf {
        self.root().join("state")
    }

    /// `program` in `dir`, with the environment of this scratch folder and
    /// the git identity in it. It holds no `EXOBRAIN_` variable of the caller.
    pub fn command(&self, program: &Path, dir: &Path) -> Command {
        let mut command = Command::new(program);
        for (name, _) in std::env::vars_os() {
            let text = name.to_string_lossy();
            if text.starts_with("GIT_") || text.starts_with("EXOBRAIN_") {
                command.env_remove(name);
            }
        }
        for role in ["AUTHOR", "COMMITTER"] {
            command
                .env(format!("GIT_{role}_NAME"), "t")
                .env(format!("GIT_{role}_EMAIL"), "t@t");
        }
        command
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("PATH", self.root().join("path"))
            .env("HOME", self.root().join("home"))
            .env("XDG_STATE_HOME", self.state())
            .env("XDG_DATA_HOME", self.root().join("data"))
            .env("XDG_CONFIG_HOME", self.root().join("config"))
            .env("XDG_CACHE_HOME", self.root().join("cache"))
            .current_dir(dir);
        command
    }

    /// Run `git` in `dir`, with success or without it. It has the `PATH` of
    /// the test run, because a git command can be a shell script that calls
    /// other tools.
    /// It starts no maintenance in the background, whose lock file comes and
    /// goes while a test compares folders.
    pub fn try_git(&self, dir: &Path, args: &[&str]) -> Output {
        let git = self.root().join("path/git");
        let mut command = self.command(&git, dir);
        command.env("PATH", std::env::var_os("PATH").unwrap());
        command.args(["-c", "maintenance.auto=false"]);
        command.args(args).output().unwrap()
    }

    /// Run `git` in `dir`, require success, and return its stdout.
    #[track_caller]
    pub fn git(&self, dir: &Path, args: &[&str]) -> String {
        let out = self.try_git(dir, args);
        assert!(out.status.success(), "git {args:?}: {}", stderr_of(&out));
        stdout_of(&out)
    }

    /// A git repository whose first commit holds `README.md` and `src/a.rs`.
    pub fn repo(&self, path: &str) -> PathBuf {
        let dir = self.root().join(path);
        write(&dir.join("README.md"), "first\n");
        write(&dir.join("src/a.rs"), "first\n");
        self.git(&dir, &["init", "-q", "-b", "main"]);
        self.git(&dir, &["add", "."]);
        self.git(&dir, &["commit", "-q", "-m", "start here"]);
        dir
    }

    /// A repository with each kind of work: a stash entry, a branch that is
    /// not merged, a tag, a changed file, and a new file.
    pub fn full_repo(&self, path: &str) -> PathBuf {
        let dir = self.repo(path);
        self.git(&dir, &["switch", "-q", "-c", "other"]);
        self.git(&dir, &["commit", "-q", "--allow-empty", "-m", "other"]);
        self.git(&dir, &["tag", "-a", "v1", "-m", "v1"]);
        self.git(&dir, &["switch", "-q", "main"]);
        write(&dir.join("README.md"), "in the stash\n");
        self.git(&dir, &["stash", "push", "-q", "-m", "kept aside"]);
        write(&dir.join("README.md"), "changed\n");
        write(&dir.join("new.txt"), "new\n");
        dir
    }

    /// An `exobrain git-save` invocation in `dir`.
    pub fn git_save(&self, dir: &Path, args: &[&str]) -> Command {
        let mut command = self.command(assert_cmd::cargo::cargo_bin!("exobrain"), dir);
        command.arg("git-save").args(args);
        command
    }

    /// Run `exobrain git-save`, require the exit code, and return the output.
    #[track_caller]
    pub fn exits(&self, code: i32, dir: &Path, args: &[&str]) -> Output {
        let out = self.git_save(dir, args).output().unwrap();
        assert_eq!(out.status.code(), Some(code), "{args:?}: {out:?}");
        out
    }

    /// The object that a successful call prints with `--json`.
    #[track_caller]
    pub fn json(&self, dir: &Path, args: &[&str]) -> Value {
        let out = self.exits(0, dir, &[args, &["--json"]].concat());
        serde_json::from_slice(&out.stdout).unwrap()
    }

    /// Make a save and return its id.
    #[track_caller]
    pub fn create(&self, dir: &Path) -> String {
        text(&self.json(dir, &["create"])["id"])
    }

    /// The id of each save, in the order of `list`.
    #[track_caller]
    pub fn ids(&self, dir: &Path) -> Vec<String> {
        let list = self.json(dir, &["list"]);
        items(&list["saves"])
            .iter()
            .map(|s| text(&s["id"]))
            .collect()
    }

    /// Give the saves of the project in `dir` these ages in days, the oldest
    /// first. Return the new ids, the newest first.
    #[track_caller]
    pub fn dated(&self, dir: &Path, days: &[u64]) -> Vec<String> {
        let store = self.parallel(dir);
        let old = self.ids(dir);
        assert_eq!(old.len(), days.len());
        let show = |format: &str, id: &str| {
            let out = self.git(&store, &["log", "-1", format, id]);
            out.trim().to_owned()
        };
        let now = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH);
        let now = now.unwrap().as_secs();
        let mut ids: Vec<String> = Vec::new();
        for (id, days) in old.iter().rev().zip(days) {
            let parents = show("--format=%P", id);
            let mut parents: Vec<&str> = parents.split(' ').collect();
            if let Some(before) = ids.last() {
                parents[0] = before;
            }
            let tree = show("--format=%T", id);
            let mut args = vec!["commit-tree", &tree, "-m", "save"];
            for parent in parents {
                args.extend(["-p", parent]);
            }
            let mut commit = self.command(&self.root().join("path/git"), &store);
            // One minute more, so the clock of the test never decides.
            let date = format!("@{} +0000", now - days * 86_400 - 60);
            commit.env("GIT_COMMITTER_DATE", date).args(args);
            let out = commit.output().unwrap();
            assert!(out.status.success(), "{out:?}");
            ids.push(stdout_of(&out).trim().to_owned());
        }
        self.git(
            &store,
            &["update-ref", "refs/heads/saves", ids.last().unwrap()],
        );
        ids.reverse();
        assert_eq!(self.ids(dir), ids);
        ids
    }

    /// The parallel repository of the project in `dir`.
    #[track_caller]
    pub fn parallel(&self, dir: &Path) -> PathBuf {
        PathBuf::from(text(&self.json(dir, &["path"])["path"]))
    }

    /// The content of `file` in the save `id`, for the worktree at `dir`.
    #[track_caller]
    pub fn saved_file(&self, dir: &Path, id: &str, file: &str) -> String {
        let view = self.json(dir, &["view", id]);
        let commit = text(&worktree(&view, dir)["commit"]);
        let object = format!("{commit}:{file}");
        self.git(&self.parallel(dir), &["cat-file", "blob", &object])
    }

    /// What git reports about the project in `dir`, its saves left out.
    pub fn project_state(&self, dir: &Path) -> [String; 4] {
        [
            &["status", "--porcelain"][..],
            &["diff", "--cached"],
            &["for-each-ref"],
            &["stash", "list", "--format=%H %gs"],
        ]
        .map(|args| self.git(dir, args))
    }
}

pub fn stdout_of(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

pub fn stderr_of(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

pub fn write(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

/// The text of a file, or nothing where the file is absent.
pub fn read(path: impl AsRef<Path>) -> String {
    std::fs::read_to_string(path).unwrap_or_default()
}

pub fn text(value: &Value) -> String {
    value.as_str().unwrap().to_owned()
}

pub fn items(value: &Value) -> &[Value] {
    value.as_array().unwrap()
}

/// The value of `key` in each entry of a list.
pub fn each(list: &Value, key: &str) -> BTreeSet<String> {
    items(list).iter().map(|entry| text(&entry[key])).collect()
}

/// The keys of an object.
pub fn keys(value: &Value) -> BTreeSet<&str> {
    let object = value.as_object().unwrap();
    object.keys().map(String::as_str).collect()
}

/// The part of a save that belongs to the worktree at `dir`.
pub fn worktree<'a>(view: &'a Value, dir: &Path) -> &'a Value {
    let path = dir.to_str().unwrap();
    let mut trees = items(&view["worktrees"]).iter();
    trees.find(|tree| tree["path"] == path).unwrap()
}

/// Each file of a list as `<state> <path>`.
pub fn states(files: &Value) -> BTreeSet<String> {
    items(files)
        .iter()
        .map(|f| format!("{} {}", text(&f["state"]), text(&f["path"])))
        .collect()
}

/// The first twelve digits of the SHA-256 of a path.
pub fn twelve_digits(path: &Path) -> String {
    let digest = Sha256::digest(path.to_str().unwrap());
    digest[..6].iter().fold(String::new(), |mut text, byte| {
        write!(text, "{byte:02x}").unwrap();
        text
    })
}

pub fn set<const N: usize>(entries: [&str; N]) -> BTreeSet<String> {
    entries.map(str::to_owned).into()
}
