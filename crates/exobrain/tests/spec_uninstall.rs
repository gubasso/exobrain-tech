//! The list of created files and the uninstall script, in a scratch home.
//! `_docs/specs/SPEC-uninstall.md` owns the rules.

#![allow(
    clippy::unwrap_used,
    clippy::panic,
    reason = "a test aborts on a broken fixture"
)]

mod support;

use std::collections::{BTreeMap, BTreeSet};
use std::io::Write as _;
use std::os::unix::fs::{PermissionsExt as _, symlink};
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use sha2::{Digest as _, Sha256};
use support::scratch::{Scratch, read, stderr_of, stdout_of, write};

const SKILL: &str = ".claude/skills/exobrain-hooks-setup/SKILL.md";
const LIST: &str = ".local/state/exobrain/created-files";
const RECORD: &str = ".local/state/exobrain/skills.json";
const SCRIPT: &str = ".local/share/exobrain/uninstall.sh";
const GIT: &str = ".local/share/exobrain/git-save/bin/git";
const USER_FILE: &str = ".config/exobrain/git-save.toml";
const TEMPLATE: &str = "../../programming/cli-design/templates/uninstall/uninstall.sh";
const SAVES: &str = ".local/state/exobrain/git-save";
const EDIT: &str = "an edit of a person\n";

/// The tools that the script calls, and no package manager.
const TOOLS: [&str; 10] = [
    "awk",
    "bash",
    "env",
    "grep",
    "head",
    "readlink",
    "rm",
    "rmdir",
    "sed",
    "sha256sum",
];

/// A home whose XDG folders are the default ones, because the script deletes
/// nothing outside the home.
struct Host {
    scratch: Scratch,
    /// The value of `HOME`.
    home: PathBuf,
}

impl Host {
    fn new() -> Self {
        let scratch = Scratch::new();
        let home = scratch.root().join("home");
        let tools = scratch.root().join("tools");
        std::fs::create_dir(&tools).unwrap();
        for tool in TOOLS {
            symlink(support::which(tool).unwrap(), tools.join(tool)).unwrap();
        }
        Self { scratch, home }
    }

    /// A home with the skills in it.
    fn landed() -> Self {
        let host = Self::new();
        host.exits(0, &["skill", "install", "--scope", "host"]);
        host
    }

    fn at(&self, path: &str) -> PathBuf {
        self.home.join(path)
    }

    fn command(&self, program: &Path) -> Command {
        let mut command = self.scratch.command(program, &self.scratch.root());
        command.env("HOME", &self.home);
        for name in ["XDG_STATE_HOME", "XDG_DATA_HOME", "XDG_CONFIG_HOME"] {
            command.env_remove(name);
        }
        command
    }

    #[track_caller]
    fn exits(&self, code: i32, args: &[&str]) -> Output {
        let mut command = self.command(assert_cmd::cargo::cargo_bin!("exobrain"));
        let out = command.args(args).output().unwrap();
        assert_eq!(out.status.code(), Some(code), "{args:?}: {out:?}");
        out
    }

    /// A repository in the home with this number of saves, and its parallel
    /// repository.
    fn saved(&self, name: &str, saves: usize) -> (PathBuf, PathBuf) {
        let repo = self.scratch.repo(name);
        for number in 0..saves {
            write(&repo.join("README.md"), &format!("save {number}\n"));
            self.git_save(&repo, &["create"]);
        }
        let store = self.git_save(&repo, &["path"]);
        (repo, PathBuf::from(store.trim_end()))
    }

    #[track_caller]
    fn git_save(&self, dir: &Path, args: &[&str]) -> String {
        let mut command = self.command(assert_cmd::cargo::cargo_bin!("exobrain"));
        command.current_dir(dir).arg("git-save").args(args);
        let out = command.output().unwrap();
        assert!(out.status.success(), "{args:?}: {out:?}");
        stdout_of(&out)
    }

    /// A home with the skills and the automatic save.
    fn whole() -> Self {
        let host = Self::landed();
        let folder = host.home.to_str().unwrap();
        host.exits(0, &["git-save", "setup", "--yes", "--folder", folder]);
        host
    }

    /// Install the program where the script finds it. No tool owns it.
    fn with_program(&self) -> PathBuf {
        let program = self.at("bin/exobrain");
        std::fs::create_dir_all(program.parent().unwrap()).unwrap();
        symlink(assert_cmd::cargo::cargo_bin!("exobrain"), &program).unwrap();
        program
    }

