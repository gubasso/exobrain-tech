//! Acceptance tests of `exobrain git-save prune`, each in a scratch home.
//! The test names carry the requirement they verify: `save-prune:*` in
//! `SPEC-save-prune.md`.
//!
//! A test never waits for a real day. [`Scratch::dated`] writes the saves again with
//! the ages that a test needs. No test deletes a save of a real project.

#![allow(clippy::unwrap_used, reason = "a test aborts on a broken fixture")]

mod support;

use std::fs::{File, Permissions};
use std::os::unix::fs::{PermissionsExt as _, symlink};
use std::path::{Path, PathBuf};
use std::process::{Child, Output, Stdio};
use std::time::{Duration, Instant};

use serde_json::Value;

use support::scratch::{Scratch, items, keys, read, stderr_of, stdout_of, text, write};
use support::write_script;

/// A git that fails at each `gc`.
const NO_GC: &str = r#"#!/bin/sh
for arg in "$@"; do
    if [ "$arg" = gc ]; then echo 'no gc here' >&2; exit 1; fi
done
exec '@GIT@' "$@"
"#;

/// The longest time that a call may take before the test says that it hangs.
const LIMIT: Duration = Duration::from_secs(30);

/// A repository with one save for each of these ages, the oldest first. The
/// save `n` holds `save <n>` in `README.md`.
#[track_caller]
fn project(scratch: &Scratch, path: &str, days: &[u64]) -> (PathBuf, Vec<String>) {
    let dir = scratch.repo(path);
    for number in 0..days.len() {
        write(&dir.join("README.md"), &format!("save {number}\n"));
        scratch.create(&dir);
    }
    let ids = scratch.dated(&dir, days);
    (dir, ids)
}

/// Run `exobrain git-save prune`, and require the exit code.
#[track_caller]
fn prune(scratch: &Scratch, code: i32, dir: &Path, args: &[&str]) -> Output {
    let mut command = scratch.git_save(dir, &[&["prune"], args].concat());
    let out = command.stdin(Stdio::null()).output().unwrap();
    assert_eq!(out.status.code(), Some(code), "{args:?}: {out:?}");
    out
}

/// The ids of the saves of a project that can be gone.
#[track_caller]
fn ids_of(scratch: &Scratch, project: &Path) -> Vec<String> {
    let args = ["list", "--of", project.to_str().unwrap()];
    let list = scratch.json(&scratch.root(), &args);
    items(&list["saves"])
        .iter()
        .map(|save| text(&save["id"]))
        .collect()
}

fn configure(scratch: &Scratch, content: &str) -> PathBuf {
    let file = scratch.root().join("config/exobrain/git-save.toml");
    write(&file, content);
    file
}

/// The bytes of all files below `folder`.
fn size(folder: &Path) -> u64 {
    let entries = std::fs::read_dir(folder).unwrap().map(Result::unwrap);
    let sizes = entries.map(|entry| {
        let about = entry.metadata().unwrap();
        if about.is_dir() {
            size(&entry.path())
        } else {
            about.len()
        }
    });
    sizes.sum()
}

/// Bytes that no program can make smaller.
fn noise(len: usize) -> Vec<u8> {
    let mut state = 0x9E37_79B9_7F4A_7C15_u64;
    let bytes = std::iter::repeat_with(|| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state.to_le_bytes()[3]
    });
    bytes.take(len).collect()
}

fn start(scratch: &Scratch, dir: &Path, args: &[&str]) -> Child {
    let mut command = scratch.git_save(dir, args);
    command.stdin(Stdio::null());
    command.stdout(Stdio::piped()).stderr(Stdio::piped());
    command.spawn().unwrap()
}

/// The output of a call that ends in time.
#[track_caller]
fn ends(mut child: Child) -> Output {
    let begin = Instant::now();
    while child.try_wait().unwrap().is_none() {
        let late = begin.elapsed() > LIMIT;
        if late {
            child.kill().unwrap();
        }
        assert!(!late, "the call waits for ever");
        std::thread::sleep(Duration::from_millis(5));
    }
    child.wait_with_output().unwrap()
}

