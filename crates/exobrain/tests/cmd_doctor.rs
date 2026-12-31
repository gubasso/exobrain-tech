//! `exobrain doctor` in a scratch home, a scratch project, and a scratch
//! checkout of exobrain-tech. The test names carry the requirement of
//! `_docs/specs/SPEC-doctor.md` they verify as a prefix, so its `Verify:`
//! filter selects the whole family. No test reads a tag of this repository.

#![allow(
    clippy::unwrap_used,
    clippy::panic,
    reason = "a test aborts on a broken fixture"
)]

mod support;

use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::process::Output;

use serde_json::{Value, json};

const VERSION: &str = env!("CARGO_PKG_VERSION");
const HOOKS: &str = "exobrain-hooks-setup";
const SKILL_MD: &str = ".claude/skills/exobrain-hooks-setup/SKILL.md";
const GATE: &str = ".agents/skills/exobrain-hooks-setup/references/gate.md";
const RECORD: &str = ".exobrain/skills.json";
const INSTALL: &str = "exobrain skill install --scope project exobrain-hooks-setup";
const FETCH: &str = "git -C \"$EXOBRAIN_TECH\" fetch --tags";

/// A home, a state root, a git project, and a `PATH` that holds `git` and a
/// stub `gh`, all below one scratch folder. `source` is the value of
/// `EXOBRAIN_TECH`.
struct Scratch {
    dir: tempfile::TempDir,
    source: Option<PathBuf>,
}

impl Scratch {
    fn new() -> Self {
        let scratch = Self {
            dir: tempfile::tempdir().unwrap(),
            source: None,
        };
        for folder in ["home", "project", "path"] {
            std::fs::create_dir(scratch.root().join(folder)).unwrap();
        }
        support::run_git(&scratch.project(), &["init", "-q"]);
        for (name, tool) in [("git", "git"), ("gh", "true")] {
            let target = support::which(tool).unwrap();
            symlink(target, scratch.root().join("path").join(name)).unwrap();
        }
        scratch
    }

    fn root(&self) -> PathBuf {
        std::fs::canonicalize(self.dir.path()).unwrap()
    }

    fn home(&self) -> PathBuf {
        self.root().join("home")
    }

    fn project(&self) -> PathBuf {
        self.root().join("project")
    }

    fn without(&self, tool: &str) {
        std::fs::remove_file(self.root().join("path").join(tool)).unwrap();
    }

    /// A repository in the folder `name` whose one commit holds the manifest
    /// of the package `package`.
    fn repository(&self, name: &str, package: &str) -> PathBuf {
        let root = self.root().join(name);
        let manifest = root.join("crates/exobrain/Cargo.toml");
        std::fs::create_dir_all(manifest.parent().unwrap()).unwrap();
        std::fs::write(&manifest, format!("[package]\nname = \"{package}\"\n")).unwrap();
        support::run_git(&root, &["init", "-q"]);
        support::run_git(&root, &["add", "."]);
        support::run_git(&root, &["commit", "-q", "-m", "init"]);
        root
    }

    /// Point `EXOBRAIN_TECH` at a checkout that holds the tag of the CLI.
    fn with_checkout(mut self) -> Self {
        let root = self.repository("tech", "exobrain");
        support::run_git(&root, &["tag", &format!("v{VERSION}")]);
        self.source = Some(root);
        self
    }

    fn exobrain(&self, cwd: &Path, args: &[&str]) -> Output {
        let mut command = assert_cmd::Command::cargo_bin("exobrain").unwrap();
        for name in std::env::vars_os().map(|(name, _)| name) {
            if name.to_string_lossy().starts_with("GIT_") {
                command.env_remove(name);
            }
        }
        command
            .current_dir(cwd)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("PATH", self.root().join("path"))
            .env("HOME", self.home())
            .env("XDG_STATE_HOME", self.root().join("state"))
            .env("XDG_CONFIG_HOME", self.root().join("config"))
            .env("XDG_CACHE_HOME", self.root().join("cache"))
            .env_remove("EXOBRAIN_TECH");
        if let Some(source) = &self.source {
            command.env("EXOBRAIN_TECH", source);
        }
        command.args(args).output().unwrap()
    }