    /// Run the uninstall script with a yes. `PATH` holds only its tools, and
    /// the program where [`Host::with_program`] put it.
    fn run_script(&self) -> Output {
        let mut command = self.command(&self.scratch.root().join("tools/bash"));
        let path = [self.at("bin"), self.scratch.root().join("tools")];
        command
            .env("PATH", std::env::join_paths(path).unwrap())
            .arg(self.at(SCRIPT))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let mut child = command.spawn().unwrap();
        child.stdin.take().unwrap().write_all(b"y\n").unwrap();
        child.wait_with_output().unwrap()
    }

    /// The list, as the checksum of each path.
    fn list(&self) -> BTreeMap<String, String> {
        let text = read(self.at(LIST));
        let line = |line: &str| {
            let (sum, path) = line.split_once("  ").unwrap();
            (path.to_owned(), sum.to_owned())
        };
        text.lines().map(line).collect()
    }

    /// Each file of the home with its checksum.
    fn files(&self) -> BTreeMap<String, String> {
        let mut files = BTreeMap::new();
        let mut folders = vec![self.home.clone()];
        while let Some(folder) = folders.pop() {
            for entry in std::fs::read_dir(folder).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    folders.push(path);
                } else {
                    let sum = sum(&std::fs::read(&path).unwrap());
                    files.insert(path.to_str().unwrap().to_owned(), sum);
                }
            }
        }
        files
    }

    /// The paths of the home, as a set to compare.
    fn left(&self) -> BTreeSet<PathBuf> {
        self.files().into_keys().map(PathBuf::from).collect()
    }
}

fn sum(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    digest
        .iter()
        .fold(String::new(), |hex, byte| format!("{hex}{byte:02x}"))
}

/// VERIFIES uninstall:the-list-names-each-created-file
#[test]
fn uninstall_the_list_names_each_created_file() {
    let host = Host::new();
    let first = host.exits(0, &["skill", "install", "--scope", "host"]);
    let mut created = host.files();
    // The list names neither itself nor the record.
    for path in [LIST, RECORD] {
        assert_eq!(stdout_of(&first).contains(path), path == LIST);
        created.remove(host.at(path).to_str().unwrap()).unwrap();
    }
    assert_eq!(host.list(), created);
    assert!(created.contains_key(host.at(SKILL).to_str().unwrap()));
    assert!(created.contains_key(host.at(SCRIPT).to_str().unwrap()));

    let times = || {
        [LIST, SCRIPT].map(|path| {
            let about = std::fs::metadata(host.at(path)).unwrap();
            about.modified().unwrap()
        })
    };
    let before = times();
    let second = host.exits(0, &["skill", "install", "--scope", "host"]);
    assert_eq!(times(), before);
    assert!(!stdout_of(&second).contains("write "), "{second:?}");
}

/// VERIFIES uninstall:the-list-names-each-created-file
#[test]
fn uninstall_the_list_names_each_created_file_after_an_edit() {
    let host = Host::landed();
    let path = host.at(SKILL).to_str().unwrap().to_owned();
    let own = host.list()[&path].clone();
    write(&host.at(SKILL), EDIT);
    host.exits(1, &["skill", "install", "--scope", "host"]);
    assert_eq!(host.list()[&path], own);

    host.exits(1, &["skill", "uninstall", "--scope", "host"]);
    let script = host.at(SCRIPT).to_str().unwrap().to_owned();
    let script_sum = sum(&std::fs::read(&script).unwrap());
    let expected = BTreeMap::from([(path, own), (script, script_sum)]);
    assert_eq!(host.list(), expected);
}