/// Require that the call still waits after a time in which it can end.
#[track_caller]
fn waits(child: &mut Child, what: &str) {
    std::thread::sleep(Duration::from_millis(400));
    assert!(child.try_wait().unwrap().is_none(), "{what} did not wait");
}

/// VERIFIES save-prune:only-old-saves-go
#[test]
fn save_prune_only_old_saves_go() {
    let scratch = Scratch::new();
    let (repo, ids) = project(&scratch, "foo", &[50, 40, 20, 10, 0]);
    prune(
        &scratch,
        0,
        &repo,
        &["--yes", "--older-than", "30d", "--keep", "4"],
    );
    assert_eq!(scratch.ids(&repo), ids[..4]);
    prune(
        &scratch,
        0,
        &repo,
        &["--yes", "--older-than", "30d", "--keep", "1"],
    );
    assert_eq!(scratch.ids(&repo), ids[..3]);
    prune(
        &scratch,
        0,
        &repo,
        &["--yes", "--older-than", "2w", "--keep", "1"],
    );
    assert_eq!(scratch.ids(&repo), ids[..2]);
    // The newest save stays, whatever its age.
    prune(
        &scratch,
        0,
        &repo,
        &["--yes", "--older-than", "0d", "--keep", "1"],
    );
    assert_eq!(scratch.ids(&repo), ids[..1]);
    scratch.exits(0, &repo, &["restore", "latest"]);
    assert_eq!(read(repo.join("README.md")), "save 4\n");
    prune(&scratch, 2, &scratch.root(), &["--yes"]);
}

/// VERIFIES save-prune:only-old-saves-go
#[test]
fn save_prune_only_old_saves_go_in_a_row() {
    let scratch = Scratch::new();
    let (repo, ids) = project(&scratch, "foo", &[50, 5, 40, 0]);
    prune(
        &scratch,
        0,
        &repo,
        &["--yes", "--older-than", "30d", "--keep", "1"],
    );
    assert_eq!(scratch.ids(&repo), ids[..3]);
}

/// VERIFIES save-prune:only-old-saves-go
#[test]
fn save_prune_only_old_saves_go_and_the_others_stay_whole() {
    let scratch = Scratch::new();
    let repo = scratch.full_repo("foo");
    for number in 0..4 {
        write(&repo.join("new.txt"), &format!("save {number}\n"));
        scratch.create(&repo);
    }
    let ids = scratch.dated(&repo, &[50, 40, 20, 0]);
    prune(&scratch, 0, &repo, &["--yes", "--keep", "1"]);
    assert_eq!(scratch.ids(&repo), ids[..2]);

    let other = scratch.repo("other");
    let of = ["--of", repo.to_str().unwrap()];
    for part in [
        &["new.txt"][..],
        &["--stash", "0"],
        &["--branch", "other"],
        &["--tag", "v1"],
    ] {
        let args = [&["restore", &ids[1]], part, &of].concat();
        scratch.exits(0, &other, &args);
    }
    assert_eq!(read(other.join("new.txt")), "save 2\n");
    for name in ["stash@{0}", "refs/heads/other", "refs/tags/v1"] {
        let [here, there] = [&other, &repo].map(|dir| scratch.git(dir, &["rev-parse", name]));
        assert_eq!(here, there, "{name}");
    }
    scratch.git(&other, &["fsck", "--full"]);
    assert!(!other.join(".git/shallow").exists());
    scratch.git(&scratch.parallel(&repo), &["fsck", "--full"]);

    // The next save, with a branch that the store does not know, is whole.
    scratch.git(&repo, &["switch", "-q", "-c", "late"]);
    scratch.git(&repo, &["commit", "-q", "-a", "-m", "late"]);
    let id = scratch.create(&repo);
    let args = ["restore", &id, "--branch", "late", of[0], of[1]];
    scratch.exits(0, &other, &args);
    scratch.git(&other, &["fsck", "--full"]);
}