    /// Run the doctor in the project.
    fn doctor(&self) -> Report {
        self.doctor_in(&self.project(), &[])
    }

    fn doctor_in(&self, cwd: &Path, args: &[&str]) -> Report {
        let output = self.exobrain(cwd, &[&["doctor"], args].concat());
        assert!(output.stderr.is_empty(), "stderr of {output:?}");
        Report {
            text: String::from_utf8(output.stdout).unwrap(),
            code: output.status.code().unwrap(),
        }
    }

    fn land(&self, args: &[&str]) {
        let output = self.exobrain(&self.project(), &[&["skill", "install"], args].concat());
        assert!(output.status.success(), "{output:?}");
    }

    /// Land one skill in the project.
    fn landed() -> Self {
        let scratch = Self::new();
        scratch.land(&["--scope", "project", HOOKS]);
        scratch
    }

    fn write(&self, path: &str, text: &str) {
        std::fs::write(self.project().join(path), text).unwrap();
    }

    /// Rewrite the record of the project through `edit`.
    fn edit_record(&self, edit: impl FnOnce(&mut Value)) {
        let text = std::fs::read_to_string(self.project().join(RECORD)).unwrap();
        let mut record = serde_json::from_str(&text).unwrap();
        edit(&mut record);
        self.write(RECORD, &record.to_string());
    }
}

/// What one run printed.
#[derive(Debug)]
struct Report {
    text: String,
    code: i32,
}

impl Report {
    /// Each line of the check `id`, as `STATUS message`.
    fn of(&self, id: &str) -> Vec<&str> {
        self.text
            .lines()
            .filter_map(|line| Some(line.strip_prefix(id)?.trim_start()))
            .collect()
    }

    fn failures(&self) -> Vec<&str> {
        self.text
            .lines()
            .filter(|line| line.contains(" FAIL "))
            .collect()
    }

    /// Require one line of `id` that starts with `status` and holds each of
    /// `parts`.
    fn assert(&self, id: &str, status: &str, parts: &[&str]) {
        let lines = self.of(id);
        assert!(
            lines.iter().any(
                |line| line.starts_with(status) && parts.iter().all(|part| line.contains(part))
            ),
            "{id} {status} {parts:?} in {self:#?}"
        );
    }

    /// Require exactly one failure, in one line of `id` with each of `parts`.
    fn assert_only_failure(&self, id: &str, parts: &[&str]) {
        self.assert(id, "FAIL", parts);
        assert_eq!(self.failures().len(), 1, "{self:#?}");
        assert_eq!(self.code, 1, "{self:#?}");
    }
}

#[test]
fn doctor_source_checkout_accepts_a_checkout_a_worktree_and_a_fork() {
    let mut scratch = Scratch::new().with_checkout();
    let checkout = scratch.source.clone().unwrap();
    let report = scratch.doctor();
    report.assert("source-checkout", "OK", &[checkout.to_str().unwrap()]);
    report.assert("source-tag", "OK", &[&format!("v{VERSION}")]);
    assert_eq!(report.code, 0, "{report:#?}");

    let linked = scratch.root().join("linked");
    let linked_text = linked.to_str().unwrap();
    support::run_git(&checkout, &["worktree", "add", "-q", linked_text]);
    let fork = scratch.root().join("my-notes");
    let urls = [checkout.to_str().unwrap(), fork.to_str().unwrap()];
    support::run_git(&scratch.root(), &["clone", "-q", urls[0], urls[1]]);
    for folder in [linked, fork] {
        scratch.source = Some(folder);
        let report = scratch.doctor();
        report.assert("source-checkout", "OK", &[]);
        assert_eq!(report.code, 0, "{report:#?}");
    }
}

