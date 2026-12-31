//! `exobrain skill install` and `exobrain skill uninstall` in a scratch home
//! and a scratch project. The test names carry the requirement of
//! `_docs/specs/SPEC-skill-landing.md` they verify as a prefix, so its
//! `Verify:` filter selects the whole family.

#![allow(
    clippy::unwrap_used,
    clippy::panic,
    reason = "a test aborts on a broken fixture"
)]

mod support;

use std::collections::BTreeMap;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::process::Output;

use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};

const HOOKS: &str = "exobrain-hooks-setup";
const CLEAN_ROOM: &str = "exobrain-clean-room";
const DEV_SECRETS: &str = "exobrain-dev-secrets";
const GIT_SAVE: &str = "exobrain-git-save-setup";
const ROOTS: [&str; 2] = [".claude/skills", ".agents/skills"];
const RECORD: &str = ".exobrain/skills.json";
const PENDING: &str = ".exobrain/skills.pending.json";
const SKILL_MD: &str = ".claude/skills/exobrain-hooks-setup/SKILL.md";
const GATE: &str = ".agents/skills/exobrain-hooks-setup/references/gate.md";
const EDIT: &str = "an edit of a person\n";

/// A home, a state root, and a git project, all below one scratch folder.
struct Scratch {
    dir: tempfile::TempDir,
}

impl Scratch {
    fn new() -> Self {
        let scratch = Self {
            dir: tempfile::tempdir().unwrap(),
        };
        for folder in ["home", "project"] {
            std::fs::create_dir(scratch.root().join(folder)).unwrap();
        }
        support::run_git(&scratch.project(), &["init", "-q"]);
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

    fn host_record(&self) -> PathBuf {
        self.root().join("state/exobrain/skills.json")
    }

    /// Run `exobrain skill <args>` in the project, against the scratch home.
    fn skill(&self, args: &[&str]) -> Output {
        self.skill_in(&self.project(), args)
    }

    fn skill_in(&self, cwd: &Path, args: &[&str]) -> Output {
        assert_cmd::Command::cargo_bin("exobrain")
            .unwrap()
            .current_dir(cwd)
            .env_clear()
            .env("PATH", std::env::var_os("PATH").unwrap())
            .env("HOME", self.home())
            .env("XDG_STATE_HOME", self.root().join("state"))
            .env("XDG_DATA_HOME", self.root().join("data"))
            .arg("skill")
            .args(args)
            .output()
            .unwrap()
    }

    fn install_project(&self) -> Output {
        self.skill(&["install", "--scope", "project", HOOKS])
    }

    /// Land in the project, and require success.
    fn landed() -> Self {
        let scratch = Self::new();
        assert_code(&scratch.install_project(), 0);
        scratch
    }

    fn read(&self, path: &str) -> String {
        std::fs::read_to_string(self.project().join(path)).unwrap()
    }

    fn write(&self, path: &str, text: &str) {
        let path = self.project().join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    fn exists(&self, path: &str) -> bool {
        self.project().join(path).symlink_metadata().is_ok()
    }

    fn record(&self) -> Value {
        serde_json::from_str(&self.read(RECORD)).unwrap()
    }

    /// Rewrite the record through `edit`.
    fn edit_record(&self, edit: impl FnOnce(&mut Value)) {
        let mut record = self.record();
        edit(&mut record);
        self.write(RECORD, &record.to_string());
    }

    /// Make the landing look like one of version 0.1.0, where `path` held
    /// `text`.
    fn age(&self, path: &str, text: &str) {
        self.write(path, text);
        self.edit_record(|record| {
            record["version"] = json!("0.1.0");
            record["skills"][HOOKS][path] = json!(digest(text.as_bytes()));
        });
    }
}

fn digest(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .fold(String::new(), |hex, byte| format!("{hex}{byte:02x}"))
}

fn stderr(out: &Output) -> String {
    String::from_utf8(out.stderr.clone()).unwrap()
}

fn assert_code(out: &Output, code: i32) {
    assert_eq!(out.status.code(), Some(code), "{}", stderr(out));
}

/// Each path below `dir` with its bytes, and a link with its target.
fn tree(dir: &Path) -> BTreeMap<String, Vec<u8>> {
    let mut out = BTreeMap::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(next) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&next) else {
            continue;
        };
        for entry in entries {
            let path = entry.unwrap().path();
            let rel = path.strip_prefix(dir).unwrap().to_str().unwrap().to_owned();
            if rel == ".git" {
                continue;
            }
            if path.is_symlink() {
                let target = std::fs::read_link(&path).unwrap();
                out.insert(rel, target.to_str().unwrap().as_bytes().to_vec());
            } else if path.is_dir() {
                stack.push(path);
            } else {
                out.insert(rel, std::fs::read(&path).unwrap());
            }
        }
    }
    out
}