/// VERIFIES uninstall:the-list-names-each-created-file
#[test]
fn uninstall_the_list_names_each_created_file_of_the_automatic_save() {
    let host = Host::new();
    let folder = host.home.to_str().unwrap();
    let on = ["git-save", "setup", "--yes", "--folder", folder];
    let off = ["git-save", "setup", "--yes", "--remove"];
    host.exits(0, &on);
    let sums = |paths: &[&str]| -> BTreeMap<String, String> {
        let files = host.files();
        let paths = paths.iter().map(|path| host.at(path));
        let line = |path: PathBuf| files.get_key_value(path.to_str().unwrap()).unwrap();
        paths
            .map(line)
            .map(|(path, sum)| (path.clone(), sum.clone()))
            .collect()
    };
    assert_eq!(host.list(), sums(&[GIT, SCRIPT]));
    assert!(host.at(USER_FILE).is_file());

    // A script with no list, and a second run with nothing to do.
    std::fs::remove_file(host.at(LIST)).unwrap();
    host.exits(0, &on);
    assert_eq!(host.list(), sums(&[GIT, SCRIPT]));
    let time = || std::fs::metadata(host.at(LIST)).unwrap().modified();
    let before = (host.files(), time().unwrap());
    host.exits(0, &on);
    assert_eq!((host.files(), time().unwrap()), before);

    // `--local` keeps the script, and then its line stays.
    let project = host.scratch.repo("home/project");
    let mut local = host.command(assert_cmd::cargo::cargo_bin!("exobrain"));
    local.current_dir(project).args(off).arg("--local");
    assert!(local.output().unwrap().status.success());
    assert_eq!(host.list(), sums(&[GIT, SCRIPT]));

    host.exits(0, &["skill", "install", "--scope", "host"]);
    let mut rest = host.list();
    host.exits(0, &off);
    rest.remove(host.at(GIT).to_str().unwrap()).unwrap();
    assert_eq!(host.list(), rest);
    assert!(host.at(SCRIPT).is_file());
}

/// VERIFIES uninstall:the-list-names-each-created-file
#[test]
fn uninstall_the_list_names_each_created_file_of_two_runs_at_once() {
    let host = Host::new();
    let state = host.at(".local/state/exobrain");
    std::fs::create_dir_all(&state).unwrap();
    let lock = std::fs::File::open(&state).unwrap();
    lock.lock().unwrap();
    let folder = host.home.to_str().unwrap();
    let calls = [
        &["skill", "install", "--scope", "host"][..],
        &["git-save", "setup", "--yes", "--folder", folder],
    ];
    let runs = calls.map(|args| {
        let mut command = host.command(assert_cmd::cargo::cargo_bin!("exobrain"));
        command.args(args).stdout(Stdio::null()).spawn().unwrap()
    });
    // Each run read the list before it wrote its own last file.
    support::wait_for(&host.at(RECORD));
    support::wait_for(&host.at(USER_FILE));
    assert!(!host.at(LIST).exists());
    lock.unlock().unwrap();
    for mut run in runs {
        assert!(run.wait().unwrap().success());
    }
    let mut created = host.files();
    for path in [LIST, RECORD, USER_FILE] {
        created.remove(host.at(path).to_str().unwrap()).unwrap();
    }
    assert_eq!(host.list(), created);
}

/// VERIFIES uninstall:the-list-names-each-created-file
#[test]
fn uninstall_the_list_names_each_created_file_of_an_old_landing() {
    let host = Host::landed();
    let whole = host.list();
    for path in [LIST, SCRIPT] {
        std::fs::remove_file(host.at(path)).unwrap();
    }
    host.exits(0, &["skill", "install", "--scope", "host"]);
    assert_eq!(host.list(), whole);

    // With no list, a removal makes none.
    for path in [LIST, SCRIPT] {
        std::fs::remove_file(host.at(path)).unwrap();
    }
    host.exits(0, &["skill", "uninstall", "--scope", "host"]);
    assert!(host.left().is_empty(), "{:?}", host.left());
}

/// VERIFIES uninstall:the-list-names-each-created-file
#[test]
fn uninstall_the_list_names_each_created_file_and_keeps_other_lines() {
    let host = Host::landed();
    let other = host.at("other");
    write(&other, "another part\n");
    let line = |path: &Path| format!("{}  {}\n", sum(b"another part\n"), path.display());
    let text = read(host.at(LIST)) + &line(&other) + &line(&host.at("absent"));
    write(&host.at(LIST), &text);
    host.exits(0, &["skill", "uninstall", "--scope", "host"]);
    let left: Vec<PathBuf> = host.list().into_keys().map(PathBuf::from).collect();
    assert_eq!(left, [host.at(SCRIPT), other]);
}