#[test]
fn doctor_source_checkout_fails_on_a_wrong_folder() {
    let mut scratch = Scratch::new();
    let root = scratch.root();
    std::fs::create_dir(root.join("plain")).unwrap();
    std::fs::write(root.join("file"), "x\n").unwrap();
    scratch.repository("other", "another");
    scratch.repository("tech", "exobrain");
    let empty = root.join("empty");
    std::fs::create_dir(&empty).unwrap();
    support::run_git(&empty, &["init", "-q"]);
    for (folder, cause) in [
        ("missing", "does not exist"),
        ("file", "is not a folder"),
        ("plain", "is not a readable git checkout"),
        ("other", "is not a checkout of exobrain-tech"),
        ("empty", "is not a checkout of exobrain-tech"),
        ("tech/crates", "is not the root of its checkout"),
    ] {
        let path = root.join(folder);
        scratch.source = Some(path.clone());
        let report = scratch.doctor();
        report.assert_only_failure(
            "source-checkout",
            &[path.to_str().unwrap(), cause, "Next: set EXOBRAIN_TECH"],
        );
        report.assert("source-tag", "NOTE", &["not checked"]);
    }
    scratch.source = Some(PathBuf::from("../tech"));
    let report = scratch.doctor();
    report.assert_only_failure("source-checkout", &["../tech", "absolute"]);
}

#[test]
fn doctor_source_checkout_unset_is_a_note() {
    let mut scratch = Scratch::new();
    for source in [None, Some(PathBuf::new())] {
        scratch.source = source;
        let report = scratch.doctor();
        report.assert("source-checkout", "NOTE", &["not set", "GitHub"]);
        report.assert("source-tag", "NOTE", &[]);
        report.assert("tool-gh", "OK", &[]);
        assert_eq!(report.code, 0, "{report:#?}");
    }
}

#[test]
fn doctor_source_tag_fails_without_the_tag_of_the_cli() {
    let mut scratch = Scratch::new();
    let root = scratch.repository("tech", "exobrain");
    support::run_git(&root, &["tag", "v0.0.1"]);
    scratch.source = Some(root);
    let report = scratch.doctor();
    report.assert_only_failure(
        "source-tag",
        &[&format!("v{VERSION}"), FETCH, "development build"],
    );
}

#[test]
fn doctor_tools_needs_git_and_gh_without_a_checkout() {
    let scratch = Scratch::new();
    scratch.without("gh");
    scratch
        .doctor()
        .assert_only_failure("tool-gh", &["gh is not on PATH", "install gh"]);

    let scratch = Scratch::new().with_checkout();
    scratch.without("gh");
    let report = scratch.doctor();
    report.assert("tool-gh", "NOTE", &["EXOBRAIN_TECH"]);
    assert_eq!(report.code, 0, "{report:#?}");

    scratch.without("git");
    let report = scratch.doctor();
    report.assert_only_failure("tool-git", &["git is not on PATH", "install git"]);
    for id in ["source-checkout", "source-tag", "skills-project"] {
        report.assert(id, "NOTE", &["not checked, because git is missing"]);
    }
}

#[test]
fn doctor_skills_without_a_landing_is_a_note() {
    let scratch = Scratch::new();
    let report = scratch.doctor();
    report.assert("skills-host", "NOTE", &["no landed skill"]);
    report.assert("skills-project", "NOTE", &["no landed skill"]);
    assert_eq!(report.code, 0, "{report:#?}");

    let outside = scratch.root();
    let report = scratch.doctor_in(&outside, &[]);
    report.assert("skills-project", "NOTE", &["no git work tree"]);
    report.assert("skills-owner", "NOTE", &["not checked"]);
    assert_eq!(report.code, 0, "{report:#?}");

    support::run_git(&scratch.home(), &["init", "-q"]);
    let report = scratch.doctor_in(&scratch.home(), &[]);
    report.assert("skills-project", "NOTE", &["is the home"]);
    assert_eq!(report.code, 0, "{report:#?}");
}

#[test]
fn doctor_skills_passes_a_host_landing_in_a_project_without_one() {
    let scratch = Scratch::new().with_checkout();
    scratch.land(&["--scope", "host"]);
    let report = scratch.doctor();
    report.assert("skills-host", "OK", &[]);
    report.assert("skills-project", "NOTE", &["no landed skill"]);
    report.assert("skills-owner", "OK", &[]);
    assert_eq!(report.code, 0, "{report:#?}");
}