/// The files of the package `name` in this repository.
fn package(name: &str) -> BTreeMap<String, Vec<u8>> {
    tree(
        &Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("skills")
            .join(name),
    )
}

/// What a landing of `names` writes below its target.
fn expected(names: &[&str]) -> BTreeMap<String, Vec<u8>> {
    let mut out = BTreeMap::new();
    for root in ROOTS {
        for name in names {
            for (path, bytes) in package(name) {
                out.insert(format!("{root}/{name}/{path}"), bytes);
            }
        }
    }
    out
}

/// The digests of `record`, by path.
fn recorded(record: &Value) -> BTreeMap<String, String> {
    record["skills"]
        .as_object()
        .unwrap()
        .values()
        .flat_map(|files| files.as_object().unwrap())
        .map(|(path, digest)| (path.clone(), digest.as_str().unwrap().to_owned()))
        .collect()
}

fn digests(files: &BTreeMap<String, Vec<u8>>) -> BTreeMap<String, String> {
    files
        .iter()
        .map(|(path, bytes)| (path.clone(), digest(bytes)))
        .collect()
}

#[test]
fn skill_landing_the_caller_names_the_scope() {
    let scratch = Scratch::new();
    for args in [
        &["install"][..],
        &["install", HOOKS],
        &["uninstall"],
        &["install", "--scope", "user"],
        &["install", "--scope", "project"],
        &["install", "--scope", "project", "no-such-skill"],
        &["install", "--scope", "host", HOOKS],
    ] {
        assert_code(&scratch.skill(args), 2);
    }
    assert!(tree(&scratch.home()).is_empty());
    assert!(tree(&scratch.project()).is_empty());
}

#[test]
fn skill_landing_the_caller_names_the_scope_and_a_project_is_a_work_tree() {
    let scratch = Scratch::new();
    let out = scratch.skill_in(&scratch.root(), &["install", "--scope", "project", HOOKS]);
    assert_code(&out, 2);
    support::run_git(&scratch.home(), &["init", "-q"]);
    let out = scratch.skill_in(&scratch.home(), &["install", "--scope", "project", HOOKS]);
    assert_code(&out, 2);
    assert!(stderr(&out).contains("--scope host"), "{}", stderr(&out));
    assert!(tree(&scratch.home()).is_empty());
}

#[test]
fn skill_landing_installs_plain_copies_in_a_project() {
    let scratch = Scratch::new();
    let below = scratch.project().join("src");
    std::fs::create_dir(&below).unwrap();
    let out = scratch.skill_in(&below, &["install", "--scope", "project", HOOKS]);
    assert_code(&out, 0);
    assert!(out.stderr.is_empty(), "{}", stderr(&out));
    let mut landed = tree(&scratch.project());
    landed.remove(RECORD).unwrap();
    assert_eq!(landed, expected(&[HOOKS]));
    let record = scratch.record();
    assert_eq!(record["schema"], 1);
    assert_eq!(record["version"], env!("CARGO_PKG_VERSION"));
    assert_eq!(recorded(&record), digests(&landed));
    assert!(tree(&scratch.home()).is_empty());
    assert!(!scratch.root().join("state").exists());
}

#[test]
fn skill_landing_installs_plain_copies_on_the_host() {
    let scratch = Scratch::new();
    let out = scratch.skill(&["install", "--scope", "host"]);
    assert_code(&out, 0);
    let landed = tree(&scratch.home());
    assert_eq!(
        landed,
        expected(&[CLEAN_ROOM, DEV_SECRETS, GIT_SAVE, HOOKS])
    );
    let text = std::fs::read_to_string(scratch.host_record()).unwrap();
    let record: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(recorded(&record), digests(&landed));
    assert!(tree(&scratch.project()).is_empty());
}

