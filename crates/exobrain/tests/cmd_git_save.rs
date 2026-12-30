//! `exobrain git-save` in a scratch home, a scratch state folder, and
//! scratch git repositories. The test names carry the requirement of
//! `_docs/specs/SPEC-git-save.md` they verify, so each `Verify:` filter
//! selects its test. No repository here has a hook or a setting that starts
//! a command.

#![allow(clippy::unwrap_used, reason = "a test aborts on a broken fixture")]

mod support;

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::os::unix::fs::{MetadataExt as _, PermissionsExt as _, symlink};
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use serde_json::Value;
use sha2::{Digest as _, Sha256};

/// A home, a state root, and a `PATH` for `exobrain` that holds only `git`,
/// all below one scratch folder.
struct Scratch {
    dir: tempfile::TempDir,
}

impl Scratch {
    fn new() -> Self {
        let scratch = Self {
            dir: tempfile::tempdir().unwrap(),
        };
        for folder in ["home", "path"] {
            std::fs::create_dir(scratch.root().join(folder)).unwrap();
        }
        let git = support::which("git").unwrap();
        symlink(git, scratch.root().join("path/git")).unwrap();
        scratch
    }

    fn root(&self) -> PathBuf {
        std::fs::canonicalize(self.dir.path()).unwrap()
    }

    fn state(&self) -> PathBuf {
        self.root().join("state")
    }