/// VERIFIES uninstall:the-list-names-each-created-file
#[test]
fn uninstall_the_list_names_each_created_file_or_the_run_stops() {
    let host = Host::landed();
    for broken in ["no checksum\n", "\n", "00  /a\n"] {
        write(&host.at(LIST), broken);
        let before = host.files();
        for verb in ["install", "uninstall"] {
            let out = host.exits(2, &["skill", verb, "--scope", "host"]);
            assert!(stderr_of(&out).contains(LIST), "{out:?}");
        }
        assert_eq!(host.files(), before);
    }
}

/// VERIFIES uninstall:the-list-names-each-created-file
#[test]
fn uninstall_the_list_names_each_created_file_of_the_host_only() {
    let host = Host::new();
    let project = host.scratch.repo("project");
    let mut install = host.command(assert_cmd::cargo::cargo_bin!("exobrain"));
    install.current_dir(project);
    install.args(["skill", "install", "--scope", "project"]);
    let out = install.arg("exobrain-hooks-setup").output().unwrap();
    assert!(out.status.success(), "{out:?}");
    assert!(host.left().is_empty(), "{:?}", host.left());
}

/// VERIFIES uninstall:the-script-comes-from-the-template
#[test]
fn uninstall_the_script_comes_from_the_template() {
    let host = Host::landed();
    let mode = std::fs::metadata(host.at(SCRIPT)).unwrap().permissions();
    assert_eq!(mode.mode() & 0o700, 0o700);
    let template = read(Path::new(env!("CARGO_MANIFEST_DIR")).join(TEMPLATE));
    let script = read(host.at(SCRIPT));
    assert_eq!(script.lines().count(), template.lines().count());
    let changed: Vec<_> = script
        .lines()
        .zip(template.lines())
        .filter(|(new, old)| new != old)
        .collect();
    assert_eq!(changed, [("name='exobrain'", "name='{{name}}'")]);

    write(&host.at(SKILL), EDIT);
    let out = host.run_script();
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    let named = format!("This file stays: {}", host.at(SKILL).display());
    assert!(stdout_of(&out).contains(&named), "{out:?}");
    // The record of the skills is in no list, so only the program deletes it.
    let expected = [host.at(SKILL), host.at(RECORD)];
    assert_eq!(host.left(), BTreeSet::from(expected));
}

/// VERIFIES uninstall:the-script-comes-from-the-template
#[test]
fn uninstall_the_script_comes_from_the_template_with_a_linked_home() {
    let mut host = Host::new();
    let link = host.scratch.root().join("link");
    symlink(&host.home, &link).unwrap();
    host.home = link;
    host.exits(0, &["skill", "install", "--scope", "host"]);
    let out = host.run_script();
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert_eq!(host.left(), BTreeSet::from([host.at(RECORD)]), "{out:?}");
}

/// VERIFIES uninstall:the-script-comes-from-the-template
#[test]
fn uninstall_the_script_comes_from_the_template_after_an_update() {
    let host = Host::landed();
    let current = read(host.at(SCRIPT));
    let older = "the script of an older release\n";
    let list = read(host.at(LIST));
    write(&host.at(SCRIPT), older);
    let old_list = list.replace(&sum(current.as_bytes()), &sum(older.as_bytes()));
    write(&host.at(LIST), &old_list);
    host.exits(0, &["skill", "install", "--scope", "host"]);
    assert_eq!(read(host.at(SCRIPT)), current);
    assert_eq!(read(host.at(LIST)), list);

    // An edited one stays, whether a list names it or not.
    write(&host.at(SCRIPT), EDIT);
    for is_listed in [true, false] {
        if !is_listed {
            std::fs::remove_file(host.at(LIST)).unwrap();
        }
        let out = host.exits(1, &["skill", "install", "--scope", "host"]);
        assert!(stderr_of(&out).contains(SCRIPT), "{out:?}");
        assert_eq!(read(host.at(SCRIPT)), EDIT);
        let path = host.at(SCRIPT).to_str().unwrap().to_owned();
        let own = is_listed.then(|| sum(current.as_bytes()));
        assert_eq!(host.list().get(&path), own.as_ref());
    }
}