#[test]
fn skill_landing_installs_plain_copies_and_a_second_run_changes_nothing() {
    let scratch = Scratch::landed();
    let modified = |path: &str| {
        let meta = std::fs::metadata(scratch.project().join(path)).unwrap();
        meta.modified().unwrap()
    };
    let before = (
        tree(&scratch.project()),
        modified(SKILL_MD),
        modified(RECORD),
    );
    assert_code(&scratch.install_project(), 0);
    let after = (
        tree(&scratch.project()),
        modified(SKILL_MD),
        modified(RECORD),
    );
    assert_eq!(before, after);
}

#[test]
fn skill_landing_installs_plain_copies_and_a_second_skill_joins() {
    let scratch = Scratch::landed();
    scratch.age(SKILL_MD, "an older release\n");
    let out = scratch.skill(&["install", "--scope", "project", CLEAN_ROOM]);
    assert_code(&out, 0);
    let moved: Vec<String> = String::from_utf8(out.stdout)
        .unwrap()
        .lines()
        .filter(|line| line.starts_with("also moved"))
        .map(str::to_owned)
        .collect();
    assert_eq!(moved.len(), 1, "{moved:?}");
    assert!(moved[0].ends_with(HOOKS), "{moved:?}");
    let mut landed = tree(&scratch.project());
    landed.remove(RECORD).unwrap();
    assert_eq!(landed, expected(&[CLEAN_ROOM, HOOKS]));
}

#[test]
fn skill_landing_moves_only_its_own_files() {
    let scratch = Scratch::landed();
    let current = scratch.read(SKILL_MD);
    scratch.age(SKILL_MD, "an older release\n");
    scratch.write(GATE, EDIT);
    let out = scratch.install_project();
    assert_code(&out, 1);
    assert_eq!(scratch.read(SKILL_MD), current);
    assert_eq!(scratch.read(GATE), EDIT);
    let text = stderr(&out);
    assert!(text.contains(&format!("{GATE} is edited")), "{text}");
    assert_eq!(text.lines().count(), 1, "{text}");
    assert_eq!(scratch.record()["version"], env!("CARGO_PKG_VERSION"));

    // The edited file stays attributed, so the next run reports it again.
    assert_code(&scratch.install_project(), 1);
    std::fs::remove_file(scratch.project().join(GATE)).unwrap();
    assert_code(&scratch.install_project(), 0);
    assert_ne!(scratch.read(GATE), EDIT);
}

#[test]
fn skill_landing_moves_only_its_own_files_and_retires_a_dropped_one() {
    let scratch = Scratch::landed();
    let retired = ".claude/skills/exobrain-hooks-setup/old/retired.md";
    let edited = ".agents/skills/exobrain-hooks-setup/old/retired.md";
    let gone = ".agents/skills/exobrain-gone/SKILL.md";
    scratch.age(retired, "an older release\n");
    scratch.age(edited, "an older release\n");
    scratch.write(edited, EDIT);
    scratch.write(gone, "an older release\n");
    scratch.edit_record(|record| {
        record["skills"]["exobrain-gone"] = json!({gone: digest(b"an older release\n")});
    });
    let out = scratch.install_project();
    assert_code(&out, 1);
    assert!(!scratch.exists(".claude/skills/exobrain-hooks-setup/old"));
    assert!(!scratch.exists(".agents/skills/exobrain-gone"));
    assert_eq!(scratch.read(edited), EDIT);
    assert!(stderr(&out).contains(edited), "{}", stderr(&out));
    assert_code(&scratch.install_project(), 1);
    assert_eq!(scratch.read(edited), EDIT);
    assert!(recorded(&scratch.record()).contains_key(edited));

    // Its owner deletes the file, and the record lets it go.
    std::fs::remove_file(scratch.project().join(edited)).unwrap();
    assert_code(&scratch.install_project(), 0);
    let mut landed = tree(&scratch.project());
    landed.remove(RECORD).unwrap();
    assert_eq!(recorded(&scratch.record()), digests(&landed));
    assert_eq!(landed, expected(&[HOOKS]));
}

