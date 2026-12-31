//! The automatic save of `exobrain git-save`, in a scratch home with its own
//! state, data, and configuration folders. The test names carry the
//! requirement of `_docs/specs/SPEC-automatic-save.md` they verify, so each
//! `Verify:` filter selects its test. No repository here has a hook or a
//! setting that starts a command.

#![allow(
    clippy::unwrap_used,
    clippy::panic,
    reason = "a test aborts on a broken fixture"
)]

mod support;

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsString;
use std::fs::Permissions;
use std::io::{Read as _, Seek as _, SeekFrom, Write as _};
use std::os::unix::fs::{PermissionsExt as _, symlink};
use std::os::unix::process::CommandExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::time::{Duration, Instant};

use serde_json::Value;

use support::scratch::{Scratch, items, keys, read, stderr_of, stdout_of, text, write};
use support::write_script;

/// A git in place of the real one. It logs its process id and arguments, and
/// whether it ignores SIGPIPE. A call that starts with an option, or with
/// `rev-parse`, belongs to `exobrain` and goes to the real git. Every other
/// call does nothing, so no test loses work or reaches the network with it.
const STUB_GIT: &str = r#"#!/bin/sh
case "$1" in -*|rev-parse) exec '@GIT@' "$@" ;; esac
line="$$"
for arg in "$@"; do line="$line <$arg>"; done
while read -r key value; do
    if [ "$key" = SigIgn: ]; then line="$line ignores $value"; fi
done < /proc/self/status
echo "$line" >> '@LOG@'
case "$1" in
exit) exit "$2" ;;
echo) read -r input; echo "got $input, $MARK" ;;
esac
"#;

/// Each command that a built-in rule names.
const SAVES: [&str; 44] = [
    "reset",
    "reset --hard",
    "reset HEAD~1",
    "restore .",
    "checkout main",
    "switch main",
    "clean -fd",
    "rebase main",
    "rm -f README.md",
    "branch -d x",
    "branch --delete x",
    "branch --del x",
    "branch -D x",
    "branch -rd origin/x",
    "branch x -D",
    "branch -M x",
    "branch -C x",
    "branch -f x main",
    "branch --force x main",
    "branch --delete-merged main",
    "tag -d v1",
    "tag --delete v1",
    "tag -f v1",
    "tag --force v1",
    "stash drop",
    "stash clear",
    "stash pop",
    "worktree remove --force ../x",
    "merge --abort",
    "merge --ab",
    "cherry-pick --abort",
    "cherry-pick --skip",
    "revert --abort",
    "revert --skip",
    "am --abort",
    "am --skip",
    "-c a.b=c reset --hard",
    "-C . reset --hard",
    "--no-pager reset --hard",
    "--git-dir .git reset --hard",
    "--git-dir=.git reset --hard",
    "--work-tree . reset --hard",
    "-p -c a.b=c -C . branch -D x",
    "clean -n",
];

/// Commands that no built-in rule names.
const SAVES_NOT: [&str; 23] = [
    "",
    "status",
    "log reset",
    "diff",
    "fetch",
    "commit --amend",
    "branch",
    "branch x",
    "branch --show-current",
    "branch --list",
    "branch -- -D",
    "tag",
    "tag v2",
    "tag -l",
    "stash",
    "stash list",
    "stash push -m drop",
    "worktree list",
    "worktree add ../remove",
    "merge main",
    "cherry-pick main",
    "-C reset status",
    "-c reset.x=y log",
];

/// A scratch home where the script stands in front of git.
struct Host {
    scratch: Scratch,
}

impl Host {
    /// A home with no user file and no script.
    fn bare() -> Self {
        let host = Self {
            scratch: Scratch::new(),
        };
        for folder in ["config", "data", "home/Projects"] {
            std::fs::create_dir_all(host.root().join(folder)).unwrap();
        }
        symlink(
            assert_cmd::cargo::cargo_bin!("exobrain"),
            host.root().join("path/exobrain"),
        )
        .unwrap();
        host
    }

    /// A home with the script, and the automatic save on in `~/Projects/`.
    #[track_caller]
    fn new() -> Self {
        let host = Self::bare();
        host.configure("folders = [\"~/Projects/\"]\n");
        host.setup(0, &["--folder", host.projects().to_str().unwrap(), "--yes"]);
        host
    }

    fn root(&self) -> PathBuf {
        self.scratch.root()
    }

    fn projects(&self) -> PathBuf {
        self.root().join("home/Projects")
    }

    fn file(&self) -> PathBuf {
        self.root().join("config/exobrain/git-save.toml")
    }

    fn script(&self) -> PathBuf {
        self.root().join("data/exobrain/git-save/bin/git")
    }

    /// The uninstall script and the list of created files. They stay after
    /// `setup --remove`, because the script can still remove exobrain.
    fn of_the_uninstall(&self) -> [PathBuf; 2] {
        let script = self.root().join("data/exobrain/uninstall.sh");
        [script, self.scratch.state().join("exobrain/created-files")]
    }

    /// The files, without the uninstall script and its folder.
    fn own_files(&self) -> BTreeMap<PathBuf, String> {
        let mut files = self.files();
        let script = &self.of_the_uninstall()[0];
        files.remove(script);
        files.remove(script.parent().unwrap());
        files
    }

    /// Each file with the start `edited-git` in the state folder, by its name.
    fn moved(&self) -> BTreeMap<String, String> {
        let entries = std::fs::read_dir(self.scratch.state().join("exobrain"));
        let paths = entries.into_iter().flatten().map(|e| e.unwrap().path());
        paths
            .map(|path| (path.file_name().unwrap().to_str().unwrap().to_owned(), path))
            .filter(|(name, _)| name.starts_with("edited-git"))
            .map(|(name, path)| (name, read(path)))
            .collect()
    }

    fn configure(&self, text: &str) {
        write(&self.file(), text);
    }

    /// A `PATH` with these folders of the scratch home.
    fn path(&self, folders: &[&str]) -> OsString {
        let folders = folders.iter().map(|folder| self.root().join(folder));
        std::env::join_paths(folders).unwrap()
    }

    /// `program` in `dir`, with the script in front of git.
    fn command(&self, program: &Path, dir: &Path, args: &[&str]) -> Command {
        let mut command = self.scratch.command(program, dir);
        command
            .env("PATH", self.path(&["data/exobrain/git-save/bin", "path"]))
            .stdin(Stdio::null())
            .args(args);
        command
    }

    /// `exobrain git-save` in `dir`.
    fn git_save(&self, dir: &Path, args: &[&str]) -> Command {
        let program = assert_cmd::cargo::cargo_bin!("exobrain");
        self.command(program, dir, &[&["git-save"], args].concat())
    }

    /// Run `exobrain git-save`, and require the exit code.
    #[track_caller]
    fn exits(&self, code: i32, dir: &Path, args: &[&str]) -> Output {
        expect(code, &mut self.git_save(dir, args))
    }

    /// Run `exobrain git-save setup`, and require the exit code.
    #[track_caller]
    fn setup(&self, code: i32, args: &[&str]) -> Output {
        self.exits(code, &self.root(), &[&["setup"], args].concat())
    }

    /// `git` as a user calls it, through the script.
    fn through(&self, dir: &Path, args: &[&str]) -> Command {
        self.command(&self.script(), dir, args)
    }

    /// Run `git` through the script, and require the exit code.
    #[track_caller]
    fn git(&self, code: i32, dir: &Path, args: &[&str]) -> Output {
        expect(code, &mut self.through(dir, args))
    }

    /// What `run --dry-run --json` says about a command.
    #[track_caller]
    fn dry_run(&self, dir: &Path, args: &[&str]) -> Value {
        let args = [&["run", "--dry-run", "--json", "--"], args].concat();
        serde_json::from_slice(&self.exits(0, dir, &args).stdout).unwrap()
    }

    /// Whether `run` saves before a command.
    #[track_caller]
    fn saves(&self, dir: &Path, command: &str) -> bool {
        let args: Vec<&str> = command.split_whitespace().collect();
        self.dry_run(dir, &args)["saves"].as_bool().unwrap()
    }

    /// Put the stub in front of the real git.
    fn stub(&self) -> PathBuf {
        let log = self.root().join("stub.log");
        let git = support::which("git").unwrap();
        let text = STUB_GIT
            .replace("@GIT@", git.to_str().unwrap())
            .replace("@LOG@", log.to_str().unwrap());
        std::fs::remove_file(self.root().join("path/git")).unwrap();
        write_script(&self.root().join("path/git"), &text);
        log
    }

    /// Every file and folder of the scratch home, with the content of a file.
    fn files(&self) -> BTreeMap<PathBuf, String> {
        let mut found = BTreeMap::new();
        let mut folders = ["home", "config", "data"]
            .map(|f| self.root().join(f))
            .to_vec();
        while let Some(folder) = folders.pop() {
            for entry in std::fs::read_dir(&folder).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    folders.push(path.clone());
                }
                found.insert(path.clone(), read(&path));
            }
        }
        found
    }
}

#[track_caller]
fn expect(code: i32, command: &mut Command) -> Output {
    let out = command.output().unwrap();
    assert_eq!(out.status.code(), Some(code), "{command:?}: {out:?}");
    out
}

/// The lines that `exobrain` itself printed on stderr.
fn own_lines(out: &Output) -> Vec<String> {
    let text = stderr_of(out);
    let own = text.lines().filter(|l| l.starts_with("exobrain git-save"));
    own.map(str::to_owned).collect()
}

/// The TOML string in an error that excludes the project.
#[track_caller]
fn exclusion(error: &str) -> String {
    let (_, rest) = error.split_once("add \"!").unwrap();
    let (line, _) = rest.split_once(" to folders in ").unwrap();
    format!("\"!{line}")
}

