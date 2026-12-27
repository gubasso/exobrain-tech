//! `exobrain deny-scan` against scratch git repositories. The test names
//! carry the requirement of `_docs/specs/SPEC-deny-scan.md` they verify as a
//! prefix, so each `Verify:` filter selects the whole family.
//!
//! Each word comes from the fixture list, never from this file, so the
//! local twin of the hook passes on this repository.

#![allow(clippy::unwrap_used, reason = "a test aborts on a broken fixture")]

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
    let out = scan(dir.path(), &[]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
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
fn deny_scan_exit_codes_outside_a_git_repository() {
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