/// VERIFIES uninstall:the-command-calls-the-two-parts
#[test]
fn uninstall_the_command_calls_the_two_parts() {
    let host = Host::whole();
    write(&host.at(SKILL), EDIT);
    let user_file = read(host.at(USER_FILE)) + "# mine\n";
    write(&host.at(USER_FILE), &user_file);
    let before = host.files();
    let out = host.exits(2, &["uninstall"]);
    assert!(stderr_of(&out).contains("--yes"), "{out:?}");
    let shown = stdout_of(&out);
    for path in [GIT, ".agents/skills/exobrain-hooks-setup/SKILL.md"] {
        assert!(shown.contains(path), "{path}: {shown}");
    }
    assert_eq!(host.files(), before);

    let expected = [LIST, SCRIPT, SKILL, USER_FILE].map(|path| host.at(path));
    for _ in 0..2 {
        let out = host.exits(0, &["uninstall", "--yes"]);
        assert_eq!(host.left(), BTreeSet::from(expected.clone()));
        assert_eq!(read(host.at(USER_FILE)), user_file);
        let listed: Vec<_> = host.list().into_keys().map(PathBuf::from).collect();
        assert_eq!(listed, [host.at(SKILL), host.at(SCRIPT)]);
        assert!(stdout_of(&out).contains(USER_FILE), "{out:?}");
    }
    // Nothing is left to remove, so the command asks nothing.
    host.exits(0, &["uninstall"]);
    let named = host.exits(0, &["uninstall", "--help"]);
    assert!(stdout_of(&named).contains("\n    3  "), "{named:?}");
}

/// VERIFIES uninstall:the-command-calls-the-two-parts
#[test]
fn uninstall_the_command_calls_the_two_parts_after_a_fault_in_one() {
    // An unedited user file goes too, and the other part has a fault.
    let host = Host::whole();
    write(&host.at(RECORD), "{");
    let out = host.exits(2, &["uninstall", "--yes"]);
    assert!(stderr_of(&out).contains(RECORD), "{out:?}");
    assert!(!host.at(GIT).exists() && !host.at(USER_FILE).exists());
    assert!(host.at(SKILL).exists());

    let host = Host::whole();
    let folder = host.at(USER_FILE).parent().unwrap().to_path_buf();
    let mode = |mode| {
        std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(mode)).unwrap();
    };
    mode(0o555);
    let out = host.exits(2, &["uninstall", "--yes"]);
    mode(0o755);
    assert!(stderr_of(&out).contains(USER_FILE), "{out:?}");
    assert!(!host.at(GIT).exists() && !host.at(SKILL).exists());
}

/// VERIFIES uninstall:the-command-calls-the-two-parts
#[test]
fn uninstall_the_command_calls_the_two_parts_for_the_script() {
    let host = Host::whole();
    let program = host.with_program();
    write(&host.at(SKILL), EDIT);
    let repo = host.scratch.full_repo("repo");
    host.git_save(&repo, &["create"]);
    let out = host.run_script();
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(!stderr_of(&out).contains("failed"), "{out:?}");
    let saves = host.at(SAVES);
    let left: Vec<_> = host
        .left()
        .into_iter()
        .filter(|path| !path.starts_with(&saves))
        .collect();
    assert_eq!(left, [host.at(SKILL), program]);
    assert!(saves.read_dir().unwrap().next().is_some());
    assert!(stdout_of(&out).contains(saves.to_str().unwrap()), "{out:?}");
}

/// VERIFIES uninstall:the-script-git-goes-first
#[test]
fn uninstall_the_script_git_goes_first() {
    let host = Host::whole();
    let edited = read(host.at(GIT)) + "# mine\n";
    write(&host.at(GIT), &edited);
    host.with_program();
    let before = host.files();
    let state = host.at(".local/state/exobrain");
    let mode = |mode| {
        std::fs::set_permissions(&state, std::fs::Permissions::from_mode(mode)).unwrap();
    };
    mode(0o555);
    let command = host.exits(3, &["uninstall", "--yes"]);
    let script = host.run_script();
    mode(0o755);
    assert_eq!(script.status.code(), Some(1), "{script:?}");
    for out in [command, script] {
        let error = stderr_of(&out);
        assert!(error.contains("the edited script cannot move"), "{error}");
        assert!(error.contains("Permission denied"), "{error}");
    }
    assert_eq!(host.files(), before);

    // With a state folder that takes the file, the script finishes.
    let out = host.run_script();
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(!host.at(GIT).exists() && !host.at(SKILL).exists());
    let moved = host.at(".local/state/exobrain/edited-git");
    assert_eq!(read(&moved), edited);
    assert!(stdout_of(&out).contains(moved.to_str().unwrap()), "{out:?}");
}