#[test]
fn doctor_skills_fails_in_a_broken_project_repository() {
    let scratch = Scratch::new();
    std::fs::remove_file(scratch.project().join(".git/HEAD")).unwrap();
    scratch
        .doctor()
        .assert_only_failure("skills-project", &["not inside a git work tree", "repair"]);
}

#[test]
fn doctor_skills_names_each_cause_with_its_next_action() {
    let scratch = Scratch::landed();
    let report = scratch.doctor();
    report.assert("skills-project", "OK", &[VERSION]);
    assert_eq!(report.code, 0, "{report:#?}");

    let retired = ".claude/skills/exobrain-hooks-setup/references/old.md";
    let unlisted = ".agents/skills/exobrain-hooks-setup/notes.md";
    let runner = ".claude/skills/exobrain-hooks-setup/references/runner.md";
    let old = sha256(b"old\n");
    scratch.write(retired, "old\n");
    scratch.write(runner, "old\n");
    scratch.write(unlisted, "mine\n");
    scratch.write(SKILL_MD, "an edit\n");
    std::fs::remove_file(scratch.project().join(GATE)).unwrap();
    scratch.write(
        ".exobrain/skills.pending.json",
        "{\"schema\": 1, \"files\": {}}",
    );
    scratch.edit_record(|record| {
        record["version"] = json!("0.1.0");
        record["skills"][HOOKS][retired] = json!(old);
        record["skills"][HOOKS][runner] = json!(old);
    });
    let report = scratch.doctor();
    for parts in [
        ["stopped before it finished", INSTALL],
        [GATE, INSTALL],
        [runner, INSTALL],
        [retired, INSTALL],
        [SKILL_MD, "move each one away"],
        [unlisted, "move each one out"],
    ] {
        report.assert("skills-project", "FAIL", &parts);
    }
    assert_eq!(report.failures().len(), 6, "{report:#?}");
    assert_eq!(report.code, 1);
}

fn sha256(bytes: &[u8]) -> String {
    use sha2::Digest as _;
    use std::fmt::Write as _;
    let mut hex = String::new();
    for byte in sha2::Sha256::digest(bytes) {
        let _ = write!(hex, "{byte:02x}");
    }
    hex
}

#[test]
fn doctor_skills_names_the_newer_exobrain() {
    let scratch = Scratch::landed();
    std::fs::remove_file(scratch.project().join(GATE)).unwrap();
    scratch.edit_record(|record| record["version"] = json!("999.0.0"));
    scratch.doctor().assert_only_failure(
        "skills-project",
        &["999.0.0", "uninstall --scope project", "older"],
    );
}

#[test]
fn doctor_skills_passes_an_older_landing_with_the_same_files() {
    let scratch = Scratch::landed();
    scratch.edit_record(|record| record["version"] = json!("0.1.0"));
    let report = scratch.doctor();
    report.assert("skills-project", "OK", &[]);
    assert_eq!(report.code, 0, "{report:#?}");
}

#[test]
fn doctor_skills_fails_on_an_unreadable_record() {
    let scratch = Scratch::landed();
    scratch.write(RECORD, "{");
    scratch
        .doctor()
        .assert_only_failure("skills-project", &["does not parse", RECORD, "repair"]);

    let scratch = Scratch::new();
    scratch.land(&["--scope", "host"]);
    let record = "state/exobrain/skills.json";
    std::fs::write(scratch.root().join(record), "{").unwrap();
    scratch
        .doctor()
        .assert_only_failure("skills-host", &["does not parse", record, "repair"]);
}

#[test]
fn doctor_skills_owner_fails_on_a_skill_in_both_scopes() {
    let scratch = Scratch::landed();
    scratch.doctor().assert("skills-owner", "OK", &[]);
    scratch.land(&["--scope", "host"]);
    let report = scratch.doctor();
    report.assert("skills-host", "OK", &[]);
    report.assert_only_failure("skills-owner", &[HOOKS, "exobrain skill uninstall --scope"]);
}