/// VERIFIES automatic-save:run-saves-first
#[test]
fn automatic_save_run_saves_first() {
    let host = Host::new();
    let a = host.scratch.full_repo("home/Projects/a");
    let b = host.scratch.full_repo("home/Projects/b");
    for args in [
        &["status"][..],
        &["branch", "--show-current"],
        &["stash", "list"],
    ] {
        host.git(0, &a, args);
        assert_eq!(host.scratch.ids(&a), Vec::<String>::new(), "{args:?}");
    }

    host.git(0, &a, &["-C", "../b", "reset", "--hard"]);
    assert_eq!(read(b.join("README.md")), "first\n");
    let id = host.scratch.ids(&b).remove(0);
    let saved = host.scratch.saved_file(&b, &id, "README.md");
    assert_eq!(saved, "changed\n");
    assert_eq!(host.scratch.ids(&a), Vec::<String>::new());

    let mut branch = host.through(&b, &["branch", "-D", "other"]);
    let folders = [("GIT_DIR", a.join(".git")), ("GIT_WORK_TREE", a.clone())];
    expect(0, branch.envs(folders));
    assert_eq!(host.scratch.ids(&a).len(), 1);
    assert_eq!(host.scratch.ids(&b).len(), 1);
    let restore = ["restore", "latest", "--branch", "other"];
    host.scratch.exits(0, &a, &restore);

    let outside = host.projects();
    let direct = host.scratch.try_git(&outside, &["reset", "--hard"]);
    let through = host.git(
        direct.status.code().unwrap(),
        &outside,
        &["reset", "--hard"],
    );
    assert_eq!(stderr_of(&through), stderr_of(&direct));
}

/// VERIFIES automatic-save:run-saves-first
#[test]
fn automatic_save_run_saves_first_as_the_dry_run_says() {
    let host = Host::new();
    let repo = host.scratch.full_repo("home/Projects/foo");
    let log = host.stub();
    for args in [
        &["reset", "--hard"][..],
        &["branch", "-D", "other"],
        &["stash", "pop"],
        &["status"],
        &["branch", "other2"],
    ] {
        let said = host.dry_run(&repo, args);
        assert_eq!(read(&log), "", "{args:?}");
        let documented = ["schema_version", "command", "saves", "rule", "folder"];
        assert_eq!(keys(&said), documented.into());
        assert_eq!(said["command"], args[0]);
        assert_eq!(said["rule"].is_null(), !said["saves"].as_bool().unwrap());
        let did = !own_lines(&host.git(0, &repo, args)).is_empty();
        assert_eq!(said["saves"], did, "{args:?}: {said}");
        std::fs::remove_file(&log).unwrap();
    }
    let said = host.dry_run(&repo, &["branch", "-D", "other"]);
    assert_eq!(said["rule"]["value"], "branch -D");
    assert_eq!(said["rule"]["level"], "default");
    assert_eq!(said["folder"]["value"], "~/Projects/");
    assert_eq!(said["folder"]["line"], 1);

    let args = ["run", "--dry-run", "--", "branch", "-D", "other"];
    let text = stdout_of(&host.exits(0, &repo, &args));
    for part in ["branch -D", "~/Projects/"] {
        assert!(text.contains(part), "{part}: {text}");
    }
}

/// A repository in the middle of `operation`, with a conflict in two files,
/// one of them solved.
#[track_caller]
fn half_solved(scratch: &Scratch, folder: &str, operation: &str) -> PathBuf {
    let repo = scratch.repo(folder);
    let both = |text: &str| {
        write(&repo.join("README.md"), text);
        write(&repo.join("src/a.rs"), text);
    };
    scratch.git(&repo, &["switch", "-q", "-c", "topic"]);
    both("topic\n");
    scratch.git(&repo, &["commit", "-q", "-a", "-m", "topic"]);
    let patch = scratch.git(&repo, &["format-patch", "-1", "--stdout"]);
    write(&scratch.root().join("topic.patch"), &patch);
    scratch.git(&repo, &["switch", "-q", "main"]);
    both("main\n");
    scratch.git(&repo, &["commit", "-q", "-a", "-m", "main"]);
    both("newest\n");
    scratch.git(&repo, &["commit", "-q", "-a", "-m", "newest"]);
    let args = match operation {
        "merge" => &["merge", "topic"][..],
        "rebase" => &["rebase", "topic"],
        "cherry-pick" => &["cherry-pick", "topic"],
        "revert" => &["revert", "--no-edit", "HEAD~1"],
        _ => &["am", "-3", "../../../topic.patch"],
    };
    let out = scratch.try_git(&repo, args);
    assert!(!out.status.success(), "{operation}: {out:?}");
    let conflict = read(repo.join("README.md"));
    assert!(conflict.contains("<<<<<<<"), "{operation}: {conflict}");
    write(&repo.join("README.md"), "solved\n");
    repo
}

/// VERIFIES automatic-save:run-saves-first
#[test]
fn automatic_save_run_saves_first_before_a_conflict_ends() {
    for (operation, end) in [
        ("merge", "--abort"),
        ("rebase", "--abort"),
        ("cherry-pick", "--abort"),
        ("cherry-pick", "--skip"),
        ("revert", "--abort"),
        ("revert", "--skip"),
        ("am", "--abort"),
        ("am", "--skip"),
    ] {
        let host = Host::new();
        let repo = half_solved(&host.scratch, "home/Projects/foo", operation);
        host.git(0, &repo, &[operation, end]);
        let readme = repo.join("README.md");
        assert_ne!(read(&readme), "solved\n", "{operation} {end} loses nothing");
        host.exits(0, &repo, &["restore", "latest", "README.md"]);
        assert_eq!(read(&readme), "solved\n", "{operation} {end}");
    }
}

/// VERIFIES automatic-save:a-failed-save-stops-the-command
#[test]
fn automatic_save_a_failed_save_stops_the_command() {
    let host = Host::new();
    let repo = host.scratch.full_repo("home/Projects/foo");
    let blocked = host.root().join("blocked");
    write(&blocked, "");
    let mut reset = host.through(&repo, &["reset", "--hard"]);
    let out = expect(2, reset.env("XDG_STATE_HOME", &blocked));
    assert_eq!(read(repo.join("README.md")), "changed\n");
    assert_eq!(stdout_of(&out), "");
    let error = stderr_of(&out);
    let first = error.lines().next().unwrap();
    assert_eq!(
        first,
        "exobrain git-save: saved nothing, so git reset did not run"
    );
    for part in [
        "  where: ",
        "  why:   ",
        "  hint:  ",
        blocked.to_str().unwrap(),
    ] {
        assert!(error.contains(part), "{part}: {error}");
    }
    let mut status = host.through(&repo, &["status"]);
    expect(0, status.env("XDG_STATE_HOME", &blocked));

    // One file that nobody can read stops the save, and the error names it.
    let secret = repo.join("closed.txt");
    write(&secret, "x\n");
    std::fs::set_permissions(&secret, Permissions::from_mode(0o000)).unwrap();
    if std::fs::read(&secret).is_err() {
        let error = stderr_of(&host.git(2, &repo, &["reset", "--hard"]));
        assert!(error.contains("closed.txt"), "{error}");
        assert_eq!(read(repo.join("README.md")), "changed\n");
    }
}

/// VERIFIES automatic-save:a-failed-save-stops-the-command
#[test]
fn automatic_save_a_failed_save_stops_the_command_where_no_save_is_possible() {
    let host = Host::new();
    let source = host.scratch.full_repo("source");
    let projects = host.projects();
    host.scratch
        .git(&source, &["config", "uploadpack.allowFilter", "true"]);
    let url = format!("file://{}", source.display());
    let clone = |args: &[&str]| {
        host.scratch
            .git(&projects, &[&["clone", "-q"], args].concat())
    };
    clone(&["--bare", &url, "bare.git"]);
    clone(&["--filter=blob:none", "--no-checkout", &url, "partial"]);

    for (name, args, hint) in [
        (
            "bare.git",
            &["branch", "-D", "other"][..],
            "git -C <worktree>",
        ),
        ("partial", &["reset", "--soft", "HEAD"], "folders"),
    ] {
        let dir = projects.join(name);
        host.configure("folders = [\"~/Projects/\"]\n");
        host.git(0, &dir, &["branch"]);
        let error = stderr_of(&host.git(2, &dir, args));
        assert!(error.contains(hint), "{name}: {error}");
        let line = exclusion(&error);
        host.configure(&format!("folders = [\"~/Projects/\", {line}]\n"));
        host.git(0, &dir, args);
    }
}

/// VERIFIES automatic-save:a-failed-save-stops-the-command
#[test]
fn automatic_save_a_failed_save_stops_the_command_with_a_hint_that_works() {
    let host = Host::new();
    let blocked = host.root().join("blocked");
    write(&blocked, "");
    let other = host.scratch.repo("home/Projects/other");
    for name in ["!a*b?c", "[d]{e,f}", "g\"h'i\\j", " k ", "#l"] {
        host.configure("folders = [\"~/Projects/\"]\n");
        let repo = host.scratch.repo(&format!("home/Projects/{name}"));
        let reset = || {
            let mut reset = host.through(&repo, &["reset", "--hard"]);
            reset.env("XDG_STATE_HOME", &blocked);
            reset
        };
        let line = exclusion(&stderr_of(&expect(2, &mut reset())));
        host.configure(&format!("folders = [\"~/Projects/\", {line}]\n"));
        expect(0, &mut reset());
        assert!(host.saves(&other, "reset --hard"), "{name}: {line}");
    }
}