#[test]
fn skill_landing_moves_only_its_own_files_and_stops_at_an_unlisted_folder() {
    let own = String::from_utf8(package(HOOKS)["SKILL.md"].clone()).unwrap();
    for text in [EDIT, &own] {
        let scratch = Scratch::new();
        scratch.write(SKILL_MD, text);
        let before = tree(&scratch.project());
        let out = scratch.install_project();
        assert_code(&out, 2);
        assert!(stderr(&out).contains(SKILL_MD), "{}", stderr(&out));
        assert_eq!(tree(&scratch.project()), before);
    }
}

#[test]
fn skill_landing_moves_only_its_own_files_and_stops_at_an_unlisted_file() {
    let scratch = Scratch::landed();
    let notes = ".agents/skills/exobrain-hooks-setup/notes.md";
    scratch.age(SKILL_MD, "an older release\n");
    scratch.write(notes, "my notes\n");
    let before = tree(&scratch.project());
    let out = scratch.install_project();
    assert_code(&out, 2);
    assert!(stderr(&out).contains(notes), "{}", stderr(&out));
    assert_eq!(tree(&scratch.project()), before);
}

#[test]
fn skill_landing_moves_only_its_own_files_and_refuses_a_newer_record() {
    let scratch = Scratch::landed();
    scratch.edit_record(|record| record["version"] = json!("999.0.0"));
    let before = tree(&scratch.project());
    let out = scratch.install_project();
    assert_code(&out, 2);
    let text = stderr(&out);
    assert!(text.contains("999.0.0"), "{text}");
    assert!(
        text.contains("exobrain skill uninstall --scope project"),
        "{text}"
    );
    assert_eq!(tree(&scratch.project()), before);

    // The way back that the message names.
    assert_code(&scratch.skill(&["uninstall", "--scope", "project"]), 0);
    assert_code(&scratch.install_project(), 0);
    assert_eq!(scratch.record()["version"], env!("CARGO_PKG_VERSION"));
}

/// The pending file of a run that was about to write `files`.
fn pending(files: &BTreeMap<String, Vec<u8>>) -> String {
    let files: BTreeMap<_, _> = digests(files)
        .into_iter()
        .map(|(path, digest)| (path, vec![digest]))
        .collect();
    json!({"schema": 1, "files": files}).to_string()
}

#[test]
fn skill_landing_repairs_a_stopped_run_of_a_first_landing() {
    let scratch = Scratch::new();
    // An older release stopped after one file and half of the next.
    let older = BTreeMap::from([(SKILL_MD.to_owned(), b"an older release\n".to_vec())]);
    scratch.write(PENDING, &pending(&older));
    scratch.write(SKILL_MD, "an older release\n");
    scratch.write(".claude/skills/.exobrain-landing.tmp", "half a fi");
    assert_code(&scratch.install_project(), 0);
    let mut landed = tree(&scratch.project());
    landed.remove(RECORD).unwrap();
    assert_eq!(landed, expected(&[HOOKS]));
}

#[test]
fn skill_landing_repairs_a_stopped_run_of_an_update() {
    let scratch = Scratch::landed();
    let whole = tree(&scratch.project());
    // Another release moved one file, and the record still names the one
    // before it.
    let other = BTreeMap::from([(GATE.to_owned(), b"another release\n".to_vec())]);
    scratch.age(SKILL_MD, "an older release\n");
    scratch.write(GATE, "another release\n");
    scratch.write(PENDING, &pending(&other));
    assert_code(&scratch.install_project(), 0);
    assert_eq!(tree(&scratch.project()), whole);
}

#[test]
fn skill_landing_repairs_a_stopped_run_when_a_write_fails() {
    use std::os::unix::fs::PermissionsExt as _;
    let scratch = Scratch::new();
    let refused = scratch.project().join(".claude/skills");
    std::fs::create_dir_all(&refused).unwrap();
    let mode = |mode| {
        std::fs::set_permissions(&refused, std::fs::Permissions::from_mode(mode)).unwrap();
    };
    mode(0o555);
    let out = scratch.install_project();
    mode(0o755);
    assert_code(&out, 2);
    let text = stderr(&out);
    assert!(text.contains("repairs it"), "{text}");
    assert!(text.contains(GATE), "{text}");
    assert!(!text.lines().next().unwrap().contains(SKILL_MD), "{text}");
    assert!(!scratch.exists(RECORD));
    assert!(scratch.exists(PENDING));
    assert_code(&scratch.install_project(), 0);
    let mut landed = tree(&scratch.project());
    landed.remove(RECORD).unwrap();
    assert_eq!(landed, expected(&[HOOKS]));
}

