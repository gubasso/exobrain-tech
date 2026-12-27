//! `exobrain deny-scan` against scratch git repositories and plain folders. The test names
//! carry the requirement of `_docs/specs/SPEC-deny-scan.md` they verify as a
//! prefix, so each `Verify:` filter selects the whole family.
//!
//! Each word comes from the fixture list, never from this file, so the
//! local twin of the hook passes on this repository.

#![allow(clippy::unwrap_used, reason = "a test aborts on a broken fixture")]

use std::fs::Permissions;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::process::Output;

use assert_cmd::Command;
use tempfile::TempDir;

fn list() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/deny_scan/deny-list.txt")
}

/// Each entry of the fixture list, in order.
fn entries() -> Vec<String> {
    std::fs::read_to_string(list())
        .unwrap()
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(str::to_owned)
        .collect()
}

/// The word that the fixture list holds only in a comment.
fn comment_word() -> String {
    std::fs::read_to_string(list())
        .unwrap()
        .lines()
        .find_map(|l| l.strip_prefix("# comment-word: "))
        .unwrap()
        .to_owned()
}

/// A `git` command that judges the folder it runs in, not the repository
/// of a hook that runs the suite.
fn git(dir: &Path, args: &[&str]) {
    let mut command = std::process::Command::new("git");
    for (name, _) in std::env::vars_os() {
        if name.to_string_lossy().starts_with("GIT_") {
            command.env_remove(name);
        }
    }
    let status = command.arg("-C").arg(dir).args(args).status().unwrap();
    assert!(status.success(), "git {args:?}");
}

/// A scratch repository that tracks each `(path, text)` file.
fn repo(files: &[(&str, &str)]) -> TempDir {
    let dir = TempDir::new().unwrap();
    git(dir.path(), &["init", "-q"]);
    for (path, text) in files {
        let file = dir.path().join(path);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, text).unwrap();
    }
    git(dir.path(), &["add", "-A"]);
    dir
}

/// Run the verb in `dir` with the fixture list and `args`.
fn scan(dir: &Path, args: &[&str]) -> Output {
    Command::cargo_bin("exobrain")
        .unwrap()
        .current_dir(dir)
        .arg("deny-scan")
        .arg("--list")
        .arg(list())
        .args(args)
        .output()
        .unwrap()
}

fn stderr(out: &Output) -> String {
    String::from_utf8(out.stderr.clone()).unwrap()
}

// deny-scan:reads-the-list

#[test]
fn deny_scan_reads_the_list_matches_without_case() {
    let word = entries()[0].to_uppercase();
    let dir = repo(&[("notes.md", &format!("one\nthe {word} line\n"))]);
    let out = scan(dir.path(), &[]);
    assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
    assert_eq!(stderr(&out), format!("notes.md:2: {}\n", entries()[0]));
}

#[test]
fn deny_scan_reads_the_list_matches_a_phrase_inside_a_line() {
    let phrase = &entries()[1];
    let dir = repo(&[("a.txt", &format!("before{phrase}after\n"))]);
    let out = scan(dir.path(), &[]);
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(stderr(&out), format!("a.txt:1: {phrase}\n"));
}

#[test]
fn deny_scan_reads_the_list_skips_comments_and_blank_lines() {
    let dir = repo(&[("a.txt", &format!("{}\n\n# \n", comment_word()))]);
    let out = scan(dir.path(), &[]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert!(out.stderr.is_empty());
}

#[test]
fn deny_scan_reads_the_list_refuses_a_list_with_no_entry() {
    let dir = repo(&[("a.txt", "text\n")]);
    let empty = dir.path().join("empty.txt");
    std::fs::write(&empty, "# only a comment\n\n").unwrap();
    let out = Command::cargo_bin("exobrain")
        .unwrap()
        .current_dir(dir.path())
        .args(["deny-scan", "--list"])
        .arg(&empty)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2));
    assert!(stderr(&out).contains("holds no entry"), "{}", stderr(&out));
}

// deny-scan:scans-the-tracked-files

#[test]
fn deny_scan_scans_the_tracked_files_finds_a_listed_entry() {
    let word = &entries()[0];
    let dir = repo(&[
        ("src/main.rs", &format!("fn main() {{}}\n// {word}\n")),
        ("README.md", "clean\n"),
    ]);
    let out = scan(dir.path(), &[]);
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(stderr(&out), format!("src/main.rs:2: {word}\n"));
    assert!(out.stdout.is_empty());
}