/// VERIFIES save-prune:only-old-saves-go
#[test]
fn save_prune_only_old_saves_go_and_an_unchanged_state_is_not_old() {
    let scratch = Scratch::new();
    let repo = scratch.repo("foo");
    let readme = repo.join("README.md");
    write(&readme, "work\n");
    scratch.create(&repo);
    scratch.dated(&repo, &[31]);
    // The work stands there for a month. A reset of today takes it.
    let id = scratch.create(&repo);
    scratch.git(&repo, &["reset", "-q", "--hard"]);
    for number in 0..10 {
        write(&repo.join("other"), &format!("{number}\n"));
        scratch.create(&repo);
    }
    prune(&scratch, 0, &repo, &["--yes"]);
    assert_eq!(scratch.ids(&repo).len(), 11);
    scratch.exits(0, &repo, &["restore", &id, "README.md"]);
    assert_eq!(read(&readme), "work\n");
}

/// VERIFIES save-prune:the-disk-space-is-free
#[test]
fn save_prune_the_disk_space_is_free() {
    let scratch = Scratch::new();
    let repo = scratch.repo("foo");
    let large = repo.join("large");
    std::fs::write(&large, noise(5_000_000)).unwrap();
    let blob = scratch.git(&repo, &["hash-object", "large"]);
    scratch.git(&repo, &["switch", "-q", "--detach"]);
    scratch.git(
        &repo,
        &[
            "commit",
            "-q",
            "--allow-empty",
            "-m",
            "only the old save names me",
        ],
    );
    let commit = scratch.git(&repo, &["rev-parse", "HEAD"]);
    scratch.create(&repo);
    std::fs::remove_file(&large).unwrap();
    scratch.git(&repo, &["switch", "-q", "main"]);
    write(&repo.join("README.md"), "now\n");
    scratch.create(&repo);
    scratch.dated(&repo, &[40, 0]);

    let store = scratch.parallel(&repo);
    let has = |object: &str| {
        let args = ["cat-file", "-e", object.trim()];
        scratch.try_git(&store, &args).status.success()
    };
    assert!(has(&blob) && has(&commit));
    let (before, project) = (size(&store), scratch.project_state(&repo));
    let plan = scratch.json(&repo, &["prune", "--dry-run", "--keep", "1"]);
    let about = plan["projects"][0]["bytes"].as_u64().unwrap();
    assert!((4_900_000..6_000_000).contains(&about), "{plan}");
    let done = scratch.json(&repo, &["prune", "--yes", "--keep", "1"]);
    assert!(!has(&blob) && !has(&commit));
    assert!(size(&store) + 5_000_000 < before, "{before}");
    assert!(done["projects"][0]["bytes"].as_u64().unwrap() > 5_000_000);
    assert_eq!(scratch.project_state(&repo), project);
}

/// A project with three saves, where the oldest alone holds a file of 2 MB,
/// and the git configuration of its user.
fn project_with_settings(scratch: &Scratch, settings: &str) -> (PathBuf, PathBuf) {
    write(&scratch.root().join("home/.gitconfig"), settings);
    let repo = scratch.repo("foo");
    std::fs::write(repo.join("large"), noise(2_000_000)).unwrap();
    scratch.create(&repo);
    std::fs::remove_file(repo.join("large")).unwrap();
    for content in ["old\n", "now\n"] {
        write(&repo.join("README.md"), content);
        scratch.create(&repo);
    }
    let store = scratch.parallel(&repo);
    (repo, store)
}

/// VERIFIES save-prune:the-disk-space-is-free
#[test]
fn save_prune_the_disk_space_is_free_with_a_reflog() {
    let scratch = Scratch::new();
    let settings = "[core]\nlogAllRefUpdates = always\n";
    let (repo, store) = project_with_settings(&scratch, settings);
    assert!(!store.join("logs").exists());
    // A parallel repository can have a reflog from another program.
    let ids = scratch.dated(&repo, &[50, 40, 0]);
    for id in ids.iter().rev() {
        let set = ["update-ref", "--create-reflog", "refs/heads/saves", id];
        scratch.git(&store, &set);
    }
    assert!(read(store.join("logs/refs/heads/saves")).contains(&ids[2]));
    prune(&scratch, 0, &repo, &["--yes", "--keep", "1"]);
    assert!(size(&store) < 1_000_000);
    assert_eq!(scratch.ids(&repo), ids[..1]);
}