#[test]
fn doctor_reports_every_failure_in_one_run() {
    let mut scratch = Scratch::landed();
    scratch.source = Some(scratch.root().join("mis\nsing"));
    scratch.write(SKILL_MD, "an edit\n");
    let report = scratch.doctor();
    assert_eq!(report.failures().len(), 2, "{report:#?}");
    report.assert("source-checkout", "FAIL", &["mis\\nsing"]);
    report.assert("skills-project", "FAIL", &[SKILL_MD]);
    assert!(report.text.ends_with(": 2 failed\n"), "{report:#?}");
    assert_eq!(report.code, 1);
}

#[test]
fn doctor_reports_one_category_and_the_missing_tools() {
    let scratch = Scratch::new();
    let report = scratch.doctor_in(&scratch.project(), &["skills"]);
    assert_eq!(report.text.lines().count(), 4, "{report:#?}");
    assert_eq!(report.code, 0);
    scratch.without("git");
    let report = scratch.doctor_in(&scratch.project(), &["skills"]);
    report.assert_only_failure("tool-git", &[]);
}

#[test]
fn doctor_reports_one_category_as_json() {
    let scratch = Scratch::new();
    let report = scratch.doctor_in(&scratch.project(), &["tools", "--json"]);
    assert_eq!(report.code, 0);
    let value: Value = serde_json::from_str(&report.text).unwrap();
    let checks = value["checks"].as_array().unwrap();
    let ids: Vec<_> = checks.iter().map(|c| c["id"].as_str().unwrap()).collect();
    assert_eq!(ids, ["tool-git", "tool-gh"]);
}

#[test]
fn doctor_reports_usage_errors_with_exit_code_two() {
    let scratch = Scratch::new();
    for (args, named) in [
        (&["doctor", "--scope", "tools"][..], "--scope"),
        (&["doctor", "network"][..], "network"),
    ] {
        let output = scratch.exobrain(&scratch.project(), args);
        assert_eq!(output.status.code(), Some(2), "{output:?}");
        assert!(output.stdout.is_empty(), "{output:?}");
        assert!(
            String::from_utf8_lossy(&output.stderr).contains(named),
            "{output:?}"
        );
    }
}

#[test]
fn doctor_reports_one_json_object() {
    let mut scratch = Scratch::new();
    scratch.source = Some(scratch.root().join("missing"));
    let report = scratch.doctor_in(&scratch.project(), &["--json"]);
    assert_eq!(report.code, 1);
    let value: Value = serde_json::from_str(&report.text).unwrap();
    assert!(
        report.text.starts_with("{\n  \"schema_version\": 1,\n"),
        "{report:#?}"
    );
    assert_eq!(value["schema_version"], 1);
    assert_eq!(value["version"], VERSION);
    assert_eq!(value["failed"], 1);
    let checks = value["checks"].as_array().unwrap();
    let ids: Vec<_> = checks.iter().map(|c| c["id"].as_str().unwrap()).collect();
    assert_eq!(
        ids,
        [
            "tool-git",
            "tool-gh",
            "source-checkout",
            "source-tag",
            "skills-host",
            "skills-project",
            "skills-owner"
        ]
    );
    let failed = &checks[2];
    assert_eq!(failed["status"], "fail");
    assert!(failed["message"].as_str().unwrap().contains("missing"));
    assert!(failed["next"].as_str().unwrap().contains("EXOBRAIN_TECH"));
    assert_eq!(checks[0]["next"], Value::Null);
}

#[test]
fn doctor_reads_only() {
    let scratch = Scratch::landed().with_checkout();
    let before = tree(&scratch.root());
    assert_eq!(scratch.doctor().code, 0);
    assert_eq!(tree(&scratch.root()), before);
}

/// Each path below `root`, with the change time of its content.
fn tree(root: &Path) -> Vec<(PathBuf, std::time::SystemTime)> {
    let mut found = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(path) = stack.pop() {
        let meta = std::fs::symlink_metadata(&path).unwrap();
        if meta.is_dir() {
            stack.extend(
                std::fs::read_dir(&path)
                    .unwrap()
                    .map(|entry| entry.unwrap().path()),
            );
        }
        found.push((path, meta.modified().unwrap()));
    }
    found.sort();
    found
}
