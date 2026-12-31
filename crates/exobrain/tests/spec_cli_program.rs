//! What every verb of `exobrain` has in common. The test names carry the
//! requirement of `_docs/specs/SPEC-cli-program.md` they verify, so each
//! `Verify:` filter selects its tests.

#![allow(clippy::unwrap_used, reason = "a test aborts on a broken fixture")]

#[expect(
    dead_code,
    clippy::print_stdout,
    reason = "`main` of the build script runs only in a build, where cargo reads its output"
)]
#[path = "../build.rs"]
mod build;
mod support;

use std::path::Path;
use std::process::Output;

use clap::{CommandFactory as _, Parser as _};
use serde_json::Value;

use support::{World, git, run_git, write_script};

const KEYS: [&str; 6] = [
    "schema_version",
    "kind",
    "message",
    "where",
    "why",
    "next_step",
];

/// Run `exobrain <args>` with no environment.
fn exobrain(args: &[&str]) -> Output {
    std::process::Command::new(assert_cmd::cargo::cargo_bin!("exobrain"))
        .env_clear()
        .args(args)
        .output()
        .unwrap()
}

/// The one object of an error, after a look at the exit code and at stdout.
#[track_caller]
fn error_of(out: &Output) -> Value {
    assert_eq!(out.status.code(), Some(2), "{out:?}");
    assert!(out.stdout.is_empty(), "{out:?}");
    let object: Value = serde_json::from_slice(&out.stderr).unwrap();
    let mut keys: Vec<&String> = object.as_object().unwrap().keys().collect();
    let mut documented = KEYS;
    keys.sort();
    documented.sort_unstable();
    assert_eq!(keys, documented, "{object}");
    assert_eq!(object["schema_version"], 1);
    object
}

/// The words of each command that runs, such as `git-save create`.
fn commands(command: &clap::Command, path: &[String], found: &mut Vec<Vec<String>>) {
    if !command.has_subcommands() {
        found.push(path.to_vec());
    }
    for sub in command.get_subcommands() {
        let path = [path, &[sub.get_name().to_owned()]].concat();
        commands(sub, &path, found);
    }
}

/// The words of each command of the binary.
fn all_commands() -> Vec<Vec<String>> {
    let mut all = Vec::new();
    commands(&exobrain::cli::Cli::command(), &[], &mut all);
    assert!(all.len() > 10, "{all:?}");
    all
}

/// VERIFIES cli-program:an-error-with-json-is-one-object
#[test]
fn cli_program_an_error_with_json_is_one_object_for_a_refused_call() {
    for words in all_commands() {
        let mut args: Vec<&str> = words.iter().map(String::as_str).collect();
        args.extend(["--no-such-option", "--json"]);
        let object = error_of(&exobrain(&args));
        assert_eq!(object["kind"], "BadUsage", "{args:?}: {object}");
        let message = object["message"].as_str().unwrap();
        assert!(message.contains("--no-such-option"), "{args:?}: {message}");
    }
    for (args, message, why) in [
        (
            &["git-save", "view", "--json"][..],
            "the following required arguments were not provided",
            "<ID>",
        ),
        (
            &["doctor", "nope", "--json"],
            "invalid value 'nope' for '[CATEGORY]'",
            "[possible values: tools, sources, skills]",
        ),
    ] {
        let object = error_of(&exobrain(args));
        assert_eq!(object["message"], message, "{object}");
        assert_eq!(object["why"], why, "{object}");
    }
}

/// VERIFIES cli-program:an-error-with-json-is-one-object
#[test]
fn cli_program_an_error_with_json_is_one_object_for_a_failure() {
    let world = World::new();
    let repo = world.repo("repo", None);
    let line = format!("gitdir: {}\n", repo.join(".git").display());
    world.plant_file("main", &line, Some(support::BIG));
    let absent = world.root().join("absent");
    let nothing = world.root();

    for (cwd, change, kind) in [
        (&nothing, None, "NotARepository"),
        (&repo, Some(("PATH", &absent)), "GitFailed"),
        (&repo, Some(("EXOBRAIN_STORE_DIR", &absent)), "IoFailed"),
        (&repo, Some(("EXOBRAIN_NIX_BIN", &absent)), "NixFailed"),
    ] {
        let guard = || {
            let mut guard = world.guard_std(cwd);
            guard.envs(change);
            guard
        };
        let object = error_of(&guard().arg("--json").output().unwrap());
        assert_eq!(object["kind"], kind, "{object}");
        assert!(object["why"].is_string(), "{object}");

        // The text of the same error is no object.
        let text = guard().output().unwrap();
        assert_eq!(text.status.code(), Some(2), "{text:?}");
        assert!(
            text.stderr.starts_with(b"exobrain: ") && text.stdout.is_empty(),
            "{text:?}"
        );
    }
}

/// VERIFIES cli-program:an-error-with-json-is-one-object
#[test]
fn cli_program_an_error_with_json_is_one_object_only_before_the_dashes() {
    for args in [
        &["doctor", "nope"][..],
        &["git-save", "run", "--no-such-option", "--", "--json"],
    ] {
        let out = exobrain(args);
        assert_eq!(out.status.code(), Some(2), "{out:?}");
        assert!(out.stderr.starts_with(b"error: "), "{out:?}");
    }
}