/// VERIFIES save-prune:the-disk-space-is-free
#[test]
fn save_prune_the_disk_space_is_free_with_a_large_pack() {
    for in_a_file in [true, false] {
        let scratch = Scratch::new();
        let settings = "[gc]\nbigPackThreshold = 1m\n";
        let settings = if in_a_file { settings } else { "" };
        let (repo, store) = project_with_settings(&scratch, settings);
        scratch.dated(&repo, &[50, 40, 0]);
        scratch.git(&store, &["gc", "-q"]);
        let mut command = scratch.git_save(&repo, &["prune", "--yes", "--keep", "1"]);
        if !in_a_file {
            let name = "gc.bigPackThreshold";
            command.env("GIT_CONFIG_PARAMETERS", format!("'{name}'='1m'"));
            command.env("GIT_CONFIG_COUNT", "1");
            command.env("GIT_CONFIG_KEY_0", name);
            command.env("GIT_CONFIG_VALUE_0", "1m");
        }
        let out = command.output().unwrap();
        assert_eq!(out.status.code(), Some(0), "{out:?}");
        assert!(size(&store) < 1_000_000, "in a file: {in_a_file}");
    }
}

/// VERIFIES save-prune:the-disk-space-is-free
#[test]
fn save_prune_the_disk_space_is_free_in_a_shallow_clone() {
    let scratch = Scratch::new();
    let source = scratch.repo("source");
    scratch.git(&source, &["commit", "-q", "--allow-empty", "-m", "second"]);
    let address = format!("file://{}", source.display());
    scratch.git(
        &scratch.root(),
        &["clone", "-q", "--depth", "1", &address, "thin"],
    );
    let thin = scratch.root().join("thin");
    for content in ["one\n", "two\n", "three\n"] {
        write(&thin.join("README.md"), content);
        scratch.create(&thin);
    }
    let ids = scratch.dated(&thin, &[50, 40, 0]);
    let limit = read(thin.join(".git/shallow"));
    prune(&scratch, 0, &thin, &["--yes", "--keep", "1"]);
    assert_eq!(scratch.ids(&thin), ids[..1]);
    assert_eq!(read(thin.join(".git/shallow")), limit);
    let store = scratch.parallel(&thin);
    assert!(read(store.join("shallow")).contains(limit.trim()));
    scratch.git(&store, &["fsck", "--full"]);

    scratch.git(&thin, &["switch", "-q", "-c", "topic"]);
    scratch.git(&thin, &["commit", "-q", "-a", "-m", "topic"]);
    let id = scratch.create(&thin);
    let back = scratch.repo("back");
    let of = thin.to_str().unwrap();
    scratch.exits(0, &back, &["restore", &id, "--branch", "topic", "--of", of]);
    let [here, there] = [&back, &thin].map(|dir| scratch.git(dir, &["rev-parse", "topic"]));
    assert_eq!(here, there);
}

/// VERIFIES save-prune:a-yes-comes-first
#[test]
fn save_prune_a_yes_comes_first() {
    let scratch = Scratch::new();
    let (repo, ids) = project(&scratch, "foo", &[50, 40, 0]);
    let store = scratch.parallel(&repo);
    let before = size(&store);
    for args in [&["--keep", "1"][..], &["--keep", "1", "--all"]] {
        let error = stderr_of(&prune(&scratch, 2, &repo, args));
        assert!(error.contains("--yes"), "{error}");
    }
    prune(&scratch, 2, &repo, &["--dry-run", "--yes"]);
    let plan = stdout_of(&prune(&scratch, 0, &repo, &["--dry-run", "--keep", "1"]));
    for part in [repo.to_str().unwrap(), "2 saves", "about"] {
        assert!(plan.contains(part), "{part}: {plan}");
    }
    assert_eq!((scratch.ids(&repo), size(&store)), (ids.clone(), before));

    prune(
        &scratch,
        0,
        &scratch.root(),
        &["--all", "--yes", "--keep", "1"],
    );
    assert_eq!(scratch.ids(&repo), ids[..1]);

    // With no save to delete, there is nothing to ask.
    let plan = stdout_of(&prune(&scratch, 0, &repo, &["--keep", "1"]));
    assert!(plan.contains(repo.to_str().unwrap()), "{plan}");
    assert_eq!(scratch.ids(&repo), ids[..1]);
}