/// VERIFIES uninstall:the-script-git-goes-first
#[test]
fn uninstall_the_script_git_goes_first_or_another_file_stays() {
    let host = Host::whole();
    write(
        &host.at(GIT),
        "#!/bin/sh\nexec exobrain git-save run -- \"$@\"\n",
    );
    let before = host.files();
    for args in [&["uninstall"][..], &["uninstall", "--yes"]] {
        let error = stderr_of(&host.exits(3, args));
        assert!(error.contains(host.at(GIT).to_str().unwrap()), "{error}");
        assert!(error.contains("move it away"), "{error}");
        assert_eq!(host.files(), before);
    }
}

/// VERIFIES uninstall:the-output-names-what-stays
#[test]
fn uninstall_the_output_names_what_stays() {
    let mut host = Host::new();
    host.home = host.scratch.root().join("a home");
    std::fs::create_dir(&host.home).unwrap();
    let out = stdout_of(&host.exits(0, &["uninstall", "--yes"]));
    assert_eq!(out, "");

    let saves = host.at(SAVES);
    write(&saves.join("foo.git/HEAD"), "a save\n");
    let beside = host.at(".local/state/exobrain/edited-git");
    write(&beside, EDIT);
    let other = saves.join("notes.txt");
    write(&other, EDIT);
    // The program names only these two, and leaves them.
    let units = host.at(".config/systemd/user");
    let names = [
        "exobrain-git-save-prune.timer",
        "exobrain-git-save-prune.service",
    ];
    for name in names.iter().chain(&["another.timer"]) {
        write(&units.join(name), "[Unit]\n");
    }
    let before = host.files();
    let out = stdout_of(&host.exits(0, &["uninstall", "--yes"]));
    assert_eq!(host.files(), before);
    for path in [&beside, &other] {
        assert!(out.contains(path.to_str().unwrap()), "{out}");
    }
    for name in names {
        assert!(out.contains(units.join(name).to_str().unwrap()), "{out}");
        let line = format!("systemctl --user disable --now {name}\n");
        assert!(out.contains(&line), "{out}");
    }
    assert!(!out.contains("another.timer"), "{out}");

    let (_, line) = out.split_once("rm -rf ").unwrap();
    let line = format!("rm -rf {}", line.lines().next().unwrap());
    let mut shell = host.command(&host.scratch.root().join("tools/bash"));
    shell.env("PATH", host.scratch.root().join("tools"));
    assert!(shell.args(["-c", &line]).status().unwrap().success());
    assert!(!saves.exists());
    assert!(beside.exists() && units.join(names[0]).exists());
}

/// The line of `project` in an output.
#[track_caller]
fn line_of<'a>(out: &'a str, project: &Path) -> &'a str {
    let project = project.to_str().unwrap();
    let mut lines = out.lines().filter(|line| line.starts_with(project));
    lines.next().unwrap_or_else(|| panic!("{project}: {out}"))
}

/// VERIFIES uninstall:delete-saves-takes-them-all
#[test]
fn uninstall_delete_saves_takes_them_all() {
    let host = Host::whole();
    let (here, first) = host.saved("here", 3);
    let (gone, second) = host.saved("gone", 1);
    let (_, broken) = host.saved("broken", 1);
    std::fs::rename(&gone, host.scratch.root().join("elsewhere")).unwrap();
    std::fs::remove_file(broken.join("description")).unwrap();
    // No policy counts, and an error in the user file stops nothing.
    let file = "[prune]\ngone = false\nkeep = \"all\"\n";
    write(&host.at(USER_FILE), file);
    let before = host.files();

    let out = host.exits(2, &["uninstall", "--delete-saves"]);
    assert!(stderr_of(&out).contains("--yes"), "{out:?}");
    assert_eq!(host.files(), before);
    let all = host.exits(2, &["uninstall", "--yes", "--delete-saves"]);
    for out in [&out, &all].map(stdout_of) {
        // The plan comes before each other line.
        let plan = out.split(GIT).next().unwrap();
        let line = line_of(plan, &here);
        assert!(line.contains("3 saves") && line.contains("MB"), "{line}");
        assert!(!line.contains("gone"), "{line}");
        let line = line_of(plan, &gone);
        assert!(line.contains("1 save,") && line.contains("gone"), "{line}");
        assert!(plan.contains("only copy"), "{plan}");
        assert!(plan.contains(broken.to_str().unwrap()), "{plan}");
    }
    assert!(!first.exists() && !second.exists() && broken.exists());
    let error = stderr_of(&all);
    assert!(error.contains(broken.to_str().unwrap()), "{error}");
    assert!(!error.contains(here.to_str().unwrap()), "{error}");
    assert!(stdout_of(&all).contains("rm -rf "), "{all:?}");
    assert!(!host.at(GIT).exists() && !host.at(SKILL).exists());
    assert_eq!(read(host.at(USER_FILE)), file);

    let help = stdout_of(&host.exits(0, &["uninstall", "--help"]));
    for word in ["keep", "older_than", "gone = false"] {
        assert!(help.contains(word), "{word}: {help}");
    }
}