#[test]
fn deny_scan_scans_the_tracked_files_passes_a_clean_tree() {
    let dir = repo(&[("README.md", "clean\n"), ("src/lib.rs", "pub fn f() {}\n")]);
    let out = scan(dir.path(), &[]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert!(out.stdout.is_empty());
    assert!(out.stderr.is_empty());
}

#[test]
fn deny_scan_scans_the_tracked_files_skips_untracked_files() {
    let dir = repo(&[("README.md", "clean\n")]);
    std::fs::write(dir.path().join("loose.txt"), &entries()[0]).unwrap();
    std::fs::write(dir.path().join(".gitignore"), "target/\n").unwrap();
    std::fs::create_dir(dir.path().join("target")).unwrap();
    std::fs::write(dir.path().join("target/out.txt"), &entries()[0]).unwrap();
    for args in [&[][..], &["."], &["target"]] {
        let out = scan(dir.path(), args);
        assert_eq!(out.status.code(), Some(0), "{args:?}: {}", stderr(&out));
        assert!(out.stderr.is_empty(), "{args:?}: {}", stderr(&out));
    }
}

#[test]
fn deny_scan_scans_the_tracked_files_honors_exclude() {
    let word = &entries()[0];
    let dir = repo(&[
        ("_docs/decisions/ADR-x.md", &format!("{word}\n")),
        ("docs/a.md", "clean\n"),
    ]);
    let out = scan(dir.path(), &["--exclude", "_docs/decisions/"]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    // The pathspec reads from the root of the repository, also from a
    // folder below it.
    let out = scan(
        &dir.path().join("docs"),
        &["--exclude", "_docs/decisions/", ".."],
    );
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
}

#[test]
fn deny_scan_scans_the_tracked_files_names_each_path() {
    let word = &entries()[0];
    let other = repo(&[("src/x.rs", &format!("let {word} = 1;\n"))]);
    let here = repo(&[
        ("specs/a.md", &format!("{word}\n")),
        ("sheet.md", &format!("{word}\n")),
        ("outside.md", &format!("{word}\n")),
    ]);
    let far = other.path().to_str().unwrap();
    let out = scan(here.path(), &["specs", "sheet.md", far]);
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(
        stderr(&out),
        format!("specs/a.md:1: {word}\nsheet.md:1: {word}\n{far}/src/x.rs:1: {word}\n")
    );
}

// deny-scan:exit-codes

#[test]
fn deny_scan_exit_codes_on_a_missing_list() {
    let dir = repo(&[("a.txt", "text\n")]);
    let out = Command::cargo_bin("exobrain")
        .unwrap()
        .current_dir(dir.path())
        .args(["deny-scan", "--list", "no-such-list.txt"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2));
    assert!(
        stderr(&out).contains("no-such-list.txt"),
        "{}",
        stderr(&out)
    );
    assert!(out.stdout.is_empty());
}

#[test]
fn deny_scan_exit_codes_outside_a_git_repository_with_no_path() {
    let dir = TempDir::new().unwrap();
    std::fs::write(dir.path().join("a.txt"), &entries()[0]).unwrap();
    let out = scan(dir.path(), &[]);
    assert_eq!(out.status.code(), Some(2));
    assert!(
        stderr(&out).contains("not inside a git work tree"),
        "{}",
        stderr(&out)
    );
}

#[test]
fn deny_scan_exit_codes_on_a_missing_path() {
    let dir = repo(&[("a.txt", "text\n")]);
    let out = scan(dir.path(), &["no-such-folder"]);
    assert_eq!(out.status.code(), Some(2));
    assert!(stderr(&out).contains("no-such-folder"), "{}", stderr(&out));
}

#[test]
fn deny_scan_exit_codes_when_git_does_not_run() {
    let dir = plain(&[("a.txt", "text\n")]);
    let bin = TempDir::new().unwrap();
    let out = scan_with_path(dir.path(), bin.path());
    assert_eq!(out.status.code(), Some(2));
    assert!(
        stderr(&out).starts_with("exobrain: git: "),
        "{}",
        stderr(&out)
    );
}

#[test]
fn deny_scan_exit_codes_when_git_refuses_the_owner() {
    let dir = plain(&[("a.txt", "text\n")]);
    let bin = TempDir::new().unwrap();
    let stub = bin.path().join("git");
    std::fs::write(
        &stub,
        "#!/bin/sh\necho \"fatal: detected dubious ownership in repository at '/x'\" >&2\nexit 128\n",
    )
    .unwrap();
    std::fs::set_permissions(&stub, Permissions::from_mode(0o755)).unwrap();
    let out = scan_with_path(dir.path(), bin.path());
    assert_eq!(out.status.code(), Some(2));
    assert!(
        stderr(&out).contains("dubious ownership"),
        "{}",
        stderr(&out)
    );
}

#[test]
fn deny_scan_exit_codes_on_a_broken_repository() {
    // Git reports each of these as "not a git repository".
    let headless = repo(&[("a.txt", "text\n")]);
    std::fs::remove_file(headless.path().join(".git/HEAD")).unwrap();
    let bare = TempDir::new().unwrap();
    git(bare.path(), &["init", "-q", "--bare"]);
    std::fs::remove_file(bare.path().join("HEAD")).unwrap();
    for dir in [&headless, &bare] {
        let sub = dir.path().join("sub");
        std::fs::create_dir(&sub).unwrap();
        for path in [dir.path(), &sub] {
            let out = scan(path, &["."]);
            assert_eq!(out.status.code(), Some(2), "{}", stderr(&out));
            assert!(stderr(&out).contains("is broken"), "{}", stderr(&out));
        }
    }
}

#[test]
fn deny_scan_exit_codes_on_a_git_folder_with_no_work_tree() {
    let bare = TempDir::new().unwrap();
    git(bare.path(), &["init", "-q", "--bare"]);
    let out = scan(bare.path(), &["."]);
    assert_eq!(out.status.code(), Some(2));
    assert!(
        stderr(&out).contains("not inside a git work tree"),
        "{}",
        stderr(&out)
    );
}

// deny-scan:scans-a-path-outside-git-whole

/// A folder outside every git repository that holds each `(path, text)` file.
fn plain(files: &[(&str, &str)]) -> TempDir {
    let dir = TempDir::new().unwrap();
    for (path, text) in files {
        let file = dir.path().join(path);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, text).unwrap();
    }
    dir
}

/// The report that holds each line.
fn lines(lines: &[&str]) -> String {
    lines.join("\n") + "\n"
}

/// Scan `dir` whole with `bin` as the whole `PATH`.
fn scan_with_path(dir: &Path, bin: &Path) -> Output {
    Command::cargo_bin("exobrain")
        .unwrap()
        .current_dir(dir)
        .env("PATH", bin)
        .arg("deny-scan")
        .arg("--list")
        .arg(list())
        .arg(".")
        .output()
        .unwrap()
}

#[test]
fn deny_scan_scans_a_path_outside_git_whole_reads_each_regular_file() {
    let word = &entries()[0];
    let dir = plain(&[
        ("plan/README.md", &format!("one\n{word}\n")),
        ("plan/.hidden/a.md", &format!("{word}\n")),
        ("plan/build/b.md", &format!("{word}\n")),
        ("plan/binary", &format!("{word}\0\n")),
        ("plan/clean.md", "clean\n"),
    ]);
    let out = scan(dir.path(), &["plan"]);
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(
        stderr(&out),
        lines(&[
            &format!("plan/.hidden/a.md:1: {word}"),
            &format!("plan/README.md:2: {word}"),
            "exobrain deny-scan: skipped plan/binary: it holds a NUL byte",
            &format!("plan/build/b.md:1: {word}"),
        ])
    );
    assert!(out.stdout.is_empty());
}

#[test]
fn deny_scan_scans_a_path_outside_git_whole_passes_a_clean_folder() {
    let dir = plain(&[("plan/README.md", "clean\n")]);
    let out = scan(dir.path(), &["plan"]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert!(out.stderr.is_empty(), "{}", stderr(&out));
}

#[test]
fn deny_scan_scans_a_path_outside_git_whole_reads_a_named_file() {
    let word = &entries()[0];
    let dir = plain(&[("a.md", &format!("{word}\n")), ("b.md", word)]);
    let out = scan(dir.path(), &["a.md"]);
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(stderr(&out), format!("a.md:1: {word}\n"));
}

#[test]
fn deny_scan_scans_a_path_outside_git_whole_ignores_exclude() {
    let word = &entries()[0];
    let dir = plain(&[("plan/a.md", &format!("{word}\n"))]);
    let out = scan(dir.path(), &["--exclude", "a.md", "plan"]);
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(stderr(&out), format!("plan/a.md:1: {word}\n"));
}

#[test]
fn deny_scan_scans_a_path_outside_git_whole_names_a_skipped_symlink() {
    let word = &entries()[0];
    let dir = plain(&[("far/a.md", &format!("{word}\n")), ("plan/b.md", "clean\n")]);
    symlink("../far", dir.path().join("plan/folder")).unwrap();
    symlink("../far/a.md", dir.path().join("plan/file.md")).unwrap();
    symlink("nowhere", dir.path().join("plan/gone")).unwrap();
    let out = scan(dir.path(), &["plan"]);
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(
        stderr(&out),
        lines(&[
            "exobrain deny-scan: skipped plan/file.md: a symbolic link",
            "exobrain deny-scan: skipped plan/folder: a symbolic link",
            "exobrain deny-scan: skipped plan/gone: a symbolic link",
        ])
    );
}

#[test]
fn deny_scan_scans_a_path_outside_git_whole_follows_a_named_symlink() {
    let word = &entries()[0];
    let dir = plain(&[("far/a.md", &format!("{word}\n"))]);
    symlink("far", dir.path().join("folder")).unwrap();
    symlink("far/a.md", dir.path().join("file.md")).unwrap();
    let out = scan(dir.path(), &["folder", "file.md"]);
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(
        stderr(&out),
        format!("folder/a.md:1: {word}\nfile.md:1: {word}\n")
    );
    // A link into a repository keeps the rule of the repository.
    let tracked = repo(&[("a.md", "clean\n")]);
    std::fs::write(tracked.path().join("loose.md"), word).unwrap();
    symlink(tracked.path(), dir.path().join("linked")).unwrap();
    let out = scan(dir.path(), &["linked"]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
}

#[test]
fn deny_scan_scans_a_path_outside_git_whole_fails_on_an_unreadable_entry() {
    for name in ["plan/closed.md", "plan/closed"] {
        let dir = plain(&[("plan/a.md", "clean\n"), ("plan/closed/b.md", "clean\n")]);
        let path = dir.path().join(name);
        if !path.exists() {
            std::fs::write(&path, "clean\n").unwrap();
        }
        std::fs::set_permissions(&path, Permissions::from_mode(0o000)).unwrap();
        // The superuser reads every file, so the case proves nothing there.
        let readable = std::fs::File::open(&path).is_ok();
        let out = scan(dir.path(), &["plan"]);
        std::fs::set_permissions(&path, Permissions::from_mode(0o755)).unwrap();
        if readable {
            continue;
        }
        assert_eq!(out.status.code(), Some(2), "{name}: {}", stderr(&out));
        assert!(stderr(&out).contains(name), "{}", stderr(&out));
    }
}

#[test]
fn deny_scan_scans_a_path_outside_git_whole_says_that_a_folder_is_empty() {
    let dir = TempDir::new().unwrap();
    std::fs::create_dir_all(dir.path().join("plan/sub")).unwrap();
    let out = scan(dir.path(), &["plan"]);
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(
        stderr(&out),
        "exobrain deny-scan: plan holds no file to scan\n"
    );
}

#[test]
fn deny_scan_scans_a_path_outside_git_whole_reads_the_tracked_files_of_a_nested_repository() {
    let word = &entries()[0];
    let dir = plain(&[
        ("ws/a.md", "clean\n"),
        ("ws/new/kept.md", &format!("{word}\n")),
    ]);
    let nested = dir.path().join("ws/new");
    git(&nested, &["init", "-q"]);
    git(&nested, &["add", "-A"]);
    std::fs::write(nested.join("loose.md"), word).unwrap();
    let out = scan(dir.path(), &["ws"]);
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(
        stderr(&out),
        lines(&[
            "exobrain deny-scan: skipped ws/new: the files that its git repository does not track",
            &format!("ws/new/kept.md:1: {word}"),
        ])
    );
    std::fs::remove_file(nested.join(".git/HEAD")).unwrap();
    let out = scan(dir.path(), &["ws"]);
    assert_eq!(out.status.code(), Some(2));
    assert!(stderr(&out).contains("is broken"), "{}", stderr(&out));
}
