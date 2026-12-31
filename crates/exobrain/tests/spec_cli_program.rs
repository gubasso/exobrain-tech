//! What every verb of `exobrain` has in common. The test names carry the
//! requirement of `_docs/specs/SPEC-cli-program.md` they verify, so each
//! `Verify:` filter selects its tests.

#![allow(clippy::unwrap_used, reason = "a test aborts on a broken fixture")]

mod support;

use std::process::Output;

use clap::CommandFactory as _;
use serde_json::Value;

use support::World;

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

/// VERIFIES cli-program:an-error-with-json-is-one-object
#[test]
#[ignore = "proves that each command gives a refused call as one object; needs the errors of every verb with --json"]
fn cli_program_an_error_with_json_is_one_object_for_a_refused_call() {
    let mut all = Vec::new();
    commands(&exobrain::cli::Cli::command(), &[], &mut all);
    assert!(all.len() > 10, "{all:?}");
    for words in all {
        let mut args: Vec<&str> = words.iter().map(String::as_str).collect();
        args.extend(["--no-such-option", "--json"]);
        let object = error_of(&exobrain(&args));
        assert_eq!(object["kind"], "BadUsage", "{args:?}: {object}");
        let message = object["message"].as_str().unwrap();
        assert!(message.contains("--no-such-option"), "{args:?}: {message}");
    }
    let object = error_of(&exobrain(&["doctor", "nope", "--json"]));
    assert_eq!(object["kind"], "BadUsage", "{object}");
}

/// VERIFIES cli-program:an-error-with-json-is-one-object
#[test]
#[ignore = "proves that a failure of store-guard has a kind and a cause; needs the errors of every verb with --json"]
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