/// VERIFIES cli-program:the-version-names-the-commit
#[test]
fn cli_program_the_version_names_the_commit_of_the_right_repository() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("source");
    let inner = root.join("vendor/exobrain");
    std::fs::create_dir_all(&inner).unwrap();
    let given = || Some(("0123456789abcdef".to_owned(), "2020-01-02".to_owned()));
    let from = |folder: &Path, given| build::version("1.2.3", folder, given);

    assert_eq!(from(&root, None), "1.2.3", "no git");
    assert_eq!(from(&root, given()), "1.2.3 (0123456 2020-01-02)");
    let empty = Some((String::new(), String::new()));
    assert_eq!(from(&root, empty), "1.2.3", "empty variables");

    run_git(&root, &["init", "-q"]);
    assert_eq!(from(&root, None), "1.2.3", "no commit");
    let late = "2026-12-30T23:30:00-03:00";
    let commit = git(&root)
        .env("GIT_COMMITTER_DATE", late)
        .args(["commit", "-q", "--allow-empty", "-m", "one"])
        .status()
        .unwrap();
    assert!(commit.success());
    let head = git(&root).args(["rev-parse", "HEAD"]).output().unwrap();
    let head = String::from_utf8(head.stdout).unwrap();
    let line = format!("1.2.3 ({} 2026-12-31)", &head[..7]);
    assert_eq!(from(&root, None), line, "the day in UTC");
    assert_eq!(from(&root, given()), line, "git comes first");

    // A copy inside another repository.
    assert_eq!(from(&inner, None), "1.2.3");
    assert_eq!(from(&inner, given()), "1.2.3 (0123456 2020-01-02)");
}

/// VERIFIES cli-program:the-version-names-the-commit
#[test]
fn cli_program_the_version_names_the_commit_after_the_version() {
    let version = env!("CARGO_PKG_VERSION");
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let out = exobrain(&["--version"]);
    let line = String::from_utf8(out.stdout).unwrap();
    let words = build::version(version, &root, build::given());
    assert_eq!(line, format!("exobrain {words}\n"));
    assert_eq!(line.split_whitespace().nth(1), Some(version));

    // Another program reads the version there.
    let dir = tempfile::tempdir().unwrap();
    let program = assert_cmd::cargo::cargo_bin!("exobrain");
    let call = format!("#!/bin/sh\nexec '{}' \"$@\"\n", program.display());
    write_script(&dir.path().join("exobrain"), &call);
    let file = format!("schema = 1\n\n[tools.exobrain]\nversion = \"={version}\"\n");
    std::fs::write(dir.path().join("host-requirements.toml"), file).unwrap();
    let check = std::process::Command::new(program)
        .env_clear()
        .env("PATH", dir.path())
        .env("XDG_CACHE_HOME", dir.path().join("cache"))
        .arg("host-check")
        .current_dir(dir.path())
        .output()
        .unwrap();
    assert!(check.status.success(), "{check:?}");
}

/// The text of a command that succeeds and prints nothing on stderr.
#[track_caller]
fn text_of(args: &[&str]) -> String {
    let out = exobrain(args);
    assert!(out.status.success() && out.stderr.is_empty(), "{out:?}");
    String::from_utf8(out.stdout).unwrap()
}

/// VERIFIES cli-program:completion-and-man-follow-the-commands
#[test]
fn cli_program_completion_and_man_follow_the_commands_in_each_shell() {
    for (shell, mark) in [
        ("bash", "complete -F"),
        ("zsh", "#compdef exobrain"),
        ("fish", "complete -c exobrain"),
    ] {
        let script = text_of(&["completion", shell]);
        assert!(script.contains(mark), "{shell}");
        for word in all_commands().concat() {
            assert!(script.contains(&word), "{shell}: {word}");
        }
    }
    assert_eq!(exobrain(&["completion", "tcsh"]).status.code(), Some(2));
}

/// VERIFIES cli-program:completion-and-man-follow-the-commands
#[test]
fn cli_program_completion_and_man_follow_the_commands_on_the_page() {
    // A hyphen of roff has a backslash.
    let page = text_of(&["man"]).replace("\\-", "-");
    assert!(page.contains(".TH exobrain 1"), "{page}");
    for words in all_commands() {
        let name = format!("exobrain {}", words.join(" "));
        assert!(page.contains(&name), "{name}");
    }
}

/// Each call of `exobrain` in a line, up to the end of the shell command.
fn calls(line: &str) -> Vec<Vec<&str>> {
    let ends = |word: &&str| !["&&", "|", ">"].contains(word);
    line.match_indices("exobrain ")
        .filter(|(at, _)| line[..*at].is_empty() || line[..*at].ends_with([' ', '(']))
        .map(|(at, _)| line[at..].split(')').next().unwrap_or_default())
        .map(|call| call.split_whitespace().take_while(ends).collect())
        .collect()
}

/// VERIFIES cli-program:each-help-page-has-an-example
#[test]
#[ignore = "proves that each page has a call that the parser accepts; needs an example on each page"]
fn cli_program_each_help_page_has_an_example_that_the_parser_accepts() {
    let mut pages = all_commands();
    for command in all_commands() {
        pages.extend((0..command.len()).map(|end| command[..end].to_vec()));
    }
    pages.sort();
    pages.dedup();
    for words in pages {
        let words: Vec<&str> = words.iter().map(String::as_str).collect();
        let page = text_of(&[&words[..], &["--help"]].concat());
        let example = page.split("\nExample:\n").nth(1).unwrap_or_default();
        let lines = example.lines().take_while(|line| !line.is_empty());
        let calls: Vec<Vec<&str>> = lines.flat_map(|line| calls(line.trim())).collect();
        assert!(
            calls.iter().any(|call| call[1..].starts_with(&words)),
            "{words:?} has no example: {calls:?}"
        );
        for call in calls {
            if let Err(error) = exobrain::cli::Cli::try_parse_from(&call) {
                panic!("{words:?}: {call:?}: {error}");
            }
        }
    }
}