/// VERIFIES save-prune:a-gone-project-keeps-its-saves
#[test]
fn save_prune_a_gone_project_keeps_its_saves() {
    let scratch = Scratch::new();
    let (repo, ids) = project(&scratch, "foo", &[50, 5]);
    let store = scratch.parallel(&repo);
    let root = scratch.root();
    std::fs::rename(&repo, root.join("elsewhere")).unwrap();
    let name = repo.to_str().unwrap();
    let gone = |args: &[&str]| {
        let args = [&["--all", "--yes", "--keep", "1"], args].concat();
        stdout_of(&prune(&scratch, 0, &root, &args))
    };
    for args in [&[][..], &["--gone"], &["--no-gone", "--older-than", "0d"]] {
        let out = gone(args);
        assert!(
            out.contains(name) && out.contains("gone"),
            "{args:?}: {out}"
        );
        assert_eq!(ids_of(&scratch, &repo), ids, "{args:?}");
    }
    // One project can protect itself.
    let table = format!("[prune]\ngone = true\n[projects.{name:?}.prune]\ngone = false\n");
    configure(&scratch, &table);
    gone(&["--older-than", "3d"]);
    assert_eq!(ids_of(&scratch, &repo), ids);
    configure(&scratch, "[prune]\ngone = true\nolder_than = \"3d\"\n");
    gone(&[]);
    assert!(!store.exists());
    assert_eq!(ids_of(&scratch, &repo), Vec::<String>::new());
    gone(&[]);

    let help = stdout_of(&prune(&scratch, 0, &root, &["--help"]));
    for word in ["moved", "disk", "gone = false"] {
        assert!(help.contains(word), "{word}: {help}");
    }
}

/// VERIFIES save-prune:a-gone-project-keeps-its-saves
#[test]
fn save_prune_a_gone_project_keeps_its_saves_behind_a_closed_folder() {
    let scratch = Scratch::new();
    let (repo, ids) = project(&scratch, "closed/foo", &[50]);
    let closed = scratch.root().join("closed");
    let mode = |mode| std::fs::set_permissions(&closed, Permissions::from_mode(mode)).unwrap();
    mode(0o000);
    let args = ["--all", "--yes", "--gone", "--older-than", "0d"];
    let out = scratch
        .git_save(&scratch.root(), &[&["prune"], &args[..]].concat())
        .output();
    mode(0o755);
    let out = out.unwrap();
    assert_eq!(out.status.code(), Some(2), "{out:?}");
    assert!(stderr_of(&out).contains(repo.to_str().unwrap()), "{out:?}");
    assert_eq!(scratch.ids(&repo), ids);
}

/// VERIFIES save-prune:a-gone-project-keeps-its-saves
#[test]
fn save_prune_a_gone_project_keeps_its_saves_where_it_comes_back() {
    let scratch = Scratch::new();
    let (repo, ids) = project(&scratch, "foo", &[50]);
    let root = scratch.root();
    let lock = File::open(scratch.parallel(&repo)).unwrap();
    let away = root.join("away");
    std::fs::rename(&repo, &away).unwrap();
    // The plan can read, and the delete waits.
    lock.lock_shared().unwrap();
    let mut pruning = start(&scratch, &root, &["prune", "--all", "--yes", "--gone"]);
    waits(&mut pruning, "prune");
    std::fs::rename(&away, &repo).unwrap();
    lock.unlock().unwrap();
    assert_eq!(ends(pruning).status.code(), Some(0));
    assert_eq!(scratch.ids(&repo), ids);
}

/// VERIFIES save-prune:a-stopped-prune-loses-nothing
#[test]
fn save_prune_a_stopped_prune_loses_nothing_and_leaves_no_rest() {
    let scratch = Scratch::new();
    let root = scratch.root();
    prune(&scratch, 0, &root, &["--all", "--yes"]);
    let (repo, ids) = project(&scratch, "foo", &[50]);
    // The name that a gone project gets before its deletion.
    let rest = scratch.parallel(&repo).with_file_name("bar-0.deleted");
    write(&rest.join("objects/a"), "a");
    prune(&scratch, 0, &root, &["--all", "--dry-run"]);
    assert!(rest.exists());
    prune(&scratch, 0, &root, &["--all", "--yes"]);
    assert!(!rest.exists());
    assert_eq!(scratch.ids(&repo), ids);
}

