//! `exobrain deny-scan` against scratch git repositories and plain folders. The test names
//! carry the requirement of `_docs/specs/SPEC-deny-scan.md` they verify as a
//! prefix, so each `Verify:` filter selects the whole family.
//!
//! Each word of the fixture list comes from that list, never from this file,
//! so the local twin of the hook passes on this repository. A test of the
//! whole-word form or of an exception writes its own list.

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
/// of a hook that runs the suite, and that reads no home.
fn git(dir: &Path, args: &[&str]) {
    let status = std::process::Command::new("git")
        .env_clear()
        .env("PATH", std::env::var_os("PATH").unwrap())
        .arg("-C")
        .arg(dir)
        .args(args)
        .status()
        .unwrap();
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

/// An `exobrain` command in `dir` that has no home.
fn exobrain(dir: &Path) -> Command {
    let mut command = Command::cargo_bin("exobrain").unwrap();
    command
        .env_clear()
        .env("PATH", std::env::var_os("PATH").unwrap())
        .current_dir(dir);
    command
}

/// Run the verb in `dir` with the fixture list and `args`.
fn scan(dir: &Path, args: &[&str]) -> Output {
    exobrain(dir)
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

fn stdout(out: &Output) -> String {
    String::from_utf8(out.stdout.clone()).unwrap()
}

/// Assert that the scan printed exactly `matches` on stdout and exactly
/// `notes` on stderr, one line each.
fn assert_channels(out: &Output, matches: &[&str], notes: &[&str]) {
    assert_eq!(stdout(out).lines().collect::<Vec<_>>(), matches, "stdout");
    assert_eq!(stderr(out).lines().collect::<Vec<_>>(), notes, "stderr");
}

// deny-scan:reads-the-list

#[test]
fn deny_scan_reads_the_list_matches_without_case() {
    let word = entries()[0].to_uppercase();
    let dir = repo(&[("notes.md", &format!("one\nthe {word} line\n"))]);
    let out = scan(dir.path(), &[]);
    assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
    assert_channels(&out, &[&format!("notes.md:2: {}", entries()[0])], &[]);
}

/// The lowercase of a last sigma is another letter than that of any other one.
#[test]
fn deny_scan_reads_the_list_matches_a_greek_word_inside_a_longer_one() {
    assert_report(
        "ΟΔΟΣ\n",
        "ΟΔΟΣΑ\nοδος\nοδοσα\n",
        &["1: ΟΔΟΣ", "2: ΟΔΟΣ", "3: ΟΔΟΣ"],
    );
}

#[test]
fn deny_scan_reads_the_list_matches_a_phrase_inside_a_line() {
    let phrase = &entries()[1];
    let dir = repo(&[("a.txt", &format!("before{phrase}after\n"))]);
    let out = scan(dir.path(), &[]);
    assert_eq!(out.status.code(), Some(1));
    assert_channels(&out, &[&format!("a.txt:1: {phrase}")], &[]);
}

#[test]
fn deny_scan_reads_the_list_skips_comments_and_blank_lines() {
    let dir = repo(&[("a.txt", &format!("{}\n\n# \n", comment_word()))]);
    let out = scan(dir.path(), &[]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert_channels(&out, &[], &[]);
}

#[test]
fn deny_scan_reads_the_list_refuses_a_list_with_no_entry() {
    let dir = repo(&[("a.txt", "text\n")]);
    let empty = dir.path().join("empty.txt");
    std::fs::write(&empty, "# only a comment\n\n").unwrap();
    let out = exobrain(dir.path())
        .args(["deny-scan", "--list"])
        .arg(&empty)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2));
    assert!(stderr(&out).contains("holds no entry"), "{}", stderr(&out));
}

/// Scan one tracked file `a.txt` that holds `text` with a list that holds
/// `list`, which lies outside the repository.
fn scan_text(list: &str, text: &str) -> Output {
    let dir = repo(&[("a.txt", text)]);
    let lists = plain(&[("list.txt", list)]);
    exobrain(dir.path())
        .args(["deny-scan", "--list"])
        .arg(lists.path().join("list.txt"))
        .output()
        .unwrap()
}

/// Assert that the scan of `text` with `list` reports `report` and nothing
/// else. Each item of `report` is `<line>: <entry>`.
fn assert_report(list: &str, text: &str, report: &[&str]) {
    let out = scan_text(list, text);
    let want: Vec<String> = report.iter().map(|r| format!("a.txt:{r}")).collect();
    let got = stdout(&out);
    let got: Vec<&str> = got.lines().collect();
    assert_eq!(got, want, "list {list:?}, text {text:?}");
    assert_eq!(stderr(&out), "", "list {list:?}, text {text:?}");
    let code = i32::from(!report.is_empty());
    assert_eq!(
        out.status.code(),
        Some(code),
        "list {list:?}, text {text:?}"
    );
}

#[test]
fn deny_scan_reads_the_list_matches_a_whole_word() {
    for text in [
        "aim",
        "Aim.",
        "AIM_NAME",
        "my_aim",
        "aim-launch",
        "(aim)",
        "an aim here",
        // One occurrence inside a longer word does not hide a whole one.
        "claim aim",
        "aim claim",
        "aimaim aim",
    ] {
        assert_report("word:aim\n", text, &["1: word:aim"]);
    }
    for text in ["claim", "aiming", "aim2", "2aim", "aimList", "aimaim"] {
        assert_report("word:aim\n", text, &[]);
    }
}

#[test]
fn deny_scan_reads_the_list_reads_the_prefix_without_case() {
    for entry in ["Word:aim", "WORD:Aim"] {
        assert_report(entry, "claim\naim\n", &[&format!("2: {entry}")]);
    }
}

#[test]
fn deny_scan_reads_the_list_reads_a_non_ascii_neighbor() {
    for text in ["éaim", "aimé", "aimß", "目aim", "aim٣"] {
        assert_report("word:aim\n", text, &[]);
    }
    for text in ["«aim»", "aim—", "→aim", "é aim é"] {
        assert_report("word:aim\n", text, &["1: word:aim"]);
    }
    assert_report("word:ÉTÉ\n", "été\nétés\n", &["1: word:ÉTÉ"]);
}

#[test]
fn deny_scan_reads_the_list_trims_a_whole_word_phrase() {
    let list = "  word:  Aim Launch  \n";
    let text = "the aim launch.\nclaim launch\naim launcher\n";
    assert_report(list, text, &["1: word:  Aim Launch"]);
}

#[test]
fn deny_scan_reads_the_list_keeps_a_plain_and_a_whole_word_entry() {
    assert_report(
        "aim\nword:aim\nword: AIM\n",
        "claim\naim\n",
        &["1: aim", "2: aim", "2: word:aim"],
    );
}

#[test]
fn deny_scan_reads_the_list_matches_overlapping_entries() {
    assert_report(
        "word:aim\nword:aim launch\nword:launch\nword:im\nunch\n",
        "aim launch\naim launches\n",
        &[
            "1: word:aim",
            "1: word:aim launch",
            "1: word:launch",
            "1: unch",
            "2: word:aim",
            "2: unch",
        ],
    );
    // The first occurrence overlaps the only whole one.
    assert_report("word:a-a\n", "1a-a-a\n", &["1: word:a-a"]);
}

// deny-scan:allows-an-exact-name

#[test]
fn deny_scan_allows_an_exact_name_and_counts_each_other_match() {
    let list = "original\nallow:SSH_ORIGINAL_COMMAND\n";
    for text in [
        "SSH_ORIGINAL_COMMAND",
        "ssh_original_command",
        "env $SSH_ORIGINAL_COMMAND.",
        "SSH_ORIGINAL_COMMAND SSH_ORIGINAL_COMMAND",
    ] {
        assert_report(list, text, &[]);
    }
    for text in [
        "SSH_ORIGINAL_COMMAND  # the original way",
        "the original SSH_ORIGINAL_COMMAND",
        "SSH_ORIGINAL",
        "SSH_ORIGINAL COMMAND",
    ] {
        assert_report(list, text, &["1: original"]);
    }
}

#[test]
fn deny_scan_allows_an_exact_name_reads_the_line_of_the_list() {
    for line in [
        "allow:the original recipe",
        "ALLOW:The Original Recipe",
        "  Allow:   the original recipe  ",
    ] {
        // The place of the exception in the list does not matter.
        for list in [format!("{line}\noriginal"), format!("original\n{line}")] {
            let text = "The original recipe\nan original recipe\n";
            assert_report(&list, text, &["2: original"]);
        }
    }
    // The text after the first prefix is fixed, another prefix included.
    assert_report("aim\nallow:word:aim\n", "word:aim\naim\n", &["2: aim"]);
    assert_report(
        "word:allow:aim\n",
        "allow:aim\naim\n",
        &["1: word:allow:aim"],
    );
}

#[test]
fn deny_scan_allows_an_exact_name_only_between_boundaries() {
    let list = "legacy\nallow:legacy_tiocsti\n";
    for text in [
        "dev.tty.legacy_tiocsti",
        "my_legacy_tiocsti_x",
        "a-legacy_tiocsti-b",
        "(legacy_tiocsti)",
    ] {
        assert_report(list, text, &[]);
    }
    for text in [
        "my2legacy_tiocsti",
        "mylegacy_tiocsti",
        "legacy_tiocsti2",
        "legacy_tiocstis",
        "élegacy_tiocsti",
    ] {
        assert_report(list, text, &["1: legacy"]);
    }
}

#[test]
fn deny_scan_allows_an_exact_name_counts_a_match_partly_inside() {
    let list = "legacy tool\nallow:my_legacy\n";
    assert_report(list, "my_legacy tool\nmy_legacy\n", &["1: legacy tool"]);
    // The exception lies inside the match.
    assert_report(
        "the original way\nallow:original\n",
        "the original way\n",
        &["1: the original way"],
    );
}

#[test]
fn deny_scan_allows_an_exact_name_for_a_whole_word_entry() {
    let list = "word:aim\nallow:aim_high\nallow:claim aims\n";
    assert_report(
        list,
        "AIM_HIGH\nclaim aims\naim_higher\naim_high aim\n",
        &["3: word:aim", "4: word:aim"],
    );
}

#[test]
fn deny_scan_allows_an_exact_name_with_overlapping_exceptions() {
    // Each occurrence judges alone: no two of them join to cover a match.
    let list = "b_c\nc\nallow:a_b\nallow:c_d\n";
    assert_report(list, "a_b_c_d\n", &["1: b_c"]);
    let list = "b\nb_c\na_b_c\nallow:a_b\nallow:b_c\n";
    assert_report(list, "a_b_c\n", &["1: a_b_c"]);
    // One exception inside another, and an occurrence that overlaps itself.
    assert_report("b\nc\nallow:b\nallow:b_c\n", "b_c\nb c\n", &["2: c"]);
    assert_report("b_a\nallow:a_b_a\n", "a_b_a_b_a\n", &[]);
}

#[test]
fn deny_scan_allows_an_exact_name_with_the_text_of_an_entry() {
    // The exception takes the whole word and leaves the longer words.
    assert_report("aim\nallow:aim\n", "aim\nclaim\n", &["2: aim"]);
    assert_report("word:aim\nallow:AIM\n", "aim\nclaim\n", &[]);
}

#[test]
fn deny_scan_allows_an_exact_name_with_a_longer_lowercase_form() {
    // The lowercase form of İ is one byte longer, and of ẞ one byte shorter.
    let list = "original\nallow:İẞİ_Original_İ\n";
    let text = "İİ İẞİ_ORIGINAL_İ ẞ\nİİ İẞİ_original_İ original\nİẞ_original_İ\n";
    assert_report(list, text, &["2: original", "3: original"]);
}

#[test]
fn deny_scan_allows_an_exact_name_in_silence() {
    // An exception that matches nothing prints nothing.
    assert_report("aim\nallow:no such name\n", "clean\n", &[]);
    assert_report("aim\nallow:no such name\n", "aim\n", &["1: aim"]);
}

#[test]
fn deny_scan_allows_an_exact_name_but_is_no_entry() {
    let out = scan_text("# names\nallow:aim_high\n", "aim_high\n");
    assert_eq!(out.status.code(), Some(2), "{}", stderr(&out));
    assert!(
        stderr(&out).ends_with("list.txt holds no entry\n"),
        "{}",
        stderr(&out)
    );
    assert!(out.stdout.is_empty());
}

#[test]
fn deny_scan_allows_an_exact_name_and_keeps_each_line_about_a_source() {
    let list = "legacy\noriginal\nallow:SSH_ORIGINAL_COMMAND\n\
                allow:dev.tty.legacy_tiocsti\nallow:legacyPackages\n";
    for (entry, text) in [
        ("legacy", "keeps legacy behavior"),
        ("legacy", "fn legacy_parser(input: &str)"),
        ("original", "let originalOutput = run();"),
        ("legacy", "struct LegacyStore;"),
        ("original", "const ORIGINAL_FORMAT: &str"),
        ("original", "Originally, the list was sorted"),
        ("legacy", "the old (legacy) file"),
        ("original", "fn test_matches_original() {"),
        ("legacy", "mod legacy;"),
        ("original", "as in the original"),
    ] {
        assert_report(list, text, &[&format!("1: {entry}")]);
    }
    for name in [
        "env SSH_ORIGINAL_COMMAND",
        "sysctl dev.tty.legacy_tiocsti",
        "nixpkgs.legacyPackages.x86_64-linux",
    ] {
        assert_report(list, name, &[]);
    }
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
    assert_channels(&out, &[&format!("src/main.rs:2: {word}")], &[]);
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
    for args in [&[][..], &["."]] {
        let out = scan(dir.path(), args);
        assert_eq!(out.status.code(), Some(0), "{args:?}: {}", stderr(&out));
        assert_channels(&out, &[], &[]);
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
    assert_channels(
        &out,
        &[
            &format!("specs/a.md:1: {word}"),
            &format!("sheet.md:1: {word}"),
            &format!("{far}/src/x.rs:1: {word}"),
        ],
        &[],
    );
}

// deny-scan:scans-a-named-file

/// Assert that the scan of `args` in `dir` prints exactly `matches` on
/// stdout and exactly `notes` on stderr, and exits 1 only with a match.
fn assert_scan(dir: &Path, args: &[&str], matches: &[&str], notes: &[&str]) {
    let out = scan(dir, args);
    assert_channels(&out, matches, notes);
    let code = i32::from(!matches.is_empty());
    assert_eq!(out.status.code(), Some(code), "{args:?}: {}", stderr(&out));
}

/// A repository that tracks `kept.md` and `.gitignore`, and holds the
/// untracked `loose.md` and the ignored `out/built.md`, which hold an entry.
fn loose_repo() -> TempDir {
    let word = &entries()[0];
    let dir = repo(&[("kept.md", "clean\n"), (".gitignore", "out/\n")]);
    std::fs::create_dir(dir.path().join("out")).unwrap();
    for file in ["loose.md", "out/built.md"] {
        std::fs::write(dir.path().join(file), format!("{word}\n")).unwrap();
    }
    dir
}

#[test]
fn deny_scan_scans_a_named_file_that_git_does_not_track() {
    let word = &entries()[0];
    let dir = loose_repo();
    // A name that git would read as a pattern or as pathspec magic.
    std::fs::write(dir.path().join("a[1]*.md"), format!("{word}\n")).unwrap();
    std::fs::write(dir.path().join(":b.md"), format!("{word}\n")).unwrap();
    for file in ["loose.md", "out/built.md", "a[1]*.md", ":b.md"] {
        assert_scan(dir.path(), &[file], &[&format!("{file}:1: {word}")], &[]);
    }
    let far = dir.path().join("loose.md");
    let far = far.to_str().unwrap();
    let here = TempDir::new().unwrap();
    assert_scan(here.path(), &[far], &[&format!("{far}:1: {word}")], &[]);
}

#[test]
fn deny_scan_scans_a_named_file_unless_an_exclude_matches_it() {
    let word = &entries()[0];
    let dir = loose_repo();
    for (file, exclude) in [
        ("loose.md", "loose.md"),
        ("kept.md", "*.md"),
        ("out/built.md", "out/"),
    ] {
        let line = format!("exobrain deny-scan: skipped {file}: an --exclude matches it");
        assert_scan(dir.path(), &["--exclude", exclude, file], &[], &[&line]);
    }
    assert_scan(
        dir.path(),
        &["--exclude", "kept.md", "loose.md"],
        &[&format!("loose.md:1: {word}")],
        &[],
    );
    // The pathspec reads from the root of the repository.
    assert_scan(
        &dir.path().join("out"),
        &["--exclude", "built.md", "built.md"],
        &[&format!("built.md:1: {word}")],
        &[],
    );
}

#[test]
fn deny_scan_scans_a_named_file_through_a_symlink() {
    let word = &entries()[0];
    let far = plain(&[("far.md", &format!("{word}\n"))]);
    let dir = loose_repo();
    let root = dir.path();
    symlink("loose.md", root.join("tracked")).unwrap();
    git(root, &["add", "tracked"]);
    symlink("loose.md", root.join("untracked")).unwrap();
    symlink(far.path().join("far.md"), root.join("outside")).unwrap();
    for link in ["tracked", "untracked", "outside"] {
        assert_scan(root, &[link], &[&format!("{link}:1: {word}")], &[]);
    }
    symlink("nowhere", root.join("broken")).unwrap();
    for add in [false, true] {
        if add {
            git(root, &["add", "broken"]);
        }
        let out = scan(root, &["broken"]);
        assert_eq!(out.status.code(), Some(2), "{}", stderr(&out));
        assert!(stderr(&out).contains("path broken: "), "{}", stderr(&out));
    }
}

#[test]
fn deny_scan_scans_a_named_file_once_beside_its_folder() {
    let word = &entries()[0];
    let dir = repo(&[("a.md", &format!("{word}\n")), ("binary", "\0")]);
    let hit = format!("a.md:1: {word}");
    let skip = "exobrain deny-scan: skipped binary: it holds a NUL byte";
    assert_scan(dir.path(), &[".", "a.md", "./a.md"], &[&hit], &[]);
    assert_scan(dir.path(), &[".", "binary"], &[&hit], &[skip]);
}

// deny-scan:names-a-path-with-nothing-to-read

#[test]
fn deny_scan_names_a_path_with_nothing_to_read_for_a_file() {
    let word = &entries()[0];
    let dir = repo(&[("tracked", &format!("{word}\0\n"))]);
    std::fs::write(dir.path().join("untracked"), format!("{word}\0\n")).unwrap();
    let _socket = std::os::unix::net::UnixListener::bind(dir.path().join("socket")).unwrap();
    for (file, reason) in [
        ("tracked", "it holds a NUL byte"),
        ("untracked", "it holds a NUL byte"),
        ("socket", "not a regular file"),
    ] {
        let line = format!("exobrain deny-scan: skipped {file}: {reason}");
        assert_scan(dir.path(), &[file], &[], &[&line]);
    }
}

#[test]
fn deny_scan_names_a_path_with_nothing_to_read_for_a_folder() {
    let word = &entries()[0];
    let dir = repo(&[
        ("specs/a.md", &format!("{word}\n")),
        ("odd/binary", "\0"),
        ("odd/gone.md", "clean\n"),
        ("mixed/binary", "\0"),
        ("mixed/a.md", "clean\n"),
    ]);
    let root = dir.path();
    symlink("../specs/a.md", root.join("odd/link")).unwrap();
    git(root, &["add", "odd/link"]);
    std::fs::remove_file(root.join("odd/gone.md")).unwrap();
    std::fs::create_dir(root.join("empty")).unwrap();
    std::fs::create_dir(root.join("loose")).unwrap();
    std::fs::write(root.join("loose/a.md"), word).unwrap();
    symlink("loose", root.join("link")).unwrap();
    for folder in ["empty", "loose", "link"] {
        let line = format!("exobrain deny-scan: skipped {folder}: git tracks no file under it");
        assert_scan(root, &[folder], &[], &[&line]);
        assert_scan(root, &["--exclude", "specs/", folder], &[], &[&line]);
    }
    assert_scan(
        root,
        &["--exclude", "specs/", "specs"],
        &[],
        &[
            "exobrain deny-scan: skipped specs: an --exclude matches each file that git tracks under it",
        ],
    );
    assert_scan(
        root,
        &["odd"],
        &[],
        &[
            "exobrain deny-scan: skipped odd: each file that git tracks under it is deleted, is not a regular file, or holds a NUL byte",
        ],
    );
    // A folder with one file that the scan reads prints no line, also when
    // another path of the call read that file first.
    assert_scan(root, &["mixed", "mixed"], &[], &[]);
}

#[test]
fn deny_scan_names_a_path_with_nothing_to_read_for_a_call_with_no_path() {
    let dir = repo(&[]);
    std::fs::write(dir.path().join("loose.md"), &entries()[0]).unwrap();
    assert_scan(
        dir.path(),
        &[],
        &[],
        &["exobrain deny-scan: skipped .: git tracks no file under it"],
    );
}

// deny-scan:exit-codes

#[test]
fn deny_scan_exit_codes_on_a_deleted_tracked_file() {
    let dir = repo(&[("a.txt", "text\n")]);
    std::fs::remove_file(dir.path().join("a.txt")).unwrap();
    let out = scan(dir.path(), &["a.txt"]);
    assert_eq!(out.status.code(), Some(2));
    assert!(stderr(&out).contains("path a.txt: "), "{}", stderr(&out));
}

#[test]
fn deny_scan_exit_codes_on_a_prefix_with_no_text() {
    for line in [
        "word:",
        "  word:  ",
        "Word:",
        "allow:",
        "  allow:  ",
        "ALLOW:",
    ] {
        let out = scan_text(&format!("# names\n\naim\n{line}\n"), "clean\n");
        assert_eq!(out.status.code(), Some(2), "{}", stderr(&out));
        let want = format!("list.txt: line 4: `{}` has no text after it\n", line.trim());
        assert!(stderr(&out).ends_with(&want), "{}", stderr(&out));
        assert!(out.stdout.is_empty());
    }
}

#[test]
fn deny_scan_exit_codes_on_a_missing_list() {
    let dir = repo(&[("a.txt", "text\n")]);
    let out = exobrain(dir.path())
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

/// Scan `dir` whole with `bin` as the whole `PATH`.
fn scan_with_path(dir: &Path, bin: &Path) -> Output {
    exobrain(dir)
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
    assert_channels(
        &out,
        &[
            &format!("plan/.hidden/a.md:1: {word}"),
            &format!("plan/README.md:2: {word}"),
            &format!("plan/build/b.md:1: {word}"),
        ],
        &["exobrain deny-scan: skipped plan/binary: it holds a NUL byte"],
    );
}

#[test]
fn deny_scan_scans_a_path_outside_git_whole_passes_a_clean_folder() {
    let dir = plain(&[("plan/README.md", "clean\n")]);
    let out = scan(dir.path(), &["plan"]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert_channels(&out, &[], &[]);
}

#[test]
fn deny_scan_scans_a_path_outside_git_whole_reads_a_named_file() {
    let word = &entries()[0];
    let dir = plain(&[("a.md", &format!("{word}\n")), ("b.md", word)]);
    let out = scan(dir.path(), &["a.md"]);
    assert_eq!(out.status.code(), Some(1));
    assert_channels(&out, &[&format!("a.md:1: {word}")], &[]);
}

#[test]
fn deny_scan_scans_a_path_outside_git_whole_ignores_exclude() {
    let word = &entries()[0];
    let dir = plain(&[("plan/a.md", &format!("{word}\n"))]);
    let out = scan(dir.path(), &["--exclude", "a.md", "plan"]);
    assert_eq!(out.status.code(), Some(1));
    assert_channels(&out, &[&format!("plan/a.md:1: {word}")], &[]);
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
    assert_channels(
        &out,
        &[],
        &[
            "exobrain deny-scan: skipped plan/file.md: a symbolic link",
            "exobrain deny-scan: skipped plan/folder: a symbolic link",
            "exobrain deny-scan: skipped plan/gone: a symbolic link",
        ],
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
    assert_channels(
        &out,
        &[
            &format!("folder/a.md:1: {word}"),
            &format!("file.md:1: {word}"),
        ],
        &[],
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
    assert_channels(
        &out,
        &[],
        &["exobrain deny-scan: plan holds no file to scan"],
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
    assert_channels(
        &out,
        &[&format!("ws/new/kept.md:1: {word}")],
        &["exobrain deny-scan: skipped ws/new: the files that its git repository does not track"],
    );
    std::fs::remove_file(nested.join(".git/HEAD")).unwrap();
    let out = scan(dir.path(), &["ws"]);
    assert_eq!(out.status.code(), Some(2));
    assert!(stderr(&out).contains("is broken"), "{}", stderr(&out));
}
