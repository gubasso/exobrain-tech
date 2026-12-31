//! `exobrain config`, in a scratch home with its own state, data, and
//! configuration folders. The test names carry the requirement of
//! `_docs/specs/SPEC-cli-configuration.md` they verify, so its `Verify:`
//! filter selects them.

#![allow(clippy::unwrap_used, reason = "a test aborts on a broken fixture")]

mod support;

use std::collections::BTreeMap;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde_json::{Value, json};

use support::scratch::{Scratch, items, keys, stderr_of, stdout_of, write};
use support::{BIG, World, write_script};

/// Run `exobrain config` in `dir`, and require the exit code.
#[track_caller]
fn config(scratch: &Scratch, code: i32, dir: &Path, args: &[&str], set: &[(&str, &str)]) -> Output {
    let mut command = scratch.command(assert_cmd::cargo::cargo_bin!("exobrain"), dir);
    let folders = ["data/exobrain/git-save/bin", "path"].map(|f| scratch.root().join(f));
    command
        .env("PATH", std::env::join_paths(folders).unwrap())
        .envs(set.iter().copied())
        .arg("config")
        .args(args);
    expect(code, &mut command)
}

#[track_caller]
fn expect(code: i32, command: &mut Command) -> Output {
    let out = command.output().unwrap();
    assert_eq!(out.status.code(), Some(code), "{command:?}: {out:?}");
    out
}

#[track_caller]
fn object_of(out: &Output) -> Value {
    serde_json::from_slice(&out.stdout).unwrap()
}

fn user_file(scratch: &Scratch) -> PathBuf {
    scratch.root().join("config/exobrain/git-save.toml")
}

/// Every file and folder below `folder`, with the content of a file.
fn files(folder: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut found = BTreeMap::new();
    for entry in std::fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            found.extend(files(&path));
        }
        found.insert(path.clone(), std::fs::read(&path).unwrap_or_default());
    }
    found
}

/// VERIFIES cli-configuration:config-shows-what-is-in-use
#[test]
fn cli_configuration_config_shows_what_is_in_use() {
    let scratch = Scratch::new();
    let root = scratch.root();
    let foo = scratch.repo("home/Projects/foo");
    let bar = scratch.repo("bar");
    let program = root.join("path/exobrain");
    symlink(assert_cmd::cargo::cargo_bin!("exobrain"), program).unwrap();
    let folder = root.join("home/Projects");
    let setup = ["setup", "--folder", folder.to_str().unwrap(), "--yes"];
    scratch.exits(0, &root, &setup);
    write(
        &user_file(&scratch),
        r#"folders = [
    "~/Projects/",
    "!tmp-*",
]
commands = ["!switch"]
[projects."~/Projects/foo"]
commands = ["merge"]
"#,
    );
    let before = files(&root);
    let file = user_file(&scratch).display().to_string();
    let script = root.join("data/exobrain/git-save/bin/git");
    let text = stdout_of(&config(&scratch, 0, &foo, &[], &[]));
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
        format!("git\tscript\t{}", script.display()),
    ];
    assert_eq!(written, expected);

    let object = object_of(&config(&scratch, 0, &foo, &["--json"], &[]));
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
    let text = stdout_of(&config(&scratch, 0, &bar, &[], &[]));
    assert!(text.contains("\nautomatic-save\toff\t-\n"), "{text}");
    assert!(!text.contains("project\t"), "{text}");

    let path = std::env::join_paths([&root.join("path"), script.parent().unwrap()]).unwrap();
    let front = [("PATH", path.to_str().unwrap())];
    let text = stdout_of(&config(&scratch, 0, &foo, &[], &front));
    let direct = format!("\ngit\tdirect\t{}\n", root.join("path/git").display());
    assert!(text.contains("\nautomatic-save\ton\t"), "{text}");
    assert!(text.contains(&direct), "{text}");

    let object = object_of(&config(&scratch, 0, &root, &["--json"], &[]));
    assert!(object["context"]["project"].is_null(), "{object}");
    assert_eq!(files(&root), before);
    std::fs::remove_file(user_file(&scratch)).unwrap();
    let text = stdout_of(&config(&scratch, 0, &foo, &[], &[]));
    assert!(text.contains("\ndefault\t-\tfolders=<unset>\n"), "{text}");
}

/// VERIFIES cli-configuration:config-shows-what-is-in-use
#[test]
fn cli_configuration_config_shows_what_is_in_use_of_each_variable() {
    let scratch = Scratch::new();
    let defaults = [
        ("EXOBRAIN_TECH", Value::Null),
        ("EXOBRAIN_STORE_GUARD", json!(true)),
        ("EXOBRAIN_TARGET_LIMIT", json!(10_000_000_000_u64)),
        ("EXOBRAIN_STORE_DIR", json!("/nix/store")),
        ("EXOBRAIN_NIX_BIN", json!("nix")),
    ];
    // The first settings of both forms, with `set` in the environment.
    let shown = |set: &[(&str, &str)]| {
        let root = scratch.root();
        let text = stdout_of(&config(&scratch, 0, &root, &[], set));
        let object = object_of(&config(&scratch, 0, &root, &["--json"], set));
        let lines = text.lines().map(str::to_owned);
        let settings = items(&object["settings"]).iter().cloned();
        lines.zip(settings).take(defaults.len()).collect::<Vec<_>>()
    };
    let expected = |key: &str, value: &Value, level: &str| {
        let origin = (level == "env").then_some(key);
        let plain = if value.is_null() {
            "<unset>".to_owned()
        } else {
            value.to_string()
        };
        let line = format!("{level}\t{}\t{key}={plain}", origin.unwrap_or("-"));
        let setting = json!({
            "key": key, "value": value, "secret": false,
            "level": level, "origin": origin, "line": null,
        });
        (line, setting)
    };

    let unset = defaults
        .each_ref()
        .map(|(key, value)| expected(key, value, "default"));
    assert_eq!(shown(&[]), unset);
    assert_eq!(
        shown(&defaults.each_ref().map(|(key, _)| (*key, ""))),
        unset
    );
    for (at, text, value) in [
        (
            0,
            "/home/user/exobrain-tech",
            json!("/home/user/exobrain-tech"),
        ),
        (1, "0", json!(false)),
        (1, "1", json!(true)),
        (2, "100K", json!(100_000)),
        (3, "/store", json!("/store")),
        (4, "/bin/nix", json!("/bin/nix")),
    ] {
        let key = defaults[at].0;
        let mut all = unset.clone();
        all[at] = expected(key, &value, "env");
        assert_eq!(shown(&[(key, text)]), all, "{key}={text}");
    }
}