#[test]
fn skill_landing_repairs_a_stopped_run_through_uninstall() {
    let scratch = Scratch::new();
    scratch.write(PENDING, &pending(&expected(&[HOOKS])));
    let text = String::from_utf8(expected(&[HOOKS])[GATE].clone()).unwrap();
    scratch.write(GATE, &text);
    assert_code(&scratch.skill(&["uninstall", "--scope", "project"]), 0);
    assert!(tree(&scratch.project()).is_empty());
}

#[test]
fn skill_landing_stays_in_its_target_at_a_link_out_of_it() {
    for link in [".claude", ".claude/skills", ".agents/skills", ".exobrain"] {
        let scratch = Scratch::new();
        let outside = scratch.root().join("outside");
        std::fs::create_dir(&outside).unwrap();
        let path = scratch.project().join(link);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        symlink(&outside, &path).unwrap();
        let out = scratch.install_project();
        assert_code(&out, 2);
        assert!(stderr(&out).contains("outside"), "{}", stderr(&out));
        assert!(tree(&outside).is_empty(), "{link}");
        assert_eq!(tree(&scratch.project()).len(), 1, "{link}");
    }
}

#[test]
fn skill_landing_stays_in_its_target_at_a_link_in_a_skill_folder() {
    let scratch = Scratch::landed();
    // The folder moved out of the project, and a link took its place.
    let folder = scratch
        .project()
        .join(".agents/skills/exobrain-hooks-setup/references");
    let outside = scratch.root().join("outside");
    std::fs::rename(&folder, &outside).unwrap();
    symlink(&outside, &folder).unwrap();
    let before = tree(&outside);
    assert_code(&scratch.install_project(), 2);
    assert_code(&scratch.skill(&["uninstall", "--scope", "project"]), 1);
    assert_eq!(tree(&outside), before);
    assert!(folder.is_symlink());
}

#[test]
fn skill_landing_stays_in_its_target_at_a_path_of_the_record() {
    let scratch = Scratch::landed();
    let outside = scratch.root().join("outside.md");
    std::fs::write(&outside, EDIT).unwrap();
    for path in [
        "../outside.md",
        ".claude/skills/exobrain-hooks-setup/../../../../outside.md",
        "README.md",
    ] {
        scratch.edit_record(|record| {
            record["skills"] = json!({HOOKS: {path: digest(EDIT.as_bytes())}});
        });
        for args in [
            &["install", "--scope", "project", HOOKS][..],
            &["uninstall", "--scope", "project"],
        ] {
            assert_code(&scratch.skill(args), 2);
        }
        assert!(outside.exists());
    }
}

#[test]
fn skill_landing_stays_in_its_target_with_one_root_linked_to_the_other() {
    let scratch = Scratch::new();
    std::fs::create_dir_all(scratch.project().join(".agents/skills")).unwrap();
    std::fs::create_dir(scratch.project().join(".claude")).unwrap();
    symlink(
        "../.agents/skills",
        scratch.project().join(".claude/skills"),
    )
    .unwrap();
    assert_code(&scratch.install_project(), 0);
    scratch.age(GATE, "an older release\n");
    let twin = GATE.replace(".agents", ".claude");
    scratch.age(&twin, "an older release\n");
    assert_code(&scratch.install_project(), 0);
    assert_ne!(scratch.read(&twin), "an older release\n");
    assert_code(&scratch.skill(&["uninstall", "--scope", "project"]), 0);
    assert_eq!(tree(&scratch.project()).len(), 1);
}

#[test]
fn skill_landing_uninstalls_only_its_own_files() {
    let scratch = Scratch::landed();
    let notes = ".agents/skills/exobrain-hooks-setup/notes.md";
    scratch.write(GATE, EDIT);
    scratch.write(notes, "my notes\n");
    scratch.write(".claude/skills/mine/SKILL.md", EDIT);
    let out = scratch.skill(&["uninstall", "--scope", "project"]);
    assert_code(&out, 1);
    assert!(stderr(&out).contains(GATE), "{}", stderr(&out));
    let left: Vec<String> = tree(&scratch.project()).into_keys().collect();
    assert_eq!(left, [notes, GATE, ".claude/skills/mine/SKILL.md"]);
    assert!(!scratch.exists(".claude/skills/exobrain-hooks-setup"));
}