/// VERIFIES uninstall:delete-saves-takes-them-all
#[test]
fn uninstall_delete_saves_takes_them_all_and_no_other_file() {
    let host = Host::whole();
    let edited = read(host.at(GIT)) + "# mine\n";
    write(&host.at(GIT), &edited);
    let (_, store) = host.saved("foo", 1);
    // A stopped `prune` left this one.
    write(&host.at(SAVES).join("bar.deleted/HEAD"), "a rest\n");
    let other = host.at(SAVES).join("notes.txt");
    write(&other, EDIT);
    host.exits(0, &["uninstall", "--yes"]);
    assert!(store.exists());

    let moved = host.at(".local/state/exobrain/edited-git");
    let out = stdout_of(&host.exits(0, &["uninstall", "--yes", "--delete-saves"]));
    for path in [&moved, &other] {
        assert!(out.contains(path.to_str().unwrap()), "{out}");
    }
    assert!(!out.contains("rm -rf"), "{out}");
    let left: Vec<_> = std::fs::read_dir(host.at(SAVES)).unwrap().collect();
    assert_eq!(left.len(), 1, "{left:?}");
    assert_eq!((read(&moved), read(&other)), (edited, EDIT.to_owned()));

    // With no other file, the folder goes too, and then nothing is left to ask.
    std::fs::remove_file(&other).unwrap();
    host.saved("baz", 1);
    host.exits(0, &["uninstall", "--yes", "--delete-saves"]);
    assert!(!host.at(SAVES).exists() && moved.exists());
    // The rest of a stopped `prune` alone counts too, and the plan names it.
    let rest = host.at(SAVES).join("bar.deleted");
    write(&rest.join("HEAD"), "a rest\n");
    let out = host.exits(2, &["uninstall", "--delete-saves"]);
    assert!(stdout_of(&out).contains(rest.to_str().unwrap()), "{out:?}");
    assert!(rest.exists());
    let out = stdout_of(&host.exits(0, &["uninstall", "--yes", "--delete-saves"]));
    assert!(out.contains(rest.to_str().unwrap()), "{out}");
    assert!(!out.contains("the saves stay"), "{out}");
    assert!(!host.at(SAVES).exists());
    host.exits(0, &["uninstall", "--delete-saves"]);
}

/// VERIFIES uninstall:delete-saves-takes-them-all
#[test]
fn uninstall_delete_saves_takes_them_all_or_none_after_a_fault() {
    // The skills cannot go, so no save goes.
    let host = Host::whole();
    let (_, store) = host.saved("foo", 1);
    write(&host.at(RECORD), "{");
    let out = host.exits(2, &["uninstall", "--yes", "--delete-saves"]);
    assert!(stderr_of(&out).contains("the saves stay"), "{out:?}");
    assert!(!host.at(GIT).exists() && store.exists());

    // The script `git` cannot go, so nothing goes.
    let host = Host::whole();
    host.saved("foo", 1);
    write(&host.at(GIT), "#!/bin/sh\nexec exobrain \"$@\"\n");
    let before = host.files();
    host.exits(3, &["uninstall", "--yes", "--delete-saves"]);
    assert_eq!(host.files(), before);
}