/// VERIFIES automatic-save:run-becomes-git
#[test]
fn automatic_save_run_becomes_git() {
    let host = Host::new();
    let repo = host.scratch.full_repo("home/Projects/foo");
    let log = host.stub();
    for code in [0, 1, 2, 77, 128] {
        host.git(code, &repo, &["exit", &code.to_string()]);
    }

    let args = ["echo", "a b", "", "--", "--json", "*"];
    let mut echo = host.through(&repo, &args);
    echo.env("MARK", "marked").stdin(Stdio::piped());
    let mut child = echo.stdout(Stdio::piped()).spawn().unwrap();
    let id = child.id();
    child.stdin.take().unwrap().write_all(b"input\n").unwrap();
    let out = child.wait_with_output().unwrap();
    assert_eq!(stdout_of(&out), "got input, marked\n");
    let last = read(&log).lines().last().unwrap().to_owned();
    let expected = format!("{id} <echo> <a b> <> <--> <--json> <*> ignores ");
    let ignored = last.strip_prefix(&expected).unwrap();
    // SIGPIPE has the number 13, so it is bit 12 of the mask.
    let ignored = u64::from_str_radix(ignored, 16).unwrap();
    assert_eq!(ignored & (1 << 12), 0, "git ignores SIGPIPE");

    // The process stays the same after a save too.
    let reset = host
        .through(&repo, &["reset", "--hard"])
        .stderr(Stdio::piped())
        .spawn();
    let reset = reset.unwrap();
    let id = reset.id();
    let out = reset.wait_with_output().unwrap();
    assert_eq!(own_lines(&out).len(), 1, "{out:?}");
    let last = read(&log).lines().last().unwrap().to_owned();
    assert!(
        last.starts_with(&format!("{id} <reset> <--hard>")),
        "{last}"
    );
}

/// VERIFIES automatic-save:run-becomes-git
#[test]
fn automatic_save_run_becomes_git_at_once_with_no_rule() {
    let host = Host::new();
    let repo = host.scratch.repo("home/Projects/foo");
    let log = host.root().join("starts.log");
    let git = support::which("git").unwrap();
    std::fs::remove_file(host.root().join("path/git")).unwrap();
    let count = format!(
        "#!/bin/sh\necho start >> '{}'\nexec '{}' \"$@\"\n",
        log.display(),
        git.display()
    );
    write_script(&host.root().join("path/git"), &count);
    host.configure(
        "folders = [\"~/Projects/\"]\n\
            commands = [\"commit --amend\"]\n\
            [projects.\"~/Projects/foo\"]\n\
            commands = [\"merge\"]\n",
    );
    let out = host.git(0, &repo, &["status"]);
    assert_eq!(read(&log), "start\n");
    assert_eq!(own_lines(&out), Vec::<String>::new());
}

/// VERIFIES automatic-save:run-becomes-git
#[test]
fn automatic_save_run_becomes_git_past_each_copy_of_the_script() {
    let host = Host::new();
    let repo = host.scratch.full_repo("home/Projects/foo");
    let linked = host.root().join("linked");
    std::fs::create_dir(&linked).unwrap();
    symlink(host.script(), linked.join("git")).unwrap();
    write_script(&host.root().join("copied/git"), &read(host.script()));
    let script = "data/exobrain/git-save/bin";
    let path = host.path(&[script, "linked", "copied", script, "path"]);

    let mut status = host.through(&repo, &["status"]);
    expect(0, status.env("PATH", &path));
    let mut reset = host.through(&repo, &["reset", "--hard"]);
    let out = expect(0, reset.env("PATH", &path));
    assert_eq!(own_lines(&out).len(), 1, "{out:?}");
    assert_eq!(host.scratch.ids(&repo).len(), 1);
}

/// VERIFIES automatic-save:run-becomes-git
#[test]
fn automatic_save_run_becomes_git_with_no_second_save() {
    let host = Host::new();
    // A save itself runs each of these commands.
    host.configure(
        "folders = [\"~/\", \"/\"]\n\
            commands = [\"fetch\", \"rev-parse\", \"worktree\", \"commit-tree\", \"gc\"]\n",
    );
    let repo = host.scratch.full_repo("home/Projects/foo");
    let out = host.git(0, &repo, &["rev-parse", "HEAD"]);
    assert_eq!(own_lines(&out).len(), 1, "{out:?}");
    assert_eq!(host.scratch.ids(&repo).len(), 1);

    write(&repo.join("README.md"), "again\n");
    let out = host.exits(0, &repo, &["create"]);
    assert_eq!(own_lines(&out), Vec::<String>::new());
    assert_eq!(host.scratch.ids(&repo).len(), 2);
    let saves = host.root().join("state/exobrain/git-save");
    let stores = std::fs::read_dir(saves).unwrap().filter(|entry| {
        let path = entry.as_ref().unwrap().path();
        path.extension().is_some_and(|ext| ext == "git")
    });
    assert_eq!(stores.count(), 1, "a save got a save of its own");
}

/// A git that logs its `PATH` and the variable of the script, and then becomes the real one.
#[track_caller]
fn logging_git(host: &Host, folder: &str) -> PathBuf {
    let log = host.root().join(format!("{folder}.log"));
    let git = support::which("git").unwrap();
    let (at, git) = (log.display(), git.display());
    let text = format!(
        "#!/bin/sh\necho \"<$PATH>$EXOBRAIN_GIT_SAVE_SCRIPT\" >> '{at}'\nexec '{git}' \"$@\"\n"
    );
    let file = host.root().join(folder).join("git");
    let _ = std::fs::remove_file(&file);
    write_script(&file, &text);
    log
}

/// A `PATH` of one folder, whose `git` is a link to the script.
#[track_caller]
fn only_the_script(host: &Host) -> PathBuf {
    let small = host.root().join("small");
    std::fs::create_dir(&small).unwrap();
    symlink(host.script(), small.join("git")).unwrap();
    small
}

/// VERIFIES automatic-save:run-becomes-git
#[test]
fn automatic_save_run_becomes_git_that_the_setup_recorded() {
    let host = Host::new();
    let repo = host.scratch.full_repo("home/Projects/foo");
    let log = logging_git(&host, "path");
    let small = only_the_script(&host);
    let new = host.projects().join("new");
    std::fs::create_dir(&new).unwrap();
    let git = |dir: &Path, args: &[&str]| {
        let mut git = host.command(&small.join("git"), dir, args);
        expect(0, git.env("PATH", &small))
    };
    git(&new, &["init", "-q"]);
    assert!(new.join(".git").is_dir());
    let before = read(repo.join("README.md"));
    let status = git(&repo, &["status", "--porcelain"]);
    assert!(stdout_of(&status).contains("README.md"), "{status:?}");
    assert_eq!(own_lines(&status), Vec::<String>::new());
    let reset = git(&repo, &["reset", "--hard"]);
    assert_eq!(own_lines(&reset).len(), 1, "{reset:?}");
    assert_ne!(read(repo.join("README.md")), before);

    // git itself gets the PATH of its caller, and a save one with the folder
    // of the recorded git. No PATH is empty or has an empty entry.
    let log = read(&log);
    let paths = [small.clone(), host.root().join("path")];
    let allowed = paths.map(|path| format!("<{}>", path.display()));
    let seen: BTreeSet<_> = log.lines().map(str::to_owned).collect();
    assert_eq!(seen, BTreeSet::from(allowed));

    // The commands that a user calls after the save find the same git.
    for args in [
        &["list"][..],
        &["view", "latest"],
        &["restore", "latest", "README.md"],
        &["create"],
    ] {
        expect(0, host.git_save(&repo, args).env("PATH", &small));
    }
    assert_eq!(read(repo.join("README.md")), before);

    // A rule for a command of the save itself makes one save and no second.
    host.configure("folders = [\"~/\", \"/\"]\ncommands = [\"rev-parse\", \"gc\", \"worktree\"]\n");
    write(&repo.join("README.md"), "again\n");
    let out = git(&repo, &["rev-parse", "HEAD"]);
    assert_eq!(own_lines(&out).len(), 1, "{out:?}");
    let saves = host.root().join("state/exobrain/git-save");
    let saves = std::fs::read_dir(saves).unwrap().map(|e| e.unwrap().path());
    let stores = saves.filter(|path| path.extension().is_some_and(|ext| ext == "git"));
    assert_eq!(stores.count(), 1, "a save got a save of its own");
}

/// VERIFIES automatic-save:run-becomes-git
#[test]
fn automatic_save_run_becomes_git_with_nothing_on_the_path() {
    let host = Host::new();
    let repo = host.scratch.full_repo("home/Projects/foo");
    let nothing = host.root().join("nothing");
    std::fs::create_dir(&nothing).unwrap();
    for args in [&["status"][..], &["reset", "--hard"]] {
        expect(0, host.through(&repo, args).env("PATH", &nothing));
    }
    // An older script that is called names no git, so the usual place counts.
    let old = SCRIPT_4_2_0.replace(
        "@PATH@",
        host.root().join("path/exobrain").to_str().unwrap(),
    );
    write_script(&nothing.join("git"), &old);
    let mut status = host.command(&nothing.join("git"), &repo, &["status"]);
    expect(0, status.env("PATH", &nothing));
}

/// The longest time that a call may take before the test says that it hangs.
const LIMIT: Duration = Duration::from_secs(20);

/// Run a command to its end, as [`expect`] does. At the time limit, it ends
/// the whole process group of the command, which is a new one.
#[track_caller]
fn expect_in_time(code: i32, command: &mut Command) -> Output {
    let (mut out, mut err) = (tempfile::tempfile().unwrap(), tempfile::tempfile().unwrap());
    command
        .process_group(0)
        .stdout(out.try_clone().unwrap())
        .stderr(err.try_clone().unwrap());
    let mut child = command.spawn().unwrap();
    let start = Instant::now();
    let status = loop {
        if let Some(status) = child.try_wait().unwrap() {
            break status;
        }
        if start.elapsed() > LIMIT {
            let group = format!("-{}", child.id());
            let kill = support::which("kill").unwrap();
            let killed = Command::new(kill).args(["-KILL", "--", &group]).status();
            child.wait().unwrap();
            assert!(killed.unwrap().success());
            panic!("{command:?} hangs");
        }
        std::thread::sleep(Duration::from_millis(5));
    };
    let text = |file: &mut std::fs::File| {
        let mut bytes = Vec::new();
        file.seek(SeekFrom::Start(0)).unwrap();
        file.read_to_end(&mut bytes).unwrap();
        bytes
    };
    let output = Output {
        status,
        stdout: text(&mut out),
        stderr: text(&mut err),
    };
    assert_eq!(output.status.code(), Some(code), "{command:?}: {output:?}");
    output
}