#[test]
fn skill_landing_uninstalls_only_its_own_files_in_each_scope() {
    let scratch = Scratch::landed();
    assert_code(&scratch.skill(&["install", "--scope", "host"]), 0);
    let project = tree(&scratch.project());
    assert_code(&scratch.skill(&["uninstall", "--scope", "host"]), 0);
    assert!(tree(&scratch.home()).is_empty());
    assert!(!scratch.host_record().exists());
    assert_eq!(tree(&scratch.project()), project);
    assert_code(&scratch.skill(&["uninstall", "--scope", "project"]), 0);
    assert!(tree(&scratch.project()).is_empty());
    assert!(!scratch.exists(".exobrain"));
    assert_code(&scratch.skill(&["uninstall", "--scope", "project"]), 0);
}

#[test]
fn skill_landing_warns_about_the_other_scope() {
    let scratch = Scratch::landed();
    let out = scratch.skill(&["install", "--scope", "host"]);
    assert_code(&out, 0);
    let text = stderr(&out);
    assert!(text.contains(&format!("warning: {HOOKS}")), "{text}");
    assert!(!text.contains(CLEAN_ROOM), "{text}");
    let out = scratch.install_project();
    assert_code(&out, 0);
    let text = stderr(&out);
    assert!(text.contains(&format!("warning: {HOOKS}")), "{text}");
    assert_eq!(text.lines().count(), 1, "{text}");
}

#[test]
fn skill_landing_refuses_an_unreadable_record() {
    for (text, reason) in [
        ("{", "does not parse"),
        ("{\"schema\": 2}", "schema 2"),
        ("{\"schema\": 1}", "does not parse"),
    ] {
        let scratch = Scratch::landed();
        scratch.write(RECORD, text);
        let before = tree(&scratch.project());
        for args in [
            &["install", "--scope", "project", HOOKS][..],
            &["uninstall", "--scope", "project"],
        ] {
            let out = scratch.skill(args);
            assert_code(&out, 2);
            assert!(stderr(&out).contains(reason), "{}", stderr(&out));
        }
        assert_eq!(tree(&scratch.project()), before);
    }
}

#[test]
fn skill_landing_runs_one_at_a_time() {
    let scratch = Scratch::new();
    let lock = std::fs::File::open(scratch.project()).unwrap();
    lock.lock().unwrap();
    let out = scratch.install_project();
    assert_code(&out, 2);
    assert!(stderr(&out).contains("holds the lock"), "{}", stderr(&out));
    lock.unlock().unwrap();
    assert_code(&scratch.install_project(), 0);
}

/// Start of the line about an old host landing.
const OLD: &str = "exobrain: the skills in the home are from exobrain ";

/// A scratch folder whose `path` holds `git` and a `gh` that does nothing.
fn with_tools() -> Scratch {
    let scratch = Scratch::new();
    let path = scratch.root().join("path");
    std::fs::create_dir(&path).unwrap();
    for (name, tool) in [("git", "git"), ("gh", "true")] {
        symlink(support::which(tool).unwrap(), path.join(name)).unwrap();
    }
    scratch
}

/// Run any command of `exobrain` with those tools alone.
fn exobrain(scratch: &Scratch, cwd: &Path, args: &[&str]) -> Output {
    assert_cmd::Command::cargo_bin("exobrain")
        .unwrap()
        .current_dir(cwd)
        .env_clear()
        .env("HOME", scratch.home())
        .env("PATH", scratch.root().join("path"))
        .env("XDG_STATE_HOME", scratch.root().join("state"))
        .env("XDG_DATA_HOME", scratch.root().join("data"))
        .env("XDG_CONFIG_HOME", scratch.root().join("config"))
        .env("XDG_CACHE_HOME", scratch.root().join("cache"))
        .env("EXOBRAIN_STORE_GUARD", "0")
        .args(args)
        .output()
        .unwrap()
}

/// Land on the host, and make the record name `version`.
fn land_on_the_host(scratch: &Scratch, version: &str) {
    assert_code(&scratch.skill(&["install", "--scope", "host"]), 0);
    let path = scratch.host_record();
    let mut record: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    record["version"] = json!(version);
    std::fs::write(&path, record.to_string()).unwrap();
}