    /// `program` in `dir`, with the environment of this scratch folder and
    /// the git identity in it.
    fn command(&self, program: &Path, dir: &Path) -> Command {
        let mut command = Command::new(program);
        for (name, _) in std::env::vars_os() {
            if name.to_string_lossy().starts_with("GIT_") {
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
            .current_dir(dir);
        command
    }

    /// Run `git` in `dir`, with success or without it. It has the `PATH` of
    /// the test run, because a git command can be a shell script that calls
    /// other tools.
    fn try_git(&self, dir: &Path, args: &[&str]) -> Output {
        let git = self.root().join("path/git");
        let mut command = self.command(&git, dir);
        command.env("PATH", std::env::var_os("PATH").unwrap());
        command.args(args).output().unwrap()
    }

    /// Run `git` in `dir`, require success, and return its stdout.
    #[track_caller]
    fn git(&self, dir: &Path, args: &[&str]) -> String {
        let out = self.try_git(dir, args);
        assert!(out.status.success(), "git {args:?}: {}", stderr_of(&out));
        stdout_of(&out)
    }

    /// A git repository whose first commit holds `README.md` and `src/a.rs`.
    fn repo(&self, path: &str) -> PathBuf {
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
    fn full_repo(&self, path: &str) -> PathBuf {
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
    fn git_save(&self, dir: &Path, args: &[&str]) -> Command {
        let mut command = self.command(assert_cmd::cargo::cargo_bin!("exobrain"), dir);
        command.arg("git-save").args(args);
        command
    }

    /// Run `exobrain git-save`, require the exit code, and return the output.
    #[track_caller]
    fn exits(&self, code: i32, dir: &Path, args: &[&str]) -> Output {
        let out = self.git_save(dir, args).output().unwrap();
        assert_eq!(out.status.code(), Some(code), "{args:?}: {out:?}");
        out
    }

    /// The object that a successful call prints with `--json`.
    #[track_caller]
    fn json(&self, dir: &Path, args: &[&str]) -> Value {
        let out = self.exits(0, dir, &[args, &["--json"]].concat());
        serde_json::from_slice(&out.stdout).unwrap()
    }

    /// Make a save and return its id.
    #[track_caller]
    fn create(&self, dir: &Path) -> String {
        text(&self.json(dir, &["create"])["id"])
    }

    /// The id of each save, in the order of `list`.
    #[track_caller]
    fn ids(&self, dir: &Path) -> Vec<String> {
        let list = self.json(dir, &["list"]);
        items(&list["saves"])
            .iter()
            .map(|s| text(&s["id"]))
            .collect()
    }

    /// The parallel repository of the project in `dir`.
    #[track_caller]
    fn parallel(&self, dir: &Path) -> PathBuf {
        PathBuf::from(text(&self.json(dir, &["path"])["path"]))
    }

    /// The content of `file` in the save `id`, for the worktree at `dir`.
    #[track_caller]
    fn saved_file(&self, dir: &Path, id: &str, file: &str) -> String {
        let view = self.json(dir, &["view", id]);
        let commit = text(&worktree(&view, dir)["commit"]);
        let object = format!("{commit}:{file}");
        self.git(&self.parallel(dir), &["cat-file", "blob", &object])
    }

    /// What git reports about the project in `dir`, its saves left out.
    fn project_state(&self, dir: &Path) -> [String; 4] {
        [
            &["status", "--porcelain"][..],
            &["diff", "--cached"],
            &["for-each-ref"],
            &["stash", "list", "--format=%H %gs"],
        ]
        .map(|args| self.git(dir, args))
    }
}

fn stdout_of(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn stderr_of(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

fn write(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

/// The text of a file, or nothing where the file is absent.
fn read(path: impl AsRef<Path>) -> String {
    std::fs::read_to_string(path).unwrap_or_default()
}

fn text(value: &Value) -> String {
    value.as_str().unwrap().to_owned()
}

fn items(value: &Value) -> &[Value] {
    value.as_array().unwrap()
}

/// The value of `key` in each entry of a list.
fn each(list: &Value, key: &str) -> BTreeSet<String> {
    items(list).iter().map(|entry| text(&entry[key])).collect()
}

/// The keys of an object.
fn keys(value: &Value) -> BTreeSet<&str> {
    let object = value.as_object().unwrap();
    object.keys().map(String::as_str).collect()
}

/// The part of a save that belongs to the worktree at `dir`.
fn worktree<'a>(view: &'a Value, dir: &Path) -> &'a Value {
    let path = dir.to_str().unwrap();
    let mut trees = items(&view["worktrees"]).iter();
    trees.find(|tree| tree["path"] == path).unwrap()
}

/// Each file of a list as `<state> <path>`.
fn states(files: &Value) -> BTreeSet<String> {
    items(files)
        .iter()
        .map(|f| format!("{} {}", text(&f["state"]), text(&f["path"])))
        .collect()
}

/// The first twelve digits of the SHA-256 of a path.
fn twelve_digits(path: &Path) -> String {
    let digest = Sha256::digest(path.to_str().unwrap());
    digest[..6].iter().fold(String::new(), |mut text, byte| {
        write!(text, "{byte:02x}").unwrap();
        text
    })
}

fn set<const N: usize>(entries: [&str; N]) -> BTreeSet<String> {
    entries.map(str::to_owned).into()
}

/// VERIFIES git-save:create-saves-all-work
#[test]
fn git_save_create_saves_all_work() {
    let scratch = Scratch::new();
    let repo = scratch.full_repo("foo");
    let linked = scratch.root().join("foo@fix");
    scratch.git(&repo, &["worktree", "add", "-q", "../foo@fix", "-b", "fix"]);
    write(&linked.join("README.md"), "fixed\n");
    write(&linked.join("fix.txt"), "fix\n");
    std::fs::remove_file(linked.join("src/a.rs")).unwrap();

    let printed = stdout_of(&scratch.exits(0, &repo, &["create"]));
    let ids = scratch.ids(&repo);
    assert_eq!(ids.len(), 1);
    assert!(printed.contains(&ids[0][..12]), "{printed}");
    assert!(!printed.contains(&ids[0]), "{printed}");

    let view = scratch.json(&repo, &["view", &ids[0]]);
    assert_eq!(items(&view["worktrees"]).len(), 2, "{view}");
    assert_eq!(
        states(&worktree(&view, &repo)["files"]),
        set(["changed README.md", "new new.txt"])
    );
    assert_eq!(
        states(&worktree(&view, &linked)["files"]),
        set(["changed README.md", "deleted src/a.rs", "new fix.txt"])
    );
    assert_eq!(
        each(&view["branches"], "name"),
        set(["fix", "main", "other"])
    );
    assert_eq!(each(&view["tags"], "name"), set(["v1"]));
    let stash = scratch.git(&repo, &["rev-parse", "stash@{0}"]);
    assert_eq!(each(&view["stashes"], "commit"), set([stash.trim()]));
    for (dir, file, content) in [
        (&repo, "README.md", "changed\n"),
        (&repo, "new.txt", "new\n"),
        (&repo, "src/a.rs", "first\n"),
        (&linked, "README.md", "fixed\n"),
        (&linked, "fix.txt", "fix\n"),
    ] {
        assert_eq!(scratch.saved_file(dir, &ids[0], file), content);
    }

    // A commit that only a detached `HEAD` names.
    scratch.git(&linked, &["switch", "-q", "--detach"]);
    scratch.git(&linked, &["commit", "-q", "--allow-empty", "-m", "loose"]);
    let loose = scratch.git(&linked, &["rev-parse", "HEAD"]);
    let id = scratch.create(&repo);
    scratch.git(&linked, &["switch", "-q", "fix"]);
    let view = scratch.json(&repo, &["view", &id]);
    let head = text(&worktree(&view, &linked)["head"]);
    assert_eq!(head, loose.trim());
    let parallel = scratch.parallel(&repo);
    for dir in [&repo, &parallel] {
        scratch.git(dir, &["reflog", "expire", "--expire=now", "--all"]);
        scratch.git(dir, &["gc", "-q", "--prune=now"]);
    }
    let exists = ["cat-file", "-e", &head];
    assert!(!scratch.try_git(&repo, &exists).status.success());
    scratch.git(&parallel, &exists);

    // Two calls at the same time, one in each worktree.
    write(&repo.join("README.md"), "both\n");
    write(&linked.join("README.md"), "both\n");
    let calls = [&repo, &linked].map(|dir| {
        let mut call = scratch.git_save(dir, &["create", "--json"]);
        call.stdout(Stdio::piped()).stderr(Stdio::piped());
        call.spawn().unwrap()
    });
    for call in calls {
        let out = call.wait_with_output().unwrap();
        assert_eq!(out.status.code(), Some(0), "{out:?}");
        let object: Value = serde_json::from_slice(&out.stdout).unwrap();
        for dir in [&repo, &linked] {
            let id = text(&object["id"]);
            assert_eq!(scratch.saved_file(dir, &id, "README.md"), "both\n");
        }
    }
}

/// VERIFIES git-save:create-saves-all-work
#[test]
fn git_save_create_saves_all_work_with_a_separate_git_folder() {
    let scratch = Scratch::new();
    let repo = scratch.root().join("foo");
    let folder = scratch.root().join("foo.git");
    write(&repo.join("README.md"), "first\n");
    let init = ["init", "-q", "-b", "main", "--separate-git-dir"];
    scratch.git(&repo, &[&init[..], &[folder.to_str().unwrap()]].concat());
    scratch.git(&repo, &["add", "."]);
    scratch.git(&repo, &["commit", "-q", "-m", "start here"]);
    write(&repo.join("README.md"), "changed\n");
    assert_only_readme_changed(&scratch, &repo);

    // From a linked worktree, git does not name the main checkout.
    scratch.git(&repo, &["worktree", "add", "-q", "../fix", "-b", "fix"]);
    let linked = scratch.root().join("fix");
    let out = scratch.exits(2, &linked, &["create"]);
    assert!(stderr_of(&out).contains("main checkout"), "{out:?}");
}

/// VERIFIES git-save:create-saves-all-work
#[test]
fn git_save_create_saves_all_work_in_a_submodule() {
    let scratch = Scratch::new();
    scratch.repo("source");
    let repo = scratch.repo("foo");
    let allow = ["-c", "protocol.file.allow=always"];
    let add = ["submodule", "--quiet", "add", "../source", "sub"];
    scratch.git(&repo, &[&allow[..], &add].concat());
    let sub = repo.join("sub");
    write(&sub.join("README.md"), "changed\n");
    assert_only_readme_changed(&scratch, &sub);
}

/// VERIFIES git-save:create-saves-all-work
#[test]
fn git_save_create_saves_all_work_beside_a_bare_folder() {
    let scratch = Scratch::new();
    let source = scratch.repo("source");
    let project = scratch.root().join("project");
    std::fs::create_dir(&project).unwrap();
    let clone = ["clone", "-q", "--bare", source.to_str().unwrap(), ".bare"];
    scratch.git(&project, &clone);
    let bare = project.join(".bare");
    scratch.git(&bare, &["worktree", "add", "-q", "../main", "main"]);
    let linked = project.join("main");
    write(&linked.join("README.md"), "changed\n");
    assert_only_readme_changed(&scratch, &linked);

    let parallel = scratch.parallel(&linked);
    let name = parallel.file_name().unwrap().to_str().unwrap();
    assert_eq!(name, format!("project-{}.git", twelve_digits(&bare)));
    scratch.git(&linked, &["reset", "-q", "--hard"]);
    scratch.exits(0, &linked, &["restore", "latest"]);
    assert_eq!(read(linked.join("README.md")), "changed\n");
}

/// Make a save in `dir`, and require that it holds one worktree with one
/// changed file.
#[track_caller]
fn assert_only_readme_changed(scratch: &Scratch, dir: &Path) {
    let id = scratch.create(dir);
    let view = scratch.json(dir, &["view", &id]);
    assert_eq!(items(&view["worktrees"]).len(), 1, "{view}");
    let files = &worktree(&view, dir)["files"];
    assert_eq!(states(files), set(["changed README.md"]));
    assert_eq!(scratch.saved_file(dir, &id, "README.md"), "changed\n");
}

/// VERIFIES git-save:create-saves-all-work
#[test]
fn git_save_create_saves_all_work_without_an_absent_worktree() {
    let scratch = Scratch::new();
    let repo = scratch.full_repo("foo");
    scratch.git(&repo, &["worktree", "add", "-q", "../gone", "-b", "gone"]);
    std::fs::remove_dir_all(scratch.root().join("gone")).unwrap();
    let out = scratch.exits(0, &repo, &["create"]);
    assert!(stderr_of(&out).contains("gone"), "{out:?}");
    let view = scratch.json(&repo, &["view", "latest"]);
    assert_eq!(each(&view["worktrees"], "path").len(), 1, "{view}");
}

/// VERIFIES git-save:create-saves-all-work
#[test]
fn git_save_create_saves_all_work_whatever_the_index_says() {
    let scratch = Scratch::new();
    let repo = scratch.repo("foo");
    scratch.git(&repo, &["config", "core.splitIndex", "true"]);
    scratch.git(&repo, &["update-index", "--split-index"]);
    // A staged file that did not change after it, a file with no content in
    // the index, and a file whose changes the index hides.
    write(&repo.join("staged.sh"), "staged\n");
    let mode = std::fs::Permissions::from_mode(0o755);
    std::fs::set_permissions(repo.join("staged.sh"), mode).unwrap();
    symlink("README.md", repo.join("link")).unwrap();
    scratch.git(&repo, &["add", "staged.sh", "link"]);
    write(&repo.join("intended.txt"), "intended\n");
    scratch.git(&repo, &["add", "-N", "intended.txt"]);
    scratch.git(&repo, &["update-index", "--assume-unchanged", "src/a.rs"]);
    write(&repo.join("src/a.rs"), "hidden\n");
    // A file that only left the index and is ignored now is in no save.
    scratch.git(&repo, &["rm", "-q", "--cached", "README.md"]);
    write(&repo.join(".git/info/exclude"), "README.md\n");

    let id = scratch.create(&repo);
    let view = scratch.json(&repo, &["view", &id]);
    let expected = [
        "changed src/a.rs",
        "deleted README.md",
        "new intended.txt",
        "new link",
        "new staged.sh",
    ];
    assert_eq!(states(&worktree(&view, &repo)["files"]), set(expected));
    for name in ["staged.sh", "link", "intended.txt", "src/a.rs"] {
        std::fs::remove_file(repo.join(name)).unwrap();
    }
    scratch.exits(0, &repo, &["restore", &id]);
    assert_eq!(read(repo.join("intended.txt")), "intended\n");
    assert_eq!(read(repo.join("src/a.rs")), "hidden\n");
    let staged = std::fs::metadata(repo.join("staged.sh")).unwrap();
    assert_eq!(staged.permissions().mode() & 0o111, 0o111);
    let link = std::fs::read_link(repo.join("link")).unwrap();
    assert_eq!(link, Path::new("README.md"));
}

/// VERIFIES git-save:saves-live-outside-the-repository
#[test]
fn git_save_saves_live_outside_the_repository() {
    let scratch = Scratch::new();
    let repo = scratch.full_repo("a/foo");
    let other = scratch.repo("b/foo");
    write(&repo.join("src/a.rs"), "staged\n");
    scratch.git(&repo, &["add", "src/a.rs"]);
    write(&repo.join("src/a.rs"), "changed\n");

    let before = scratch.project_state(&repo);
    let id = scratch.create(&repo);
    assert_eq!(scratch.project_state(&repo), before);
    let of_other = scratch.create(&other);
    assert_eq!(scratch.ids(&repo), [id.as_str()]);
    assert_eq!(scratch.ids(&other), [of_other.as_str()]);

    let folder = format!("exobrain/git-save/foo-{}.git", twelve_digits(&repo));
    let parallel = scratch.state().join(folder);
    assert_eq!(scratch.parallel(&repo), parallel);
    let bare = ["rev-parse", "--is-bare-repository"];
    assert_eq!(scratch.git(&parallel, &bare), "true\n");
    let saves = std::fs::metadata(parallel.parent().unwrap()).unwrap();
    assert_eq!(saves.permissions().mode() & 0o777, 0o700);
    scratch.git(&repo, &["worktree", "add", "-q", "../foo@fix", "-b", "fix"]);
    let linked = scratch.root().join("a/foo@fix");
    assert_eq!(scratch.parallel(&linked), parallel);

    // The repository loses the commit, and then it is gone.
    scratch.git(&repo, &["commit", "-q", "--amend", "-m", "again"]);
    scratch.git(&repo, &["reflog", "expire", "--expire=now", "--all"]);
    scratch.git(&repo, &["gc", "-q", "--prune=now"]);
    std::fs::remove_dir_all(&repo).unwrap();
    scratch.git(&parallel, &["fsck", "--full"]);
    scratch.repo("a/foo");
    scratch.exits(0, &repo, &["restore", &id]);
    assert_eq!(read(repo.join("README.md")), "changed\n");
    assert_eq!(read(repo.join("src/a.rs")), "changed\n");
    assert_eq!(read(repo.join("new.txt")), "new\n");
}

/// VERIFIES git-save:restore-destroys-nothing
#[test]
fn git_save_restore_destroys_nothing() {
    let scratch = Scratch::new();
    let repo = scratch.full_repo("foo");
    let [readme, source] = ["README.md", "src/a.rs"].map(|file| repo.join(file));
    let first = scratch.create(&repo);

    // A dry run writes nothing and makes no save.
    write(&readme, "later\n");
    write(&source, "later\n");
    let plan = scratch.json(&repo, &["restore", &first, "README.md", "--dry-run"]);
    assert!(plan["restored"].to_string().contains("README.md"), "{plan}");
    assert_eq!(read(&readme), "later\n");
    assert_eq!(scratch.ids(&repo).len(), 1);

    // A new save holds what the restore replaces.
    let kept = repo.join("kept.txt");
    write(&kept, "kept\n");
    scratch.exits(0, &repo, &["restore", &first, "README.md"]);
    assert_eq!([read(&readme), read(&source)], ["changed\n", "later\n"]);
    let newest = scratch.ids(&repo).remove(0);
    assert_ne!(newest, first);
    assert_eq!(scratch.saved_file(&repo, &newest, "README.md"), "later\n");

    // A branch and a tag that name another commit stay.
    scratch.git(&repo, &["commit", "-q", "--allow-empty", "-m", "more"]);
    scratch.git(&repo, &["branch", "-q", "-f", "other"]);
    scratch.git(&repo, &["tag", "-f", "v1"]);
    let refs = scratch.git(&repo, &["for-each-ref"]);
    for part in [["--branch", "other"], ["--tag", "v1"]] {
        let out = scratch.exits(1, &repo, &[&["restore", &first], &part[..]].concat());
        assert!(stderr_of(&out).contains(part[1]), "{out:?}");
    }
    assert_eq!(scratch.git(&repo, &["for-each-ref"]), refs);

    // A restore writes through no link, and still restores the rest.
    write(&readme, "later\n");
    let outside = scratch.root().join("outside");
    std::fs::create_dir(&outside).unwrap();
    std::fs::remove_dir_all(repo.join("src")).unwrap();
    symlink(&outside, repo.join("src")).unwrap();
    let out = scratch.exits(1, &repo, &["restore", &first]);
    assert!(stderr_of(&out).contains("src/a.rs"), "{out:?}");
    assert_eq!(std::fs::read_dir(&outside).unwrap().count(), 0);
    assert_eq!([read(&readme), read(&kept)], ["changed\n", "kept\n"]);

    restore_replaces_no_unsaved_file(&scratch);

    // Where the save before it fails, a restore writes nothing.
    write(&readme, "last\n");
    let parallel = scratch.parallel(&repo);
    let chmod = |mode: &str| {
        let mut chmod = Command::new("chmod");
        let status = chmod.args(["-R", mode]).arg(&parallel).status().unwrap();
        assert!(status.success());
    };
    chmod("a-w");
    let out = scratch
        .git_save(&repo, &["restore", &first, "README.md"])
        .output();
    chmod("u+w");
    assert_eq!(out.unwrap().status.code(), Some(2));
    assert_eq!(read(&readme), "last\n");
}

/// A file that git ignores now, and one inside a nested repository, are in
/// no save, so a restore leaves them out. An absent file comes back.
#[track_caller]
fn restore_replaces_no_unsaved_file(scratch: &Scratch) {
    let repo = scratch.repo("bar");
    let id = scratch.create(&repo);
    let readme = repo.join("README.md");
    scratch.git(&repo, &["rm", "-q", "-r", "--cached", "."]);
    write(&repo.join(".gitignore"), "README.md\n");
    std::fs::remove_dir_all(repo.join("src")).unwrap();
    scratch.repo("bar/src");
    write(&repo.join("src/a.rs"), "nested\n");
    write(&readme, "private\n");

    let out = scratch.exits(1, &repo, &["restore", &id]);
    for name in ["README.md", "src/a.rs"] {
        assert!(stderr_of(&out).contains(name), "{out:?}");
    }
    assert_eq!(read(&readme), "private\n");
    assert_eq!(read(repo.join("src/a.rs")), "nested\n");
    std::fs::remove_file(&readme).unwrap();
    scratch.exits(0, &repo, &["restore", &id, "README.md"]);
    assert_eq!(read(&readme), "first\n");
}

/// VERIFIES git-save:restore-gives-work-back
#[test]
fn git_save_restore_gives_work_back() {
    let scratch = Scratch::new();
    let repo = scratch.full_repo("foo");
    let work = || {
        let [_, _, refs, stashes] = scratch.project_state(&repo);
        [
            read(repo.join("README.md")),
            read(repo.join("new.txt")),
            refs,
            stashes,
        ]
    };
    let before = work();
    let id = scratch.create(&repo);
    let view = scratch.json(&repo, &["view", &id]);
    let number = view["stashes"][0]["number"].to_string();
    for (destroy, part) in [
        (&["reset", "-q", "--hard"][..], &["README.md"][..]),
        (&["restore", "."], &["README.md"]),
        (&["clean", "-q", "-fd"], &[]),
        (&["stash", "drop", "-q"], &["--stash", &number]),
        (&["branch", "-q", "-D", "other"], &["--branch", "other"]),
        (&["tag", "-d", "v1"], &["--tag", "v1"]),
    ] {
        scratch.git(&repo, destroy);
        assert_ne!(work(), before, "{destroy:?}");
        scratch.exits(0, &repo, &[&["restore", &id], part].concat());
        assert_eq!(work(), before, "{destroy:?}");
        // What already has the state of the save stays as it is.
        scratch.exits(0, &repo, &[&["restore", &id], part].concat());
        assert_eq!(work(), before, "{destroy:?}");
    }

    // A named folder comes back, with no change of a staged version or of a
    // file that is equal.
    let inode = || std::fs::metadata(repo.join("new.txt")).unwrap().ino();
    let equal = inode();
    write(&repo.join("src/a.rs"), "staged\n");
    scratch.git(&repo, &["add", "src/a.rs"]);
    scratch.exits(0, &repo, &["restore", &id, "src"]);
    scratch.exits(0, &repo, &["restore", &id]);
    assert_eq!(read(repo.join("src/a.rs")), "first\n");
    assert_eq!(scratch.git(&repo, &["show", ":src/a.rs"]), "staged\n");
    assert_eq!(inode(), equal);

    // A removed worktree.
    let linked = scratch.root().join("foo@fix");
    scratch.git(&repo, &["worktree", "add", "-q", "../foo@fix", "-b", "fix"]);
    write(&linked.join("fix.txt"), "fix\n");
    let id = scratch.create(&repo);
    scratch.git(&repo, &["worktree", "remove", "--force", "../foo@fix"]);
    scratch.git(&repo, &["worktree", "add", "-q", "../foo@fix", "fix"]);
    assert!(!linked.join("fix.txt").exists());
    scratch.exits(0, &linked, &["restore", &id]);
    assert_eq!(read(linked.join("fix.txt")), "fix\n");
    assert_eq!(read(linked.join("README.md")), "first\n");
}

/// VERIFIES git-save:restore-gives-work-back
#[test]
fn git_save_restore_gives_work_back_to_a_new_repository() {
    let scratch = Scratch::new();
    let repo = scratch.full_repo("foo");
    let object = |name: &str| scratch.git(&repo, &["rev-parse", name]);
    let names = ["stash@{0}", "refs/heads/other", "refs/tags/v1"];
    let before = names.map(object);
    let id = scratch.create(&repo);
    std::fs::remove_dir_all(&repo).unwrap();
    let parallel = scratch.parallel(&scratch.repo("foo"));
    scratch.git(&parallel, &["reflog", "expire", "--expire=now", "--all"]);
    scratch.git(&parallel, &["gc", "-q", "--prune=now"]);

    for part in [["--stash", "0"], ["--branch", "other"], ["--tag", "v1"]] {
        scratch.exits(0, &repo, &[&["restore", &id], &part[..]].concat());
    }
    assert_eq!(names.map(object), before);
    scratch.git(&repo, &["fsck", "--full"]);
    let entry = scratch.git(&repo, &["stash", "show", "-p", "stash@{0}"]);
    assert!(entry.contains("+in the stash"), "{entry}");
}

/// VERIFIES git-save:restore-gives-work-back
#[test]
fn git_save_restore_gives_work_back_from_a_history_with_a_flaw() {
    let scratch = Scratch::new();
    let repo = scratch.repo("foo");
    // A tree whose file mode starts with a zero, as some old tools wrote it.
    let blob = scratch.git(&repo, &["rev-parse", "HEAD:README.md"]);
    let mut tree = b"0100644 README.md\0".to_vec();
    for at in (0..40).step_by(2) {
        tree.push(u8::from_str_radix(&blob[at..at + 2], 16).unwrap());
    }
    let file = scratch.root().join("tree");
    std::fs::write(&file, tree).unwrap();
    let hash = ["hash-object", "-t", "tree", "-w", "--literally"];
    let tree = scratch.git(&repo, &[&hash[..], &[file.to_str().unwrap()]].concat());
    let commit = ["commit-tree", tree.trim(), "-m", "old"];
    let old = scratch.git(&repo, &commit);
    scratch.git(&repo, &["branch", "old", old.trim()]);
    let strict = "[transfer]\n\tfsckObjects = true\n";
    write(&scratch.root().join("home/.gitconfig"), strict);

    let id = scratch.create(&repo);
    std::fs::remove_dir_all(&repo).unwrap();
    scratch.repo("foo");
    scratch.exits(0, &repo, &["restore", &id, "--branch", "old"]);
    assert_eq!(scratch.git(&repo, &["rev-parse", "old"]), old);
}

/// VERIFIES git-save:exit-codes
#[test]
fn git_save_exit_codes() {
    let scratch = Scratch::new();
    let repo = scratch.full_repo("foo");
    let readme = repo.join("README.md");
    assert_eq!(scratch.ids(&repo), Vec::<String>::new());
    let id = scratch.create(&repo);
    write(&readme, "later\n");
    let diff = scratch.exits(0, &repo, &["diff", &id]);
    assert!(stdout_of(&diff).contains("+later"), "{diff:?}");

    scratch.git(&repo, &["branch", "-q", "-f", "other", "main"]);
    for more in [&[][..], &["--dry-run"]] {
        let args = [&["restore", &id, "--branch", "other"], more].concat();
        scratch.exits(1, &repo, &args);
    }

    for (args, name) in [
        (&["restore", "no-such-save"][..], "no-such-save"),
        (&["view", "no-such-save"], "no-such-save"),
        (&["restore", &id, "README.md", "absent.txt"], "absent.txt"),
        (&["restore", &id, "--stash", "9"], "9"),
        (&["restore", &id, "--branch", "absent"], "absent"),
        (&["restore", &id, "--tag", "absent"], "absent"),
    ] {
        let out = scratch.exits(2, &repo, args);
        assert_eq!(stdout_of(&out), "", "{args:?}");
        assert!(stderr_of(&out).contains(name), "{args:?}: {out:?}");
    }
    assert_eq!(read(&readme), "later\n");

    // A file stands where the state folder belongs, so no save is possible.
    let blocked = scratch.root().join("blocked");
    write(&blocked, "");
    let mut create = scratch.git_save(&repo, &["create"]);
    let out = create.env("XDG_STATE_HOME", &blocked).output().unwrap();
    assert_eq!(out.status.code(), Some(2), "{out:?}");
    assert_eq!(stdout_of(&out), "");
    let folder = blocked.to_str().unwrap();
    assert!(stderr_of(&out).contains(folder), "{out:?}");
}

/// VERIFIES git-save:same-state-is-saved-once
#[test]
fn git_save_same_state_is_saved_once() {
    let scratch = Scratch::new();
    let repo = scratch.full_repo("foo");
    let first = scratch.json(&repo, &["create"]);
    let second = scratch.json(&repo, &["create"]);
    assert_eq!(first["created"], true);
    assert_eq!(second["created"], false);
    assert_eq!(first["id"], second["id"]);
    assert_eq!(scratch.ids(&repo).len(), 1);

    // A dropped stash entry is a new state too.
    scratch.git(&repo, &["stash", "drop", "-q"]);
    assert_eq!(scratch.json(&repo, &["create"])["created"], true);
    assert_eq!(scratch.ids(&repo).len(), 2);
}

/// VERIFIES git-save:no-save-is-deleted
#[test]
fn git_save_no_save_is_deleted() {
    let scratch = Scratch::new();
    let repo = scratch.repo("foo");
    let readme = repo.join("README.md");
    write(&readme, "oldest\n");
    let mut ids = vec![scratch.create(&repo)];
    for number in 0..10 {
        write(&readme, &format!("change {number}\n"));
        ids.insert(0, scratch.create(&repo));
    }
    let parallel = scratch.parallel(&repo);
    scratch.git(&parallel, &["reflog", "expire", "--expire=now", "--all"]);
    scratch.git(&parallel, &["gc", "-q", "--prune=now"]);

    assert_eq!(scratch.ids(&repo), ids);
    scratch.exits(0, &repo, &["restore", &ids[10]]);
    assert_eq!(read(&readme), "oldest\n");
    let help = stdout_of(&scratch.exits(0, &repo, &["--help"]));
    for word in ["grow", "exobrain git-save path"] {
        assert!(help.contains(word), "{word}: {help}");
    }
}

/// VERIFIES git-save:a-save-can-be-read
#[test]
fn git_save_a_save_can_be_read() {
    let scratch = Scratch::new();
    let repo = scratch.repo("foo");
    let readme = repo.join("README.md");
    let folder = scratch.parallel(&repo);
    assert!(folder.is_absolute() && !folder.exists(), "{folder:?}");

    write(&readme, "one\n");
    let one = scratch.create(&repo);
    write(&readme, "two\n");
    let two = scratch.create(&repo);
    write(&readme, "now\n");
    write(&repo.join("new.txt"), "new\n");
    let before = scratch.project_state(&repo);

    let list = stdout_of(&scratch.exits(0, &repo, &["list"]));
    let at = |id: &str| list.find(&id[..12]).unwrap();
    assert!(at(&two) < at(&one), "{list}");
    assert_eq!(text(&scratch.json(&repo, &["view", "latest"])["id"]), two);
    let view = stdout_of(&scratch.exits(0, &repo, &["view", &one]));
    assert!(
        view.contains("README.md") && view.contains("main"),
        "{view}"
    );

    let patch = stdout_of(&scratch.exits(0, &repo, &["diff", "latest", "README.md"]));
    assert!(patch.contains("\n-two\n+now\n"), "{patch}");
    assert!(!patch.contains("new.txt"), "{patch}");
    let patch = stdout_of(&scratch.exits(0, &repo, &["diff", &one]));
    assert!(patch.contains("\n-one\n+now\n"), "{patch}");
    assert!(patch.contains("new.txt"), "{patch}");

    let printed = stdout_of(&scratch.exits(0, &repo, &["path"]));
    assert_eq!(Path::new(printed.trim_end()), folder);
    assert!(folder.is_dir());
    assert_eq!(scratch.project_state(&repo), before);
    assert_eq!(scratch.ids(&repo), [two.as_str(), one.as_str()]);

    let out = stdout_of(&scratch.exits(0, &repo, &["restore", "latest"]));
    assert_eq!(read(&readme), "two\n");
    let from = format!("from {}", &two[..12]);
    assert!(out.lines().any(|line| line == from), "{out}");
}

/// VERIFIES git-save:a-save-can-be-read
#[test]
fn git_save_a_save_can_be_read_beyond_the_limit_of_the_list() {
    let scratch = Scratch::new();
    let repo = scratch.repo("foo");
    let readme = repo.join("README.md");
    let ids = ["one\n", "two\n", "three\n"].map(|content| {
        write(&readme, content);
        scratch.create(&repo)
    });
    let [oldest, _, newest] = &ids;

    let cut = scratch.json(&repo, &["list", "--limit", "1"]);
    assert_eq!(each(&cut["saves"], "id"), set([newest]));
    assert_eq!(cut["total"], 3);
    let printed = stdout_of(&scratch.exits(0, &repo, &["list", "--limit", "1"]));
    for word in [&newest[..12], "3", "--limit"] {
        assert!(printed.contains(word), "{word}: {printed}");
    }
    let whole = stdout_of(&scratch.exits(0, &repo, &["list"]));
    assert!(!whole.contains("--limit"), "{whole}");

    for form in [&oldest[..12], &oldest[..20], oldest] {
        let view = scratch.json(&repo, &["view", form]);
        assert_eq!(text(&view["id"]), *oldest);
    }
    let diff = scratch.exits(0, &repo, &["diff", &oldest[..12]]);
    assert!(stdout_of(&diff).contains("\n-one\n+three\n"), "{diff:?}");
    scratch.exits(0, &repo, &["restore", &oldest[..12]]);
    assert_eq!(read(&readme), "one\n");
}

/// VERIFIES git-save:a-save-can-be-read
#[test]
fn git_save_a_save_can_be_read_in_a_folder_with_a_colon_and_a_quote() {
    let scratch = Scratch::new();
    let repo = scratch.repo("a:b\"c\\d");
    let readme = repo.join("README.md");
    write(&readme, "saved\n");
    let id = scratch.create(&repo);
    write(&readme, "now\n");
    let diff = stdout_of(&scratch.exits(0, &repo, &["diff", &id]));
    assert!(diff.contains("\n-saved\n+now\n"), "{diff}");
    let plan = scratch.json(&repo, &["restore", &id, "--dry-run"]);
    assert_eq!(plan["restored"], serde_json::json!(["README.md"]));
    scratch.exits(0, &repo, &["restore", &id]);
    assert_eq!(read(&readme), "saved\n");
}

/// VERIFIES git-save:the-message-describes-the-save
#[test]
fn git_save_the_message_describes_the_save() {
    let scratch = Scratch::new();
    let repo = scratch.repo("foo");
    let readme = repo.join("README.md");
    write(&readme, "in the stash\n");
    scratch.git(&repo, &["stash", "push", "-q"]);
    scratch.git(&repo, &["switch", "-q", "-c", "topic"]);
    write(&readme, "topic\n");
    scratch.git(&repo, &["commit", "-q", "-a", "-m", "take the topic"]);
    scratch.git(&repo, &["switch", "-q", "main"]);
    write(&readme, "main\n");
    scratch.git(&repo, &["commit", "-q", "-a", "-m", "take the trunk"]);
    write(&repo.join("new.txt"), "new\n");

    // The message, with the trailers as git reads them.
    let message = || {
        let id = scratch.create(&repo);
        let view = scratch.json(&repo, &["view", &id]);
        let commit = text(&worktree(&view, &repo)["commit"]);
        let format = "--format=%s%n%(trailers:only)";
        scratch.git(&scratch.parallel(&repo), &["log", "-1", format, &commit])
    };
    let has = |message: &str, lines: &[&str]| {
        for line in lines {
            assert!(message.lines().any(|l| l == *line), "{line}: {message}");
        }
    };
    let head = |message: &str, subject: &str| {
        let line = message.lines().find(|l| l.starts_with("Head: ")).unwrap();
        let commit = scratch.git(&repo, &["rev-parse", "HEAD"]);
        assert!(
            line.contains(&commit[..7]) && line.ends_with(subject),
            "{line}"
        );
    };
    let path = format!("Worktree: {}", repo.display());

    assert!(!scratch.try_git(&repo, &["merge", "topic"]).status.success());
    let merge = message();
    let first = "save foo: 1 changed, 1 new, 0 deleted on main";
    let state = ["Branch: main", "Stashes: 1", "In-progress: merge"];
    has(&merge, &[first, &path]);
    has(&merge, &state);
    head(&merge, "take the trunk");
    assert!(!merge.contains("new.txt"), "{merge}");

    scratch.git(&repo, &["merge", "--abort"]);
    assert!(!message().contains("In-progress"));
    scratch.git(&repo, &["switch", "-q", "topic"]);
    assert!(!scratch.try_git(&repo, &["rebase", "main"]).status.success());
    let rebase = message();
    let first = "save foo: 1 changed, 1 new, 0 deleted on a detached HEAD";
    has(&rebase, &[first, &path, "In-progress: rebase"]);
    head(&rebase, "take the trunk");
    assert!(!rebase.contains("Branch: "), "{rebase}");
}

/// A call that reads the saves of the repository that was at `../foo`.
fn of<'a>(args: &[&'a str]) -> Vec<&'a str> {
    [args, &["--of", "../foo"]].concat()
}

/// VERIFIES git-save:a-moved-repository-keeps-its-saves
#[test]
fn git_save_a_moved_repository_keeps_its_saves() {
    let scratch = Scratch::new();
    let foo = scratch.full_repo("foo");
    let id = scratch.create(&foo);
    let folder = scratch.parallel(&foo);
    let bar = scratch.root().join("bar");
    std::fs::rename(&foo, &bar).unwrap();
    write(&bar.join("README.md"), "later\n");

    assert_eq!(scratch.ids(&bar), Vec::<String>::new());
    let list = scratch.json(&bar, &of(&["list"]));
    assert_eq!(each(&list["saves"], "id"), set([&id]));
    assert_eq!(text(&scratch.json(&bar, &of(&["view", &id]))["id"]), id);
    let path = text(&scratch.json(&bar, &of(&["path"]))["path"]);
    assert_eq!(Path::new(&path), folder);
    let diff = scratch.exits(0, &bar, &of(&["diff", "latest"]));
    assert!(
        stdout_of(&diff).contains("\n-changed\n+later\n"),
        "{diff:?}"
    );

    scratch.exits(0, &bar, &of(&["restore", "latest"]));
    assert_eq!(read(bar.join("README.md")), "changed\n");
    let own = scratch.ids(&bar);
    assert_eq!(own.len(), 1);
    assert_eq!(scratch.saved_file(&bar, &own[0], "README.md"), "later\n");
}

/// VERIFIES git-save:output-serves-a-person-and-a-program
#[test]
fn git_save_output_serves_a_person_and_a_program() {
    let scratch = Scratch::new();
    let repo = scratch.full_repo("foo");
    for command in ["create", "list"] {
        let printed = stdout_of(&scratch.exits(0, &repo, &[command]));
        assert!(printed.contains("exobrain git-save "), "{printed}");
    }
    write(&repo.join("README.md"), "later\n");

    let view = ["id", "time", "worktrees", "stashes", "branches", "tags"];
    let restore = ["id", "saved", "dry_run", "restored", "left_out"];
    let mut objects = Vec::new();
    for (args, expected) in [
        (&["create"][..], &["id", "created"][..]),
        (&["list"], &["total", "saves"]),
        (&["view", "latest"], &view),
        (&["path"], &["path"]),
        (&["restore", "latest", "--dry-run"], &restore),
    ] {
        let out = scratch.exits(0, &repo, &[args, &["--json"]].concat());
        let printed: String = stdout_of(&out).split_whitespace().collect();
        assert!(printed.starts_with("{\"schema_version\":1,"), "{printed}");
        let object: Value = serde_json::from_slice(&out.stdout).unwrap();
        let mut documented: BTreeSet<&str> = expected.iter().copied().collect();
        documented.insert("schema_version");
        assert_eq!(keys(&object), documented, "{args:?}");
        objects.push(object);
    }

    let save = &objects[1]["saves"][0];
    assert_eq!(keys(save), ["id", "time", "worktrees"].into());
    let time = text(&save["time"]);
    assert!(time.ends_with('Z') && time.parse::<jiff::Timestamp>().is_ok());
    let tree = ["path", "branch", "head", "commit"];
    assert_eq!(keys(&save["worktrees"][0]), tree.into());
    let view = &objects[2];
    let mut with_files = BTreeSet::from(tree);
    with_files.insert("files");
    assert_eq!(keys(&view["worktrees"][0]), with_files);
    let stash = &view["stashes"][0];
    assert_eq!(keys(stash), ["number", "message", "commit"].into());
    assert!(text(&stash["message"]).contains("kept aside"), "{stash}");
    for list in ["branches", "tags"] {
        assert_eq!(keys(&view[list][0]), ["name", "commit"].into(), "{list}");
    }
    assert_eq!(objects[4]["saved"], Value::Null);
    assert_eq!(objects[4]["dry_run"], true);

    write(&repo.join("README.md"), "last\n");
    let diff = scratch.json(&repo, &["diff", "latest"]);
    assert_eq!(keys(&diff), ["schema_version", "id", "files"].into());
    assert_eq!(states(&diff["files"]), set(["changed README.md"]));
    let done = scratch.json(&repo, &["restore", "latest"]);
    assert_eq!(text(&done["saved"]), scratch.ids(&repo)[0]);
    assert!(done["restored"].to_string().contains("README.md"), "{done}");

    scratch.git(&repo, &["branch", "-q", "-f", "other", "main"]);
    let id = scratch.ids(&repo).pop().unwrap();
    let args = ["restore", &id, "--branch", "other", "--json"];
    let out = scratch.exits(1, &repo, &args);
    let object: Value = serde_json::from_slice(&out.stdout).unwrap();
    let left = &object["left_out"][0];
    assert_eq!(keys(left), ["name", "reason"].into());
    assert_eq!(text(&left["name"]), "other");
}

/// VERIFIES git-save:output-serves-a-person-and-a-program
#[test]
fn git_save_output_serves_a_person_and_a_program_on_an_error() {
    let scratch = Scratch::new();
    let repo = scratch.repo("foo");
    let empty = scratch.root().join("empty");
    std::fs::create_dir(&empty).unwrap();
    let none = scratch.exits(2, &repo, &["view", "latest"]);
    assert!(
        stderr_of(&none).contains("exobrain git-save create"),
        "{none:?}"
    );
    let id = scratch.create(&repo);

    for (dir, args, kind) in [
        (&repo, &["view", "no-such-save"][..], "NoSuchSave"),
        (&repo, &["restore", &id, "absent.txt"], "NotInSave"),
        (&repo, &["restore", &id, "--no-such-option"], "BadUsage"),
        (&empty, &["create"], "NotARepository"),
    ] {
        let out = scratch.exits(2, dir, &[args, &["--json"]].concat());
        assert_eq!(stdout_of(&out), "", "{args:?}");
        let object: Value = serde_json::from_slice(&out.stderr).unwrap();
        let documented = ["schema_version", "kind", "message", "next_step"];
        assert_eq!(keys(&object), documented.into(), "{args:?}");
        assert_eq!(object["schema_version"], 1);
        assert_eq!(object["kind"], kind, "{object}");
    }
}

/// VERIFIES git-save:help-states-the-limits
#[test]
fn git_save_help_states_the_limits_on_each_page() {
    let scratch = Scratch::new();
    let dir = scratch.root();
    let pages = ["", "create", "list", "view", "diff", "restore", "path"];
    for page in pages {
        let args = [page, "--help"];
        let args = if page.is_empty() { &args[1..] } else { &args };
        let help = stdout_of(&scratch.exits(0, &dir, args));
        for part in ["Example:", "Exit codes:", "Limits:", "exobrain git-save"] {
            assert!(help.contains(part), "{page}: {part}: {help}");
        }
    }
}

/// VERIFIES git-save:help-states-the-limits
#[test]
fn git_save_help_states_the_limits() {
    let scratch = Scratch::new();
    let repo = scratch.repo("foo");
    let help = stdout_of(&scratch.exits(0, &repo, &["create", "--help"]));
    for word in [
        "ignored",
        "submodule",
        "nested",
        "staged",
        "LFS",
        "partial clone",
        "bare",
        "is gone",
    ] {
        assert!(help.contains(word), "{word}: {help}");
    }

    write(&repo.join(".gitignore"), ".env\n");
    write(&repo.join(".env"), "A=1\n");
    write(&repo.join("README.md"), "staged\n");
    scratch.git(&repo, &["add", "README.md"]);
    write(&repo.join("README.md"), "changed\n");
    scratch.repo("foo/nested");
    let id = scratch.create(&repo);
    assert_eq!(scratch.saved_file(&repo, &id, "README.md"), "changed\n");
    let view = scratch.json(&repo, &["view", &id]);
    let commit = text(&worktree(&view, &repo)["commit"]);
    let tree = ["ls-tree", "-r", "--name-only", &commit];
    let names = scratch.git(&scratch.parallel(&repo), &tree);
    assert!(names.contains(".gitignore"), "{names}");
    for absent in [".env", "nested/README.md"] {
        assert!(!names.lines().any(|name| name == absent), "{names}");
    }
}