/// VERIFIES automatic-save:run-becomes-git
#[test]
fn automatic_save_run_becomes_git_in_another_home() {
    let host = Host::new();
    let repo = host.scratch.full_repo("home/Projects/foo");
    host.configure(&format!("folders = [{:?}]\n", host.projects()));
    let (nothing, other) = (host.root().join("nothing"), host.root().join("other"));
    for folder in [&nothing, &other] {
        std::fs::create_dir(folder).unwrap();
    }
    let call = |args: &[&str]| {
        let mut call = host.through(&repo, args);
        call.env("PATH", &nothing)
            .env("HOME", &other)
            .env("XDG_DATA_HOME", other.join("data"));
        expect_in_time(0, &mut call)
    };
    assert_eq!(own_lines(&call(&["status"])), Vec::<String>::new());
    assert_eq!(own_lines(&call(&["reset", "--hard"])).len(), 1);
    assert_eq!(host.scratch.ids(&repo).len(), 1);
}

/// A wrapper named `git` that logs its start, and then starts the script by
/// its full path.
#[track_caller]
fn wrapper(host: &Host) -> (PathBuf, PathBuf) {
    let log = host.root().join("wrapper.log");
    let (at, script) = (log.display(), host.script());
    let script = script.display();
    let text = format!("#!/bin/sh\necho start >> '{at}'\nexec '{script}' \"$@\"\n");
    let file = host.root().join("wrapper/git");
    write_script(&file, &text);
    (file, log)
}

/// VERIFIES automatic-save:run-becomes-git
#[test]
fn automatic_save_run_becomes_git_with_a_wrapper_in_front() {
    let script = "data/exobrain/git-save/bin";
    for path in [
        &["wrapper"][..],
        &["wrapper", script, "path"],
        &["wrapper", script],
    ] {
        let host = Host::new();
        let repo = host.scratch.full_repo("home/Projects/foo");
        let (wrapper, log) = wrapper(&host);
        let path = host.path(path);
        for args in [&["status"][..], &["reset", "--hard"]] {
            let _ = std::fs::remove_file(&log);
            let mut call = host.command(&wrapper, &repo, args);
            let out = expect_in_time(0, call.env("PATH", &path));
            assert_eq!(read(&log), "start\n", "{path:?}, {args:?}");
            let saves = usize::from(args[0] == "reset");
            assert_eq!(own_lines(&out).len(), saves, "{path:?}: {out:?}");
            assert_eq!(host.scratch.ids(&repo).len(), saves, "{path:?}");
        }
    }
}

/// VERIFIES automatic-save:run-becomes-git
#[test]
fn automatic_save_run_becomes_git_behind_the_script_that_was_called() {
    let host = Host::new();
    let repo = host.scratch.full_repo("home/Projects/foo");
    let small = only_the_script(&host);
    let (_, log) = wrapper(&host);
    // A link to the script stands in front of a wrapper of the script, which
    // stands behind the wrapper or not on the PATH at all.
    for path in [
        &["small", "wrapper", "data/exobrain/git-save/bin", "path"][..],
        &["small", "wrapper", "path"],
    ] {
        let _ = std::fs::remove_file(&log);
        let mut status = host.command(&small.join("git"), &repo, &["status"]);
        expect_in_time(0, status.env("PATH", host.path(path)));
        assert_eq!(read(&log), "start\n", "{path:?}");
    }
}

/// VERIFIES automatic-save:run-becomes-git
#[test]
fn automatic_save_run_becomes_git_of_the_path_first() {
    let host = Host::new();
    // Without a recorded git, this test proves nothing.
    let path = host.root().join("path/git");
    assert!(read(host.script()).contains(path.to_str().unwrap()));
    let repo = host.scratch.full_repo("home/Projects/foo");
    let small = only_the_script(&host);
    let recorded = logging_git(&host, "path");
    let own = logging_git(&host, "own");
    let path = std::env::join_paths([small.clone(), host.root().join("own")]).unwrap();
    for args in [&["status"][..], &["reset", "--hard"]] {
        expect(
            0,
            host.command(&small.join("git"), &repo, args)
                .env("PATH", &path),
        );
    }
    // A direct call with no script on the PATH does the same.
    let own_folder = host.root().join("own");
    expect(0, host.git_save(&repo, &["list"]).env("PATH", own_folder));
    assert!(own.exists() && !recorded.exists());
}

/// VERIFIES automatic-save:run-becomes-git
#[test]
fn automatic_save_run_becomes_git_or_names_each_place() {
    let host = Host::new();
    let repo = host.scratch.full_repo("home/Projects/foo");
    let small = only_the_script(&host);
    let recorded = host.root().join("path/git");
    let fails = || {
        let direct = [&["create"][..], &["list"], &["view", "latest"]];
        let direct = direct.map(|args| host.git_save(&repo, args));
        let through = [&["status"][..], &["reset", "--hard"]];
        let through = through.map(|args| host.through(&repo, args));
        for mut call in direct.into_iter().chain(through) {
            let error = stderr_of(&expect(2, call.env("PATH", &small)));
            assert!(error.contains("no git behind the script"), "{error}");
            for place in [&small, &recorded] {
                assert!(error.contains(place.to_str().unwrap()), "{error}");
            }
        }
    };
    // The recorded git is gone, then a link to the script, and then a copy.
    std::fs::remove_file(&recorded).unwrap();
    fails();
    symlink(host.script(), &recorded).unwrap();
    fails();
    std::fs::remove_file(&recorded).unwrap();
    write_script(&recorded, &read(host.script()));
    fails();
}

/// VERIFIES automatic-save:run-becomes-git
#[test]
fn automatic_save_run_becomes_git_and_never_a_file_of_the_project() {
    let host = Host::new();
    let repo = host.scratch.full_repo("home/Projects/foo");
    let small = only_the_script(&host);
    let started = host.root().join("started");
    let text = format!("#!/bin/sh\necho started > '{}'\n", started.display());
    write_script(&repo.join("git"), &text);
    let nothing = host.root().join("nothing");
    std::fs::create_dir(&nothing).unwrap();
    // An empty entry, or no PATH at all, means the current folder.
    let paths = [
        Some(small.into_os_string()),
        None,
        Some(OsString::new()),
        Some(OsString::from(format!("{}:", nothing.display()))),
        Some(OsString::from(format!(":{}", nothing.display()))),
    ];
    let call = |code: i32| {
        for path in &paths {
            let direct = [&["create"][..], &["list"], &["view", "latest"]];
            let direct = direct.map(|args| host.git_save(&repo, args));
            let through = [&["status"][..], &["reset", "--hard"]];
            let through = through.map(|args| host.through(&repo, args));
            for mut call in direct.into_iter().chain(through) {
                match path {
                    Some(path) => call.env("PATH", path),
                    None => call.env_remove("PATH"),
                };
                let out = call.output().unwrap();
                assert!(
                    !started.exists(),
                    "{path:?}: {call:?} started a file of the project"
                );
                assert_eq!(out.status.code(), Some(code), "{path:?}: {out:?}");
            }
        }
    };
    // With the recorded git, and then with no git at all.
    call(0);
    std::fs::remove_file(host.root().join("path/git")).unwrap();
    call(2);
}

/// VERIFIES automatic-save:one-line-names-the-save
#[test]
fn automatic_save_one_line_names_the_save() {
    let host = Host::new();
    let repo = host.scratch.full_repo("home/Projects/foo");
    let twin = host.scratch.full_repo("twin");
    let direct = host.scratch.git(&twin, &["reset", "--hard"]);
    let out = host.git(0, &repo, &["reset", "--hard"]);
    // The commits differ in their time only.
    let after = |text: &str| text.rsplit_once(' ').unwrap().1.to_owned();
    assert_eq!(after(&stdout_of(&out)), after(&direct));

    let place = host.scratch.parallel(&repo);
    let id = host.scratch.ids(&repo).remove(0);
    let line = |what: &str, command: &str, id: &str, of: &str| {
        format!(
            "exobrain git-save: {what} before git {command}, as {id} in {}. \
                See it: exobrain git-save view {id}{of}\n",
            place.display(),
            id = &id[..12],
        )
    };
    let expected = line("saved 1 changed, 1 new", "reset", &id, "");
    assert_eq!(stderr_of(&out), expected);

    // The reset left the new file, so its save holds one file.
    let out = host.git(0, &repo, &["restore", "README.md"]);
    let id = host.scratch.ids(&repo).remove(0);
    assert_eq!(stderr_of(&out), line("saved 1 new", "restore", &id, ""));
    let out = host.git(0, &repo, &["restore", "README.md"]);
    let expected = line("already saved 1 new", "restore", &id, "");
    assert_eq!(stderr_of(&out), expected);

    std::fs::remove_file(repo.join("new.txt")).unwrap();
    let args = ["-C", repo.to_str().unwrap(), "branch", "-q", "-D", "other"];
    let out = host.git(0, &host.projects(), &args);
    let id = host.scratch.ids(&repo).remove(0);
    let of = format!(" --of {}", repo.display());
    let what = "saved the branches, tags, and stashes";
    assert_eq!(stderr_of(&out), line(what, "branch", &id, &of));

    // The command of the line works in that folder.
    let view = ["view", &id[..12], "--of", repo.to_str().unwrap()];
    let view = stdout_of(&host.exits(0, &host.projects(), &view));
    assert!(view.contains("--branch"), "{view}");
}