#[test]
fn skill_landing_names_an_old_host_landing() {
    let running = env!("CARGO_PKG_VERSION");
    let line = format!(
        "{OLD}0.1.0, and this is {running}; if the host runs {running}, \
        run `exobrain skill install --scope host`\n"
    );
    let scratch = with_tools();
    land_on_the_host(&scratch, running);
    let commands: [&[&str]; 5] = [
        &["skill", "list"],
        &["skill", "view", "no-such-skill"],
        &["doctor"],
        &["host-check"],
        &["outdated"],
    ];
    let run = |args: &[&str]| exobrain(&scratch, &scratch.project(), args);
    let current = commands.map(|args| {
        // The first run of `outdated` also fills its cache.
        run(args);
        run(args)
    });
    land_on_the_host(&scratch, "0.1.0");
    let before = tree(&scratch.root());
    for (args, current) in commands.into_iter().zip(current) {
        let old = run(args);
        assert_eq!(stderr(&old), line.clone() + &stderr(&current), "{args:?}");
        assert_eq!(old.stdout, current.stdout, "{args:?}");
        assert_eq!(old.status.code(), current.status.code(), "{args:?}");
    }
    assert_eq!(tree(&scratch.root()), before, "no command changes a file");
}

#[test]
fn skill_landing_names_an_old_host_landing_and_no_other_state() {
    let scratch = with_tools();
    let silent = |state: &str| {
        let out = exobrain(&scratch, &scratch.project(), &["skill", "list"]);
        assert_code(&out, 0);
        assert_eq!(stderr(&out), "", "{state}");
    };
    silent("no record");
    for version in [env!("CARGO_PKG_VERSION"), "999.0.0"] {
        land_on_the_host(&scratch, version);
        silent(version);
        std::fs::remove_file(scratch.host_record()).unwrap();
        std::fs::remove_dir_all(scratch.home()).unwrap();
        std::fs::create_dir(scratch.home()).unwrap();
    }
    for broken in ["{", r#"{"schema": 9, "version": "0.1.0", "skills": {}}"#] {
        std::fs::write(scratch.host_record(), broken).unwrap();
        silent(broken);
    }
    std::fs::remove_file(scratch.host_record()).unwrap();
    assert_code(&scratch.install_project(), 0);
    scratch.edit_record(|record| record["version"] = json!("0.1.0"));
    silent("an old landing in the project");
}

#[test]
fn skill_landing_names_an_old_host_landing_except_in_some_commands() {
    let scratch = with_tools();
    land_on_the_host(&scratch, "0.1.0");
    let project = scratch.project();
    let run = |cwd: &Path, args: &[&str]| stderr(&exobrain(&scratch, cwd, args));
    assert_eq!(run(&project, &["git-save", "run", "--", "status"]), "");
    assert_eq!(run(&project, &["store-guard", "--daily"]), "");
    for args in [
        &["completion", "bash"][..],
        &["man"],
        &["deny-scan"],
        &["skill", "install", "--scope", "project", HOOKS],
        &["skill", "uninstall", "--scope", "project"],
        &["skill", "install", "--scope", "host"],
        &["uninstall"],
        &["uninstall", "--yes"],
    ] {
        if args == ["uninstall"] {
            land_on_the_host(&scratch, "0.1.0");
        }
        let text = run(&project, args);
        assert!(!text.contains(OLD), "{args:?}: {text}");
    }
}

#[test]
fn skill_landing_names_an_old_host_landing_only_without_json() {
    let scratch = with_tools();
    land_on_the_host(&scratch, "0.1.0");
    let home = scratch.home();
    for args in [
        &["git-save", "list", "--json"],
        &["store-guard", "--json"][..],
    ] {
        let out = exobrain(&scratch, &home, args);
        let error: Value = serde_json::from_str(&stderr(&out)).unwrap();
        assert_eq!(error["kind"], "NotARepository", "{args:?}");
    }
    let doctor = exobrain(&scratch, &scratch.project(), &["doctor", "--json"]);
    assert_eq!(stderr(&doctor), "");
    let report: Value = serde_json::from_slice(&doctor.stdout).unwrap();
    assert!(report.is_object(), "{report}");
}