/// VERIFIES cli-configuration:config-shows-what-is-in-use
#[test]
fn cli_configuration_config_shows_what_is_in_use_by_the_store_guard() {
    let world = World::new();
    let repo = world.repo("repo", None);
    let value = |limit: &str, key: &str| {
        let guard = world.guard_std(&repo);
        let mut config = Command::new(guard.get_program());
        config
            .env_clear()
            .envs(guard.get_envs().filter_map(|(k, v)| Some((k, v?))))
            .env("EXOBRAIN_TARGET_LIMIT", limit)
            .current_dir(&repo)
            .args(["config", "--json"]);
        let object = object_of(&expect(0, &mut config));
        let mut settings = items(&object["settings"]).iter();
        settings.find(|s| s["key"] == key).unwrap()["value"].clone()
    };

    let pointer = format!("gitdir: {}\n", repo.join(".git").display());
    let copy = world.plant_file("main", &pointer, Some(BIG));
    let store = value("1M", "EXOBRAIN_STORE_DIR");
    assert_eq!(store, copy.parent().unwrap().to_str().unwrap());
    let nix = world.root().join("bin/nix");
    assert_eq!(value("1M", "EXOBRAIN_NIX_BIN"), nix.to_str().unwrap());
    let calls = world.nix_calls();
    let text = stdout_of(&expect(1, &mut world.guard_std(&repo)));
    assert!(text.contains(copy.to_str().unwrap()), "{text}");
    assert_eq!(world.nix_calls(), calls + 1);

    // A `cargo` that names the build folder is all that the guard asks for.
    std::fs::remove_dir_all(copy).unwrap();
    write(&repo.join("Cargo.toml"), "");
    let built = world.root().join("built");
    write(&built.join("big"), &"7".repeat(300_000));
    let metadata = json!({ "target_directory": built });
    let cargo = format!("#!/bin/sh\necho '{metadata}'\n");
    write_script(&world.path_dir().join("cargo"), &cargo);
    for (limit, bytes, warns) in [("1M", 1_000_000, false), ("100K", 100_000, true)] {
        assert_eq!(value(limit, "EXOBRAIN_TARGET_LIMIT"), bytes);
        let mut daily = world.guard_std(&repo);
        daily.arg("--daily").env("EXOBRAIN_TARGET_LIMIT", limit);
        let text = stderr_of(&expect(0, &mut daily));
        let line = format!("build folder {}", built.display());
        assert_eq!(text.contains(&line), warns, "{limit}: {text}");
        world.clear_daily();
    }
}

/// VERIFIES cli-configuration:config-shows-what-is-in-use
#[test]
fn cli_configuration_config_shows_what_is_in_use_or_names_the_wrong_value() {
    let scratch = Scratch::new();
    let root = scratch.root();
    let fails = |place: &str, set: &[(&str, &str)]| {
        let out = config(&scratch, 2, &root, &[], set);
        assert_eq!(stdout_of(&out), "");
        let error = stderr_of(&out);
        assert!(error.starts_with("exobrain: "), "{error}");
        assert!(error.contains(place), "{place}: {error}");
        let out = config(&scratch, 2, &root, &["--json"], set);
        assert_eq!(stdout_of(&out), "");
        let object: Value = serde_json::from_slice(&out.stderr).unwrap();
        assert_eq!(object["kind"], "ConfigInvalid", "{object}");
        assert!(object["where"].as_str().unwrap().contains(place));
        assert!(object["next_step"].is_string(), "{object}");
    };
    let wrong = [("EXOBRAIN_TARGET_LIMIT", "ten")];
    fails("EXOBRAIN_TARGET_LIMIT", &wrong);
    write(&user_file(&scratch), "folders = []\nfolder = 1\n");
    let line = format!("{}:2", user_file(&scratch).display());
    fails(&line, &[]);
}

/// VERIFIES cli-configuration:config-shows-what-is-in-use
#[test]
fn cli_configuration_config_shows_what_is_in_use_and_its_help_states_the_limits() {
    let scratch = Scratch::new();
    let help = stdout_of(&config(&scratch, 0, &scratch.root(), &["--help"], &[]));
    for part in [
        "Example:\n    exobrain config\n",
        "Exit codes:\n    0  Success\n    2  An error",
        "Limits:\n    It shows the current project.",
    ] {
        assert!(help.contains(part), "{part}: {help}");
    }
}