/// VERIFIES automatic-save:one-line-names-the-save
#[test]
fn automatic_save_one_line_names_the_save_and_no_argument() {
    let host = Host::new();
    let repo = host.scratch.full_repo("home/Projects/foo");
    let log = host.stub();
    host.configure("folders = [\"~/Projects/\"]\ncommands = [\"fetch\"]\n");
    let url = "https://user:t0ken@host.invalid/x.git";
    let out = host.git(0, &repo, &["fetch", url]);
    assert!(read(&log).contains(url), "the stub did not get the call");
    let lines = own_lines(&out);
    assert_eq!(lines.len(), 1, "{out:?}");
    assert!(lines[0].contains("before git fetch,"), "{lines:?}");
    assert!(!stderr_of(&out).contains("t0ken"), "{out:?}");
}

/// VERIFIES automatic-save:rules-name-the-commands
#[test]
fn automatic_save_rules_name_the_commands() {
    let host = Host::new();
    let repo = host.scratch.repo("home/Projects/foo");
    for command in SAVES {
        assert!(host.saves(&repo, command), "no save before {command}");
    }
    for command in SAVES_NOT {
        assert!(!host.saves(&repo, command), "a save before {command}");
    }
}

/// VERIFIES automatic-save:rules-name-the-commands
#[test]
fn automatic_save_rules_name_the_commands_of_the_user() {
    let host = Host::new();
    let foo = host.scratch.repo("home/Projects/foo");
    let bar = host.scratch.repo("home/Projects/bar");
    host.configure(
        r#"folders = ["~/Projects/"]
commands = [
    "commit --amend",
    "undo",
    "!switch",
    "!clean -n",
    "!branch --delete",
    "bisect reset",
    "!checkout",
    "checkout -f",
]
[projects."~/Projects/foo"]
commands = ["merge", "switch", "!commit"]
"#,
    );
    for (command, in_bar, in_foo) in [
        ("commit -m x", false, false),
        ("commit --amend", true, false),
        ("commit --am", true, false),
        ("undo", true, true),
        ("redo", false, false),
        ("switch main", false, true),
        ("merge main", false, true),
        ("bisect reset", true, true),
        ("bisect start", false, false),
        ("checkout main", false, false),
        ("checkout -qf main", true, true),
        // An exception matches only as it is written.
        ("clean -n", false, false),
        ("clean -fd", true, true),
        ("clean -fd -enode_modules", true, true),
        ("clean -qn", true, true),
        ("branch --delete x", false, false),
        ("branch --del x", true, true),
        ("branch -d x", true, true),
    ] {
        assert_eq!(host.saves(&bar, command), in_bar, "bar: {command}");
        assert_eq!(host.saves(&foo, command), in_foo, "foo: {command}");
    }
}