/// VERIFIES save-prune:the-policy-has-four-levels
#[test]
fn save_prune_the_policy_has_four_levels() {
    let scratch = Scratch::new();
    let days = [50; 12];
    let (foo, _) = project(&scratch, "foo", &days);
    let (bar, _) = project(&scratch, "bar", &days);
    let root = scratch.root();
    let left = |args: &[&str]| {
        prune(&scratch, 0, &root, &[&["--all", "--yes"], args].concat());
        [&foo, &bar].map(|dir| scratch.ids(dir).len())
    };
    let shown = |dir: &Path, key: &str| {
        let mut config = scratch.command(assert_cmd::cargo::cargo_bin!("exobrain"), dir);
        let out = config.args(["config", "--json"]).output().unwrap();
        assert!(out.status.success(), "{out:?}");
        let object: Value = serde_json::from_slice(&out.stdout).unwrap();
        let settings = items(&object["settings"]).to_vec();
        let mut own = settings.into_iter().filter(|value| value["key"] == key);
        let value = own.next().unwrap();
        assert_eq!(own.next(), None, "{key}");
        value
    };
    assert_eq!(shown(&foo, "prune.keep")["level"], "default");
    assert_eq!(left(&[]), [10, 10]);

    let table = format!(
        "[prune]\nkeep = 5\n[projects.{:?}.prune]\nkeep = 4\n",
        foo.display().to_string()
    );
    let file = configure(&scratch, &table);
    for (dir, level, keep, line) in [(&foo, "project", 4, 4), (&bar, "user", 5, 2)] {
        let value = shown(dir, "prune.keep");
        assert_eq!(value["level"], level, "{value}");
        assert_eq!(value["value"], keep, "{value}");
        assert_eq!(value["origin"], file.to_str().unwrap(), "{value}");
        assert_eq!(value["line"], line, "{value}");
        assert_eq!(shown(dir, "prune.older_than")["value"], "30d");
        assert_eq!(shown(dir, "prune.gone")["value"], false);
    }
    assert_eq!(left(&["--older-than", "9w"]), [10, 10]);
    assert_eq!(left(&[]), [4, 5]);
    assert_eq!(left(&["--keep", "1"]), [1, 1]);
}

/// VERIFIES save-prune:the-policy-has-four-levels
#[test]
fn save_prune_the_policy_has_four_levels_and_an_error_deletes_nothing() {
    let scratch = Scratch::new();
    let (repo, ids) = project(&scratch, "foo", &[50, 40, 0]);
    for args in [
        &["--keep", "0"][..],
        &["--keep", "-1"],
        &["--older-than", "30"],
        &["--older-than", "1m"],
        &["--older-than", "99999999999999999999d"],
        &["--gone"],
        &["--all", "--gone", "--no-gone"],
    ] {
        prune(&scratch, 2, &repo, &[&["--yes"], args].concat());
    }
    for (line, content) in [
        (2, "[prune]\nkeep = 0\n"),
        (2, "[prune]\nkeep = \"3\"\n"),
        (2, "[prune]\nolder_than = \"30\"\n"),
        (2, "[prune]\nolder_than = 30\n"),
        (2, "[prune]\nolder-than = \"30d\"\n"),
        (3, "[prune]\n[projects.\"~/foo\".prune]\nkeep = 0\n"),
        (1, "folder = []\n"),
    ] {
        let file = configure(&scratch, content);
        let args = ["--yes", "--keep", "1", "--older-than", "0d"];
        let error = stderr_of(&prune(&scratch, 2, &repo, &args));
        let place = format!("{}:{line}", file.display());
        assert!(error.contains(&place), "{content}: {error}");
    }
    assert_eq!(scratch.ids(&repo), ids);
}