/// VERIFIES uninstall:delete-saves-takes-them-all
#[test]
fn uninstall_delete_saves_takes_them_all_but_no_save_that_is_new() {
    let host = Host::whole();
    let (repo, store) = host.saved("foo", 2);
    let (_, other) = host.saved("bar", 1);
    // A reader holds the lock, so the deletion waits after the plan.
    let lock = std::fs::File::open(&store).unwrap();
    lock.lock_shared().unwrap();
    let mut command = host.command(assert_cmd::cargo::cargo_bin!("exobrain"));
    command.args(["uninstall", "--yes", "--delete-saves"]);
    command.stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = command.spawn().unwrap();
    let start = std::time::Instant::now();
    while host.at(SKILL).exists() {
        assert!(start.elapsed().as_secs() < 30, "the skills stay");
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    let git = |args: &[&str]| host.scratch.git(&store, args).trim().to_owned();
    let new = git(&["commit-tree", "saves^{tree}", "-p", "saves", "-m", "save"]);
    git(&["update-ref", "refs/heads/saves", &new]);
    assert!(child.try_wait().unwrap().is_none());
    drop(lock);

    let out = child.wait_with_output().unwrap();
    assert_eq!(out.status.code(), Some(2), "{out:?}");
    let named = format!("{}: the project got a new save", repo.display());
    assert!(stderr_of(&out).contains(&named), "{out:?}");
    assert_eq!(git(&["rev-parse", "saves"]), new);
    assert!(!other.exists());
}

/// Run `just uninstall` with a yes on stdin, which is no terminal. Nix only
/// starts its command. cargo owns the program in the home, and removes it.
/// Another program stands in front on the `PATH`. Return the log of both too.
fn run_recipe(host: &Host) -> (Output, String) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let front = host.scratch.root().join("front");
    let log = host.scratch.root().join("log");
    let program = host.at(".cargo/bin/exobrain");
    write(&log, "");
    write(&host.at(".cargo/.crates.toml"), "");
    std::fs::create_dir_all(program.parent().unwrap()).unwrap();
    symlink(assert_cmd::cargo::cargo_bin!("exobrain"), &program).unwrap();
    let (at, bin) = (log.display(), program.display());
    let stub = |name: &str, text: &str| {
        support::write_script(&front.join(name), &format!("#!/usr/bin/env bash\n{text}"));
    };
    stub("exobrain", &format!("echo \"front $*\" >> '{at}'\n"));
    stub(
        "nix",
        "[[ $* == 'develop --command '* ]] && exec \"${@:3}\"\n",
    );
    let cargo = format!(
        "case $1 in\n\
        install) printf 'exobrain v1:\\n    exobrain\\n' ;;\n\
        uninstall) echo \"cargo $*\" >> '{at}' && rm '{bin}' ;;\n\
        esac\n"
    );
    stub("cargo", &cargo);

    let mut command = host.command(&support::which("just").unwrap());
    let path = [front, host.scratch.root().join("tools")];
    command
        .env("PATH", std::env::join_paths(path).unwrap())
        .env_remove("CARGO_HOME")
        .env_remove("CARGO_INSTALL_ROOT")
        .arg("--justfile")
        .arg(root.join("justfile"))
        .arg("uninstall")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = command.spawn().unwrap();
    // A recipe that asks nothing can end before it reads the answer.
    let _ = child.stdin.take().unwrap().write_all(b"y\n");
    (child.wait_with_output().unwrap(), read(&log))
}

/// VERIFIES uninstall:the-recipe-calls-the-script
#[test]
fn uninstall_the_recipe_calls_the_script() {
    let host = Host::whole();
    let (out, log) = run_recipe(&host);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(log.starts_with("cargo uninstall --root "), "{log}");
    assert_eq!(log.lines().count(), 1, "{log}");
    assert_eq!(
        host.left(),
        BTreeSet::from([host.at(".cargo/.crates.toml")])
    );
}

/// VERIFIES uninstall:the-recipe-calls-the-script
#[test]
fn uninstall_the_recipe_calls_the_script_or_the_command_of_an_old_landing() {
    // Nothing is left to remove, so the command asks nothing.
    let host = Host::new();
    let (out, log) = run_recipe(&host);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert_eq!(log, "cargo uninstall exobrain\n");

    // The command asks, and no yes comes from a terminal.
    let host = Host::landed();
    for path in [LIST, SCRIPT] {
        std::fs::remove_file(host.at(path)).unwrap();
    }
    let (out, log) = run_recipe(&host);
    assert!(!out.status.success(), "{out:?}");
    assert!(stderr_of(&out).contains("--yes"), "{out:?}");
    assert_eq!(log, "");
    assert!(host.at(SKILL).exists() && host.at(".cargo/bin/exobrain").exists());
}