/// VERIFIES automatic-save:folders-name-the-projects
#[test]
fn automatic_save_folders_name_the_projects() {
    let host = Host::new();
    let at = |path: &str| host.root().join(path);
    for path in [
        "home/Projects/a",
        "home/Projects/deep/er/a",
        "home/Projects/tmp-1",
        "home/Projects/_work/a",
        "home/Projects/_work/mine",
        "home/Projects/_work/mine/sub",
        "home/Projects2",
        "elsewhere/a",
    ] {
        host.scratch.repo(path);
    }
    symlink(at("elsewhere/a"), at("home/Projects/link")).unwrap();
    let mine = at("home/Projects/_work/mine");
    let linked = at("elsewhere/linked");
    let args = [
        "worktree",
        "add",
        "-q",
        "--detach",
        linked.to_str().unwrap(),
    ];
    host.scratch.git(&mine, &args);
    let bare = at("home/Projects/bare.git");
    let args = [
        "clone",
        "-q",
        "--bare",
        mine.to_str().unwrap(),
        bare.to_str().unwrap(),
    ];
    host.scratch.git(&at("home"), &args);

    let on = |folders: &str, path: &str| {
        host.configure(&format!("folders = [{folders}]\n"));
        host.saves(&at(path), "reset")
    };
    let work = r#""~/Projects/", "!~/Projects/_work/", "~/Projects/_work/mine", "!tmp-*""#;
    for (path, expected) in [
        ("home/Projects/a", true),
        ("home/Projects/a/src", true),
        ("home/Projects/deep/er/a", true),
        ("home/Projects/tmp-1", false),
        ("home/Projects/_work/a", false),
        ("home/Projects/_work/mine", true),
        ("home/Projects/_work/mine/sub", true),
        ("home/Projects2", false),
        ("home/Projects/bare.git", true),
        // The real path decides, and a worktree follows its main checkout.
        ("home/Projects/link", false),
        ("elsewhere/a", false),
        ("elsewhere/linked", true),
    ] {
        assert_eq!(on(work, path), expected, "{path}");
    }

    let a = "home/Projects/a";
    assert!(!on("", a));
    assert!(on(r#""!~/Projects/", "~/Projects""#, a));
    assert!(!on(r#""~/Projects", "!~/Projects/""#, a));
    assert!(on(&format!("{:?}", at("home")), a));
    assert!(on(r#""Projects""#, a));
    assert!(on(r#""*""#, "elsewhere/a"));
    std::fs::remove_file(host.file()).unwrap();
    assert!(!host.saves(&at(a), "reset"));
}

/// VERIFIES automatic-save:folders-name-the-projects
#[test]
fn automatic_save_folders_name_the_projects_as_git_reads_a_pattern() {
    let host = Host::new();
    let top = host.root().join("home/top");
    let paths = [
        "a", "ab", "b/a", "b/c/a", "a-1", "x/[a]", "x/{a,b}", "b/c/ab",
    ];
    for path in paths {
        host.scratch.repo(&format!("home/top/{path}"));
    }
    host.scratch.git(&top, &["init", "-q"]);
    for pattern in [
        "/a",
        "/a/",
        "/a*",
        "/?b",
        "/*/a",
        "/**/a",
        "/b/**",
        "/b/**/a",
        "/b/*",
        "/[ab]",
        "/[!a]",
        "/a-[0-9]",
        r"/x/\[a\]",
        "/x/{a,b}",
        "/x/[[]a]",
        "a",
        "a*",
        "[a-b]",
        "{a,b}",
    ] {
        write(&top.join(".gitignore"), &format!("{pattern}\n"));
        let line = if pattern.starts_with('/') {
            format!("~/top{pattern}")
        } else {
            pattern.to_owned()
        };
        let line = toml::Value::String(line);
        host.configure(&format!("folders = [{line}]\n"));
        for path in paths {
            let check = ["check-ignore", "-q", "--no-index", path];
            let ignored = host.scratch.try_git(&top, &check).status.success();
            let on = host.saves(&top.join(path), "reset");
            assert_eq!(on, ignored, "{pattern} and {path}");
        }
    }
}

/// VERIFIES automatic-save:one-user-file-holds-the-configuration
#[test]
fn automatic_save_one_user_file_holds_the_configuration() {
    let host = Host::new();
    let repo = host.scratch.full_repo("home/Projects/foo");
    for (line, text, word) in [
        (1, "folder = [\"~/\"]\n", "folder"),
        (2, "folders = []\ncommands = \"reset\"\n", "commands"),
        (2, "folders = [\n  \"some/where\",\n]\n", "some/where"),
        (1, "folders = [\"~user/x\"]\n", "~user/x"),
        (1, "folders = [\"\"]\n", "folders"),
        (2, "commands = [\"undo\",\n \"!\"]\n", "commands"),
        (1, "[projects.\"x*\"]\ncommands = []\n", "x*"),
        (2, "[projects.\"~/x\"]\nfolders = []\n", "folders"),
        (2, "folders = []\nfolders\n", ""),
    ] {
        host.configure(text);
        let place = format!("{}:{line}", host.file().display());
        for args in [&["reset", "--hard"][..], &["merge", "--abort"]] {
            let error = stderr_of(&host.git(2, &repo, args));
            assert!(error.contains("did not run"), "{text}: {error}");
            assert!(error.contains(&place), "{place}: {text}: {error}");
            assert!(error.contains(word), "{text}: {error}");
        }
        host.git(0, &repo, &["status"]);
        let out = host.exits(2, &repo, &["config", "--json"]);
        let object: Value = serde_json::from_slice(&out.stderr).unwrap();
        assert_eq!(object["kind"], "ConfigInvalid", "{object}");
        assert_eq!(object["where"], place, "{object}");
    }
    assert_eq!(read(repo.join("README.md")), "changed\n");

    let example = Path::new(env!("CARGO_MANIFEST_DIR")).join("git-save.example.toml");
    host.configure(&std::fs::read_to_string(example).unwrap());
    host.exits(0, &repo, &["config"]);
}

/// VERIFIES automatic-save:one-user-file-holds-the-configuration
#[test]
fn automatic_save_one_user_file_holds_the_configuration_and_no_repository_does() {
    let host = Host::new();
    let repo = host.scratch.full_repo("home/Projects/foo");
    let off = "folders = []\ncommands = [\"!reset\"]\n";
    for path in [
        "git-save.toml",
        ".exobrain/git-save.toml",
        ".config/exobrain/git-save.toml",
    ] {
        write(&repo.join(path), off);
    }
    for key in ["exobrain.auto", "git-save.folders"] {
        host.scratch.git(&repo, &["config", key, "false"]);
    }
    assert!(host.saves(&repo, "reset"));

    // Without the variable, the file is in ~/.config.
    let config = ["run", "--dry-run", "--json", "--", "reset"];
    let mut run = host.git_save(&repo, &config);
    let out = expect(0, run.env_remove("XDG_CONFIG_HOME"));
    assert!(stdout_of(&out).contains("\"saves\": false"), "{out:?}");
    let home = host.root().join("home/.config/exobrain/git-save.toml");
    write(&home, &read(host.file()));
    let mut run = host.git_save(&repo, &config);
    let out = expect(0, run.env_remove("XDG_CONFIG_HOME"));
    assert!(stdout_of(&out).contains("\"saves\": true"), "{out:?}");
}

/// VERIFIES automatic-save:config-shows-what-is-in-use
#[test]
fn automatic_save_config_shows_what_is_in_use() {
    let host = Host::new();
    let foo = host.scratch.repo("home/Projects/foo");
    let bar = host.scratch.repo("bar");
    host.configure(
        r#"folders = [
    "~/Projects/",
    "!tmp-*",
]
commands = ["!switch"]
[projects."~/Projects/foo"]
commands = ["merge"]
"#,
    );
    let file = host.file().display().to_string();
    let script = host.script().display().to_string();
    let text = stdout_of(&host.exits(0, &foo, &["config"]));
    let lines: Vec<&str> = text.lines().collect();
    assert!(lines.contains(&"default\t-\tcommands=\"reset\""), "{text}");
    let written: Vec<&str> = lines
        .iter()
        .copied()
        .filter(|line| !line.starts_with("default\t"))
        .collect();
    let expected = [
        format!("user\t{file}:2\tfolders=\"~/Projects/\""),
        format!("user\t{file}:3\tfolders=\"!tmp-*\""),
        format!("user\t{file}:5\tcommands=\"!switch\""),
        format!("project\t{file}:7\tcommands=\"merge\""),
        format!("automatic-save\ton\t{file}:2"),
        format!("git\tscript\t{script}"),
    ];
    assert_eq!(written, expected);

    let out = host.exits(0, &foo, &["config", "--json"]);
    let object: Value = serde_json::from_slice(&out.stdout).unwrap();
    let documented = [
        "schema_version",
        "context",
        "settings",
        "automatic_save",
        "git",
    ];
    assert_eq!(keys(&object), documented.into());
    assert_eq!(object["context"]["project"], foo.to_str().unwrap());
    let settings = items(&object["settings"]);
    assert_eq!(settings.len(), lines.len() - 2);
    for setting in settings {
        let documented = ["key", "value", "secret", "level", "origin", "line"];
        assert_eq!(keys(setting), documented.into());
        assert_eq!(setting["secret"], false);
        assert_eq!(setting["origin"].is_null(), setting["level"] == "default");
    }
    assert_eq!(settings.last().unwrap()["line"], 7);
    assert_eq!(object["automatic_save"]["on"], true);
    assert_eq!(object["automatic_save"]["value"], "~/Projects/");
    assert_eq!(object["git"]["script"], true);

    // The save is off in another project, and its own rules stay there.
    let text = stdout_of(&host.exits(0, &bar, &["config"]));
    assert!(text.contains("\nautomatic-save\toff\t-\n"), "{text}");
    assert!(!text.contains("project\t"), "{text}");

    let mut config = host.git_save(&foo, &["config"]);
    let path = host.path(&["path", "data/exobrain/git-save/bin"]);
    let text = stdout_of(&expect(0, config.env("PATH", path)));
    let direct = format!(
        "\ngit\tdirect\t{}\n",
        host.root().join("path/git").display()
    );
    assert!(text.contains(&direct), "{text}");

    let outside = host.root();
    let out = host.exits(0, &outside, &["config", "--json"]);
    let object: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert!(object["context"]["project"].is_null(), "{object}");
    std::fs::remove_file(host.file()).unwrap();
    let text = stdout_of(&host.exits(0, &foo, &["config"]));
    assert!(text.starts_with("default\t-\tfolders=<unset>\n"), "{text}");
}

/// VERIFIES automatic-save:setup-switches-it-on
#[test]
fn automatic_save_setup_switches_it_on() {
    let host = Host::bare();
    let repo = host.scratch.full_repo("home/Projects/foo");
    let projects = host.projects();
    let folder = projects.to_str().unwrap();
    let before = host.files();
    for (args, option) in [
        (&["--yes"][..], "--folder"),
        (&["--folder", folder], "--yes"),
    ] {
        let error = stderr_of(&host.setup(2, args));
        assert!(error.contains(option), "{args:?}: {error}");
    }
    let absent = format!("{folder}/absent");
    host.setup(2, &["--folder", &absent, "--yes"]);
    let shown = stdout_of(&host.setup(0, &["--folder", folder, "--dry-run"]));
    assert_eq!(host.files(), before);

    let out = stdout_of(&host.setup(0, &["--folder", folder, "--yes"]));
    for path in [host.script(), host.file()] {
        let path = path.to_str().unwrap();
        assert!(shown.contains(path) && out.contains(path), "{shown}{out}");
    }
    let script = host.script();
    let line = format!(
        "export PATH=\"{}:$PATH\"",
        script.parent().unwrap().display()
    );
    assert!(out.contains(&line), "{line}: {out}");
    let exobrain = host.root().join("path/exobrain");
    assert!(read(&script).contains(exobrain.to_str().unwrap()));

    let done = host.files();
    host.setup(0, &["--folder", folder, "--yes"]);
    assert_eq!(host.files(), done);
    host.git(0, &repo, &["reset", "--hard"]);
    assert_eq!(host.scratch.ids(&repo).len(), 1);
    let elsewhere = host.scratch.full_repo("elsewhere");
    host.git(0, &elsewhere, &["reset", "--hard"]);
    assert_eq!(host.scratch.ids(&elsewhere), Vec::<String>::new());
}

/// VERIFIES automatic-save:setup-switches-it-on
#[test]
fn automatic_save_setup_switches_it_on_in_one_project() {
    let host = Host::bare();
    let foo = host.scratch.repo("home/Projects/f[o]o");
    let bar = host.scratch.repo("home/Projects/bar");
    let linked = host.root().join("linked");
    let args = [
        "worktree",
        "add",
        "-q",
        "--detach",
        linked.to_str().unwrap(),
    ];
    host.scratch.git(&foo, &args);
    host.exits(0, &linked, &["setup", "--local", "--yes"]);
    assert!(host.saves(&foo, "reset"));
    assert!(host.saves(&linked, "reset"));
    assert!(!host.saves(&bar, "reset"));
    let outside = host.root();
    host.exits(2, &outside, &["setup", "--local", "--yes"]);
}

/// VERIFIES automatic-save:setup-switches-it-on
#[test]
fn automatic_save_setup_switches_it_on_beside_a_user_file() {
    for (content, code) in [
        ("folders = [\"~/Projects/\"]\n", 0),
        ("folders = [\"~/\"]\n", 0),
        ("commands = [\"merge\"]\n", 1),
        ("folders = [\"~/Projects/\", \"!~/Projects/\"]\n", 1),
    ] {
        let host = Host::bare();
        let owned = host.root().join("owned.toml");
        write(&owned, content);
        std::fs::set_permissions(&owned, Permissions::from_mode(0o444)).unwrap();
        std::fs::create_dir(host.root().join("config/exobrain")).unwrap();
        symlink(&owned, host.file()).unwrap();
        let folder = host.projects();
        let args = ["--folder", folder.to_str().unwrap(), "--yes", "--json"];
        let out = host.setup(code, &args);
        assert_eq!(read(&owned), content);
        assert!(host.file().is_symlink());
        assert!(host.script().is_file(), "{content}");
        let object: Value = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(keys(&object), SETUP_KEYS.into());
        assert_eq!(items(&object["kept"]).len(), 0, "{object}");
        assert_eq!(object["on"], code == 0, "{object}");
        let changed = items(&object["changed"]);
        let script = host.script();
        let [tool, list] = host.of_the_uninstall();
        let written = [script, tool, list]
            .map(|path| serde_json::json!({"path": path.to_str().unwrap(), "action": "write"}));
        assert_eq!(changed, written, "{object}");
        let lines = items(&object["lines"]);
        assert_eq!(lines.is_empty(), code == 0, "{object}");
        if code == 1 {
            let named = lines.iter().any(|line| text(line).contains("~/Projects/"));
            assert!(named, "{object}");
        }
    }
}

/// VERIFIES automatic-save:an-edited-script-moves
#[test]
fn automatic_save_an_edited_script_moves_with_no_gap() {
    let host = Host::new();
    let edited = read(host.script()) + "# mine\n";
    write_script(&host.script(), &edited);
    let folder = host.projects();
    let on = ["--folder", folder.to_str().unwrap(), "--yes"];
    let bin = host.script().parent().unwrap().to_path_buf();
    let mode = |mode| std::fs::set_permissions(&bin, Permissions::from_mode(mode)).unwrap();
    // The copy works, and the write fails.
    for _ in 0..2 {
        mode(0o555);
        host.setup(2, &on);
        mode(0o755);
        assert_eq!(read(host.script()), edited);
    }
    host.setup(0, &on);
    assert_ne!(read(host.script()), edited);
    let expected = BTreeMap::from([("edited-git".to_owned(), edited)]);
    assert_eq!(host.moved(), expected);
}

/// The keys of the object that `setup --json` prints.
const SETUP_KEYS: [&str; 6] = [
    "schema_version",
    "dry_run",
    "on",
    "changed",
    "lines",
    "kept",
];

/// VERIFIES automatic-save:setup-switches-it-on
#[test]
fn automatic_save_setup_switches_it_on_and_names_what_it_kept() {
    let host = Host::new();
    let folder = host.projects();
    let on = ["--folder", folder.to_str().unwrap(), "--yes"];
    let [script, _] = host.of_the_uninstall();
    write(&script, "mine\n");
    let broken = "folder = []\n";
    for (code, args, path, reason) in [
        (1, &on[..], script, "edited"),
        (0, &["--remove", "--yes"], host.file(), "git-save.toml:1"),
    ] {
        if code == 0 {
            host.configure(broken);
        }
        // The text names the file on stderr, and the object holds it alone.
        let error = stderr_of(&host.setup(code, args));
        assert!(error.contains(path.to_str().unwrap()), "{error}");
        assert!(error.contains(reason), "{error}");
        let out = host.setup(code, &[args, &["--json"]].concat());
        assert_eq!(stderr_of(&out), "");
        let object: Value = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(keys(&object), SETUP_KEYS.into());
        let [kept] = items(&object["kept"]) else {
            panic!("{object}");
        };
        assert_eq!(kept["path"], path.to_str().unwrap());
        assert!(text(&kept["reason"]).contains(reason), "{object}");
    }
}

/// VERIFIES automatic-save:setup-switches-it-on
#[test]
fn automatic_save_setup_switches_it_on_after_a_failure() {
    for (locked, variable) in [
        ("config/exobrain", "XDG_CONFIG_HOME"),
        ("data/exobrain", "XDG_DATA_HOME"),
    ] {
        let host = Host::bare();
        let folder = host.projects();
        let args = ["--folder", folder.to_str().unwrap(), "--yes"];
        let locked = host.root().join(locked);
        std::fs::create_dir(&locked).unwrap();
        let mode = |mode| std::fs::set_permissions(&locked, Permissions::from_mode(mode)).unwrap();
        mode(0o555);
        let error = stderr_of(&host.setup(2, &args));
        mode(0o755);
        assert!(error.contains(locked.to_str().unwrap()), "{error}");
        assert!(!error.contains("XDG_STATE_HOME"), "{variable}: {error}");
        host.setup(0, &args);
        assert!(host.script().is_file() && host.file().is_file());
    }
    let host = Host::bare();
    let help = stdout_of(&host.setup(0, &["--help"]));
    assert!(!help.contains("nothing changed"), "{help}");
    assert!(help.contains("second run"), "{help}");
}

/// VERIFIES automatic-save:setup-switches-it-on
#[test]
fn automatic_save_setup_switches_it_on_behind_a_link() {
    let host = Host::bare();
    let repo = host.scratch.repo("elsewhere/foo");
    let real = host.root().join("elsewhere");
    let through = host.root().join("home/work");
    symlink(&real, &through).unwrap();
    let args = ["--folder", through.to_str().unwrap(), "--yes"];
    let line = format!("\"{}/\"", real.display());

    host.setup(0, &args);
    assert!(read(host.file()).contains(&line), "{line}");
    assert!(host.saves(&repo, "reset"));
    assert!(host.saves(&through.join("foo"), "reset"));

    // A line with the link looks right, and it saves nothing.
    host.configure("folders = [\"~/work/\"]\n");
    assert!(!host.saves(&through.join("foo"), "reset"));
    let out = stdout_of(&host.setup(1, &args));
    assert!(out.contains(&line), "{line}: {out}");
}

/// VERIFIES automatic-save:setup-switches-it-on
#[test]
fn automatic_save_setup_switches_it_on_with_the_exobrain_of_the_setup() {
    let host = Host::new();
    let repo = host.scratch.full_repo("home/Projects/foo");
    // An older one, which knows no `run`, stands in front.
    write_script(&host.root().join("older/exobrain"), "#!/bin/sh\nexit 64\n");
    let path = host.path(&["older", "data/exobrain/git-save/bin", "path"]);
    let mut reset = host.through(&repo, &["reset", "--hard"]);
    expect(0, reset.env("PATH", path));
    assert_eq!(host.scratch.ids(&repo).len(), 1);

    std::fs::remove_file(host.root().join("path/exobrain")).unwrap();
    let error = stderr_of(&host.git(127, &repo, &["status"]));
    assert!(error.contains(host.script().to_str().unwrap()), "{error}");
}

/// VERIFIES automatic-save:setup-switches-it-on
#[test]
fn automatic_save_setup_switches_it_on_with_no_path_of_the_nix_store() {
    let host = Host::bare();
    let bin = host.root().join("store/0-exobrain/bin");
    std::fs::create_dir_all(&bin).unwrap();
    let program = assert_cmd::cargo::cargo_bin!("exobrain");
    symlink(program, bin.join("exobrain")).unwrap();
    let folder = host.projects();
    let args = ["setup", "--folder", folder.to_str().unwrap(), "--yes"];
    let before = host.files();
    let setup = |path: &[&str]| {
        let mut setup = host.git_save(&host.root(), &args);
        setup
            .env("EXOBRAIN_STORE_DIR", host.root().join("store"))
            .env("PATH", host.path(path));
        setup
    };
    let out = expect(2, &mut setup(&["store/0-exobrain/bin", "path"]));
    assert!(stderr_of(&out).contains(bin.to_str().unwrap()), "{out:?}");
    assert_eq!(host.files(), before);

    // A link of a profile into the store stays as it is.
    let profile = host.root().join("profile");
    std::fs::create_dir(&profile).unwrap();
    symlink(bin.join("exobrain"), profile.join("exobrain")).unwrap();
    expect(0, &mut setup(&["profile", "path"]));
    let script = read(host.script());
    let link = profile.join("exobrain");
    assert!(script.contains(link.to_str().unwrap()), "{script}");
}

/// VERIFIES automatic-save:setup-switches-it-on
#[test]
fn automatic_save_setup_switches_it_on_with_no_git_of_the_nix_store() {
    let host = Host::bare();
    let store = host.root().join("store/0-git/bin");
    std::fs::create_dir_all(&store).unwrap();
    symlink(support::which("git").unwrap(), store.join("git")).unwrap();
    let only = host.root().join("only");
    std::fs::create_dir(&only).unwrap();
    symlink(host.root().join("path/exobrain"), only.join("exobrain")).unwrap();
    let folder = host.projects();
    let setup = |path: &[&str]| {
        let args = ["setup", "--folder", folder.to_str().unwrap(), "--yes"];
        let mut setup = host.git_save(&host.root(), &args);
        setup
            .env("EXOBRAIN_STORE_DIR", host.root().join("store"))
            .env("PATH", host.path(path));
        let out = expect(0, &mut setup);
        let script = read(host.script());
        assert!(!script.contains(store.to_str().unwrap()), "{script}");
        (own_lines(&out), script)
    };
    let (said, script) = setup(&["store/0-git/bin", "path"]);
    let git = host.root().join("path/git");
    assert!(script.contains(git.to_str().unwrap()), "{script}");
    assert_eq!(said, Vec::<String>::new());

    // A later `setup` that finds no git keeps the one that it knows.
    let (said, again) = setup(&["store/0-git/bin", "only"]);
    assert!(again.contains(git.to_str().unwrap()), "{again}");
    assert_eq!(said, Vec::<String>::new());

    std::fs::remove_file(host.script()).unwrap();
    let (said, script) = setup(&["store/0-git/bin", "only"]);
    assert!(!script.contains(git.to_str().unwrap()), "{script}");
    assert_eq!(said.len(), 1, "{said:?}");
    // A git behind the script still works.
    let repo = host.scratch.full_repo("home/Projects/foo");
    host.git(0, &repo, &["status"]);
}

/// VERIFIES automatic-save:setup-switches-it-on
#[test]
fn automatic_save_setup_switches_it_on_and_records_no_wrapper() {
    let host = Host::new();
    let first = read(host.script());
    let git = host.root().join("path/git");
    assert!(first.contains(git.to_str().unwrap()), "{first}");
    wrapper(&host);
    // The PATH of `setup` still needs the same exobrain.
    let exobrain = host.root().join("only/exobrain");
    std::fs::create_dir(exobrain.parent().unwrap()).unwrap();
    symlink(host.root().join("path/exobrain"), &exobrain).unwrap();
    let script = "data/exobrain/git-save/bin";
    let folder = host.projects();
    let args = ["setup", "--folder", folder.to_str().unwrap(), "--yes"];
    for path in [
        &["wrapper", script, "path"][..],
        &["wrapper", script, "only"],
        &["wrapper", "path"],
    ] {
        let mut setup = host.git_save(&host.root(), &args);
        expect_in_time(0, setup.env("PATH", host.path(path)));
        let now = read(host.script());
        assert!(
            now.contains(&format!("\ngit='{}'\n", git.display())),
            "{path:?}: {now}"
        );
    }
}

/// VERIFIES automatic-save:remove-takes-back-only-its-own
#[test]
fn automatic_save_remove_takes_back_only_its_own() {
    let host = Host::bare();
    let repo = host.scratch.full_repo("home/Projects/foo");
    let folder = host.projects();
    let on = ["--folder", folder.to_str().unwrap(), "--yes"];
    let before = host.files();
    host.setup(0, &on);
    let saved = host.scratch.create(&repo);
    host.setup(0, &["--remove", "--dry-run"]);
    assert!(host.script().is_file());
    host.setup(2, &["--remove"]);
    assert!(host.script().is_file());
    host.setup(0, &["--remove", "--yes"]);
    assert_eq!(host.own_files(), before);
    assert_eq!(host.scratch.ids(&repo), [saved]);
    host.setup(0, &["--remove", "--yes"]);

    host.setup(0, &on);
    let edited = read(host.file()) + "# mine\n";
    write(&host.file(), &edited);
    let out = stdout_of(&host.setup(0, &["--remove", "--yes"]));
    assert!(!host.script().exists());
    assert_eq!(read(host.file()), edited);
    assert!(out.contains("~/Projects/"), "{out}");
    assert!(out.contains("line for the PATH"), "{out}");

    assert_eq!(host.moved(), BTreeMap::new());

    // A file with an error keeps no script in its place, and stays.
    host.setup(0, &on);
    host.configure("folder = []\n");
    let error = stderr_of(&host.setup(0, &["--remove", "--yes"]));
    assert!(!host.script().exists());
    assert_eq!(read(host.file()), "folder = []\n");
    assert!(error.contains("git-save.toml:1"), "{error}");

    // Another program that has the name of the script stays.
    host.configure("");
    write_script(&host.script(), "#!/bin/sh\n");
    let error = stderr_of(&host.setup(0, &["--remove", "--yes"]));
    assert!(error.contains(host.script().to_str().unwrap()), "{error}");
    let out = host.setup(0, &["--remove", "--yes", "--json"]);
    let object: Value = serde_json::from_slice(&out.stdout).unwrap();
    let [kept] = items(&object["kept"]) else {
        panic!("{object}");
    };
    assert_eq!(kept["path"], host.script().to_str().unwrap());
    assert_eq!(read(host.script()), "#!/bin/sh\n");
}

/// The script, for the paths `@PATH@` and `@GIT@` in the form of a shell. If a
/// change of the text breaks a test, put the old text into `TEXTS` of
/// `setup.rs`, and give this constant a copy with the name of the release.
const SCRIPT: &str = r#"#!/bin/sh
# exobrain git-save setup wrote this script.
# It makes a save before a git command that can lose work.
exobrain='@PATH@'
# exobrain reads this path where the PATH holds no other git.
git='@GIT@'
if [ -x "$exobrain" ]; then
    export EXOBRAIN_GIT_SAVE_SCRIPT="$0"
    exec "$exobrain" git-save run -- "$@"
fi
{
    echo "exobrain git-save: $exobrain is gone, so git did not run"
    echo "  where: $0"
    echo "  hint:  install exobrain again, or delete the file above"
} >&2
exit 127
"#;

/// The script of release 4.2.0, for the path `@PATH@` in the form of a shell.
const SCRIPT_4_2_0: &str = r#"#!/bin/sh
# exobrain git-save setup wrote this script.
# It makes a save before a git command that can lose work.
exobrain='@PATH@'
if [ -x "$exobrain" ]; then
    exec "$exobrain" git-save run -- "$@"
fi
{
    echo "exobrain git-save: $exobrain is gone, so git did not run"
    echo "  where: $0"
    echo "  hint:  install exobrain again, or delete the file above"
} >&2
exit 127
"#;

/// VERIFIES automatic-save:an-edited-script-moves
#[test]
fn automatic_save_an_edited_script_moves_and_an_old_one_does_not() {
    let host = Host::bare();
    let folder = host.projects();
    let on = ["--folder", folder.to_str().unwrap(), "--yes"];
    let own = host.root().join("path/exobrain");
    let git = host.root().join("path/git");
    let (own, git) = (own.to_str().unwrap(), git.to_str().unwrap());
    let text =
        |text: &str, path: &str, git: &str| text.replace("@PATH@", path).replace("@GIT@", git);
    let current = text(SCRIPT, own, git);
    let quoted = r"/it'\''s a home/bin";
    for old in [
        text(SCRIPT_4_2_0, "/old/exobrain", ""),
        text(SCRIPT_4_2_0, quoted, ""),
        text(SCRIPT, "/old/exobrain", git),
        text(SCRIPT, own, "/old/git"),
        text(SCRIPT, own, ""),
        text(SCRIPT, quoted, quoted),
    ] {
        write_script(&host.script(), &old);
        host.setup(0, &on);
        assert_eq!(read(host.script()), current);
        write_script(&host.script(), &old);
        host.setup(0, &["--remove", "--yes"]);
        assert!(!host.script().exists());
        assert_eq!(host.moved(), BTreeMap::new(), "{old}");
    }
}

/// VERIFIES automatic-save:an-edited-script-moves
#[test]
fn automatic_save_an_edited_script_moves() {
    let host = Host::new();
    let folder = host.projects();
    let on = ["--folder", folder.to_str().unwrap()];
    let current = read(host.script());
    let edited = |word: &str| format!("{current}# {word}\n");
    let to = |name: &str| host.scratch.state().join("exobrain").join(name);

    // `setup` keeps the edit before it writes its own text.
    write_script(&host.script(), &edited("first"));
    let shown = stdout_of(&host.setup(0, &[&on[..], &["--dry-run"]].concat()));
    assert_eq!(read(host.script()), edited("first"));
    assert_eq!(host.moved(), BTreeMap::new());
    let out = stdout_of(&host.setup(0, &[&on[..], &["--yes"]].concat()));
    for text in [shown, out] {
        assert!(text.contains(to("edited-git").to_str().unwrap()), "{text}");
    }
    assert_eq!(read(host.script()), current);

    // `--remove` does the same, and replaces no file.
    write_script(&host.script(), &edited("second"));
    let out = host.setup(0, &["--remove", "--yes", "--json"]);
    let object: Value = serde_json::from_slice(&out.stdout).unwrap();
    let moved = serde_json::json!({
        "path": host.script().to_str().unwrap(),
        "action": "move",
        "to": to("edited-git-2").to_str().unwrap(),
    });
    assert!(items(&object["changed"]).contains(&moved), "{object}");
    assert!(!host.script().exists());
    let expected = [("edited-git", "first"), ("edited-git-2", "second")];
    let expected = expected.map(|(name, word)| (name.to_owned(), edited(word)));
    assert_eq!(host.moved(), BTreeMap::from(expected));
    let mode = std::fs::metadata(to("edited-git-2")).unwrap().permissions();
    assert_eq!(mode.mode() & 0o777, 0o600);
}

/// VERIFIES automatic-save:an-edited-script-moves
#[test]
fn automatic_save_an_edited_script_moves_or_stays() {
    let host = Host::new();
    let edited = read(host.script()) + "# mine\n";
    write_script(&host.script(), &edited);
    let before = host.files();
    let state = host.scratch.state().join("exobrain");
    let mode = |mode| std::fs::set_permissions(&state, Permissions::from_mode(mode)).unwrap();
    let folder = host.projects();
    for args in [&["--remove"][..], &["--folder", folder.to_str().unwrap()]] {
        mode(0o555);
        let error = stderr_of(&host.setup(2, &[args, &["--yes"]].concat()));
        mode(0o755);
        assert!(error.contains("edited-git"), "{error}");
        assert!(error.contains("Permission denied"), "{error}");
        assert_eq!(host.files(), before);
        assert_eq!(host.moved(), BTreeMap::new());
    }
}

/// VERIFIES automatic-save:remove-takes-back-only-its-own
#[test]
fn automatic_save_remove_takes_back_only_its_own_project() {
    let host = Host::bare();
    let foo = host.scratch.repo("home/Projects/foo");
    let before = host.files();
    host.exits(0, &foo, &["setup", "--local", "--yes"]);
    host.exits(0, &foo, &["setup", "--local", "--remove", "--yes"]);
    assert_eq!(host.own_files(), before);

    let both = "folders = [\"~/Projects/foo/\", \"~/Projects/bar/\"]\n";
    host.configure(both);
    host.exits(0, &foo, &["setup", "--local", "--yes"]);
    let args = ["setup", "--local", "--remove", "--yes"];
    let out = stdout_of(&host.exits(0, &foo, &args));
    assert!(host.script().is_file());
    assert_eq!(read(host.file()), both);
    assert!(out.contains("~/Projects/foo/"), "{out}");
    assert!(!out.contains("~/Projects/bar/"), "{out}");
    assert!(!out.contains("line for the PATH"), "{out}");

    // `on` says whether the user file still switches the save on here.
    let own = "\"~/Projects/foo/\"";
    for (folders, expected, lines) in [
        ("", false, vec![]),
        (own, true, vec![own]),
        ("\"~/Projects/bar/\"", false, vec![]),
        ("\"~/Projects/\"", true, vec!["\"!~/Projects/foo/\","]),
        (
            "\"~/Projects/\", \"~/Projects/foo/\"",
            true,
            vec!["\"!~/Projects/foo/\","],
        ),
        ("\"~/Projects/\", \"!~/Projects/foo/\"", false, vec![]),
    ] {
        host.configure(&format!("folders = [{folders}]\n"));
        let out = host.exits(0, &foo, &[&args[..], &["--json"]].concat());
        let object: Value = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(object["on"], expected, "{folders}: {object}");
        assert_eq!(object["lines"], serde_json::json!(lines), "{folders}");
    }
}

/// VERIFIES automatic-save:remove-takes-back-only-its-own
#[test]
fn automatic_save_remove_takes_back_only_its_own_and_names_a_line_above() {
    let host = Host::new();
    let foo = host.scratch.repo("home/Projects/f[o]o");
    let args = ["setup", "--local", "--remove", "--yes"];
    let out = stdout_of(&host.exits(0, &foo, &args));
    assert!(host.script().is_file());
    assert!(host.saves(&foo, "reset"));
    let place = format!("{}:1", host.file().display());
    for part in ["stays on", "\"~/Projects/\"", &place] {
        assert!(out.contains(part), "{part}: {out}");
    }
    assert!(!out.contains("nothing to change"), "{out}");
    let line = out.lines().find(|line| line.starts_with("\"!")).unwrap();
    host.configure(&format!("folders = [\"~/Projects/\", {line}]\n"));
    assert!(!host.saves(&foo, "reset"));
    let out = stdout_of(&host.exits(0, &foo, &args));
    assert!(!out.contains("stays on"), "{out}");
}

/// VERIFIES automatic-save:help-states-the-limits
#[test]
fn automatic_save_help_states_the_limits() {
    let host = Host::bare();
    let dir = host.root();
    for page in ["run", "config", "setup"] {
        let help = stdout_of(&host.exits(0, &dir, &[page, "--help"]));
        for part in ["Example:", "Exit codes:", "Limits:", "exobrain git-save"] {
            assert!(help.contains(part), "{page}: {part}: {help}");
        }
    }
    let help = stdout_of(&host.exits(0, &dir, &["run", "--help"]));
    for word in [
        "library",
        "full path",
        "git itself starts",
        "PATH",
        "alias",
        "`commands`",
        "while that file",
        "another wrapper",
        "real path",
        "rm -rf",
    ] {
        assert!(help.contains(word), "{word}: {help}");
    }
}