/// VERIFIES save-prune:a-stopped-prune-loses-nothing
#[test]
fn save_prune_a_stopped_prune_loses_nothing() {
    let scratch = Scratch::new();
    let repo = scratch.repo("foo");
    std::fs::write(repo.join("large"), noise(1_000_000)).unwrap();
    scratch.create(&repo);
    std::fs::remove_file(repo.join("large")).unwrap();
    for content in ["one\n", "two\n"] {
        write(&repo.join("README.md"), content);
        scratch.create(&repo);
    }
    let ids = scratch.dated(&repo, &[50, 20, 0]);
    let store = scratch.parallel(&repo);
    let before = size(&store);

    let git = scratch.root().join("path/git");
    let real = support::which("git").unwrap();
    std::fs::remove_file(&git).unwrap();
    write_script(&git, &NO_GC.replace("@GIT@", real.to_str().unwrap()));
    let error = stderr_of(&prune(&scratch, 2, &repo, &["--yes", "--keep", "1"]));
    assert!(error.contains("no gc here"), "{error}");
    std::fs::remove_file(&git).unwrap();
    symlink(real, &git).unwrap();

    assert_eq!(scratch.ids(&repo), ids[..2]);
    assert!(size(&store) + 900_000 > before);
    scratch.exits(0, &repo, &["restore", &ids[1]]);
    assert_eq!(read(repo.join("README.md")), "one\n");
    // No more save goes, so the space gets free without a yes.
    prune(&scratch, 0, &repo, &[]);
    assert!(size(&store) + 900_000 < before);
    assert_eq!(scratch.ids(&repo), ids[..2]);
}

/// VERIFIES save-prune:a-reader-keeps-its-save
#[test]
fn save_prune_a_reader_keeps_its_save() {
    let scratch = Scratch::new();
    let (repo, ids) = project(&scratch, "foo", &[50, 40, 0]);
    let lock = File::open(scratch.parallel(&repo)).unwrap();
    let old = ids[2].as_str();
    let readers = [
        &["list"][..],
        &["view", old],
        &["diff", old],
        &["restore", old, "--dry-run"],
        &["prune", "--dry-run"],
    ];

    lock.lock_shared().unwrap();
    let mut pruning = start(&scratch, &repo, &["prune", "--yes", "--keep", "1"]);
    waits(&mut pruning, "prune");
    for args in readers {
        let out = ends(start(&scratch, &repo, args));
        assert_eq!(out.status.code(), Some(0), "{args:?}: {out:?}");
    }
    assert_eq!(scratch.ids(&repo), ids);
    lock.unlock().unwrap();
    assert_eq!(ends(pruning).status.code(), Some(0));
    assert_eq!(scratch.ids(&repo), ids[..1]);

    lock.lock().unwrap();
    for args in [&["list"][..], &["view", "latest"], &["diff", "latest"]] {
        let mut reading = start(&scratch, &repo, args);
        waits(&mut reading, args[0]);
        lock.unlock().unwrap();
        assert_eq!(ends(reading).status.code(), Some(0), "{args:?}");
        lock.lock().unwrap();
    }
}

/// VERIFIES save-prune:a-reader-keeps-its-save
#[test]
fn save_prune_a_reader_keeps_its_save_or_writes_nothing() {
    let scratch = Scratch::new();
    let (repo, ids) = project(&scratch, "foo", &[50, 40, 0]);
    let store = scratch.parallel(&repo);
    let lock = File::open(&store).unwrap();
    lock.lock().unwrap();
    let mut restoring = start(&scratch, &repo, &["restore", &ids[2], "--json"]);
    waits(&mut restoring, "restore");
    // The cut of a prune, while the restore waits for its turn.
    write(&store.join("shallow"), &format!("{}\n", ids[1]));
    lock.unlock().unwrap();
    let out = ends(restoring);
    assert_eq!(out.status.code(), Some(2), "{out:?}");
    let error: Value = serde_json::from_slice(&out.stderr).unwrap();
    assert_eq!(error["kind"], "NoSuchSave", "{error}");
    assert_eq!(read(repo.join("README.md")), "save 2\n");
}

/// VERIFIES save-prune:a-reader-keeps-its-save
#[test]
fn save_prune_a_reader_keeps_its_save_at_the_same_time() {
    for with_of in [false, true] {
        for round in 0..8 {
            let scratch = Scratch::new();
            let (foo, ids) = project(&scratch, "foo", &[50, 40, 0]);
            let into = if with_of {
                scratch.repo("bar")
            } else {
                foo.clone()
            };
            write(&into.join("README.md"), "now\n");
            let of = ["--of", foo.to_str().unwrap()];
            let mut restore = vec!["restore", ids[2].as_str()];
            if with_of {
                restore.extend(of);
            }
            let calls = [
                start(&scratch, &into, &restore),
                start(&scratch, &foo, &["prune", "--yes", "--keep", "1"]),
            ];
            let [restored, pruned] = calls.map(ends);
            assert_eq!(pruned.status.code(), Some(0), "{round}: {pruned:?}");
            let expected = match restored.status.code() {
                Some(0) => "save 0\n",
                Some(2) => "now\n",
                _ => panic!("{round}: {restored:?}"),
            };
            assert_eq!(read(into.join("README.md")), expected, "{round}");
        }
    }
}

/// VERIFIES save-prune:the-output-names-each-project
#[test]
fn save_prune_the_output_names_each_project() {
    let scratch = Scratch::new();
    let (foo, _) = project(&scratch, "foo", &[50, 40, 0]);
    let (bar, _) = project(&scratch, "bar", &[50, 0]);
    let (broken, ids) = project(&scratch, "broken", &[50, 0]);
    let store = scratch.parallel(&broken);
    std::fs::remove_file(store.join("description")).unwrap();
    let root = scratch.root();
    let args = ["--all", "--yes", "--keep", "1"];
    let plan = prune(
        &scratch,
        2,
        &root,
        &["--all", "--dry-run", "--keep", "1", "--json"],
    );
    let plan: Value = serde_json::from_slice(&plan.stdout).unwrap();
    let out = prune(&scratch, 2, &root, &[&args[..], &["--json"]].concat());
    assert!(out.stderr.is_empty(), "{out:?}");
    let done: Value = serde_json::from_slice(&out.stdout).unwrap();
    for (object, dry_run) in [(&plan, true), (&done, false)] {
        assert_eq!(
            keys(object),
            ["schema_version", "dry_run", "projects"].into()
        );
        assert_eq!(object["dry_run"], dry_run);
        let projects = items(&object["projects"]);
        assert_eq!(projects.len(), 3, "{object}");
        for (dir, deleted) in [(&foo, 2), (&bar, 1)] {
            let of = |entry: &&Value| entry["project"] == dir.to_str().unwrap();
            let entry = projects.iter().find(of).unwrap();
            let documented = [
                "project", "store", "gone", "deleted", "kept", "bytes", "error",
            ];
            assert_eq!(keys(entry), documented.into());
            assert_eq!(entry["store"], scratch.parallel(dir).to_str().unwrap());
            assert_eq!(entry["deleted"], deleted, "{entry}");
            assert_eq!(entry["kept"], 1, "{entry}");
            assert_eq!(
                (&entry["gone"], &entry["error"]),
                (&false.into(), &Value::Null)
            );
        }
        let entry = projects
            .iter()
            .find(|entry| entry["project"].is_null())
            .unwrap();
        assert_eq!(entry["store"], store.to_str().unwrap());
        assert_eq!(
            keys(&entry["error"]),
            ["kind", "message", "where", "why", "next_step"].into()
        );
    }
    assert_eq!([&foo, &bar].map(|dir| scratch.ids(dir).len()), [1, 1]);
    assert_eq!(scratch.ids(&broken), ids);

    // The name of another project is no name of this one.
    write(
        &store.join("description"),
        &format!("{}\n", root.join("no").display()),
    );
    prune(&scratch, 2, &root, &[&args[..], &["--gone"]].concat());
    assert_eq!(scratch.ids(&broken), ids);

    // The next save names the project again.
    write(&broken.join("README.md"), "now\n");
    scratch.create(&broken);
    let text = stdout_of(&prune(&scratch, 0, &root, &args));
    for dir in [&foo, &bar, &broken] {
        let name = dir.to_str().unwrap();
        assert_eq!(
            text.lines().filter(|line| line.contains(name)).count(),
            1,
            "{text}"
        );
    }
}
