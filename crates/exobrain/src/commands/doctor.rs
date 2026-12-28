//! `exobrain doctor`: check the setup that the exobrain skills need.
//!
//! The command only reads, and uses no network. It holds no probe of its
//! own for a thing that another command guards: the lookup of a tool is
//! `probe::tool`, a checkout is `origin::checkout_at`, and a landing is
//! `landing::inspect`. Every check runs before the command exits.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::cli::doctor::{Category, DoctorArgs};
use crate::commands::skill::SKILLS;
use crate::error::Error;
use crate::landing::{
    FileStatus, Inspection, Scope, SkillFile, Target, VERSION, in_both_scopes, inspect,
};
use crate::{origin, output, probe};

/// The exit code when a check fails.
pub const FAILED: u8 = 1;

/// The variable that names the checkout of exobrain-tech.
const VARIABLE: &str = "EXOBRAIN_TECH";

/// The file that proves a checkout to be exobrain-tech, and the name of the
/// package in it.
const MARKER: (&str, &str) = ("crates/exobrain/Cargo.toml", "exobrain");

/// What a check found.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
enum Status {
    Ok,
    /// Nothing to check, or nothing that the skills miss.
    Note,
    Fail,
}

impl Status {
    const fn word(self) -> &'static str {
        match self {
            Self::Ok => "OK",
            Self::Note => "NOTE",
            Self::Fail => "FAIL",
        }
    }
}

/// One line of the report.
#[derive(Debug, Serialize)]
struct Finding {
    /// The stable name of the check.
    id: &'static str,
    #[serde(skip)]
    category: Category,
    status: Status,
    message: String,
    /// The next action of a failure.
    next: Option<String>,
}

/// One check, before it has a result.
#[derive(Debug, Clone, Copy)]
struct Check {
    id: &'static str,
    category: Category,
}

const GIT: Check = Check::new("tool-git", Category::Tools);
const GH: Check = Check::new("tool-gh", Category::Tools);
const CHECKOUT: Check = Check::new("source-checkout", Category::Sources);
const TAG: Check = Check::new("source-tag", Category::Sources);
const HOST: Check = Check::new("skills-host", Category::Skills);
const PROJECT: Check = Check::new("skills-project", Category::Skills);
const OWNER: Check = Check::new("skills-owner", Category::Skills);

impl Check {
    const fn new(id: &'static str, category: Category) -> Self {
        Self { id, category }
    }

    fn finding(self, status: Status, message: impl Into<String>, next: Option<String>) -> Finding {
        Finding {
            id: self.id,
            category: self.category,
            status,
            message: message.into(),
            next,
        }
    }

    fn ok(self, message: impl Into<String>) -> Finding {
        self.finding(Status::Ok, message, None)
    }

    fn note(self, message: impl Into<String>) -> Finding {
        self.finding(Status::Note, message, None)
    }

    fn fail(self, message: impl Into<String>, next: impl Into<String>) -> Finding {
        self.finding(Status::Fail, message, Some(next.into()))
    }
}

/// The version of the JSON form. A renamed or removed key, or a changed
/// meaning, raises it. An added key does not.
const SCHEMA_VERSION: u32 = 1;

/// The result of `--json`.
#[derive(Serialize)]
struct Report<'a> {
    /// The version of this JSON form, not of the binary.
    schema_version: u32,
    /// The version of the binary.
    version: &'static str,
    failed: usize,
    checks: &'a [Finding],
}

/// Run every check and print the report. The outcome is the exit code.
#[must_use]
pub fn run(args: &DoctorArgs) -> u8 {
    let mut findings = tools();
    let has_git = findings
        .iter()
        .all(|found| found.id != GIT.id || found.status == Status::Ok);
    findings.extend(sources(has_git));
    findings.extend(skills(has_git));
    findings.retain(|found| {
        args.category
            .is_none_or(|category| category == found.category)
            || (found.category == Category::Tools && found.status == Status::Fail)
    });
    let failed = findings
        .iter()
        .filter(|found| found.status == Status::Fail)
        .count();
    output::result(&if args.json {
        let report = Report {
            schema_version: SCHEMA_VERSION,
            version: VERSION,
            failed,
            checks: &findings,
        };
        let text = serde_json::to_string_pretty(&report).unwrap_or_default();
        format!("{text}\n")
    } else {
        human(&findings, failed)
    });
    if failed == 0 { 0 } else { FAILED }
}

fn human(findings: &[Finding], failed: usize) -> String {
    let mut out = String::new();
    for found in findings {
        let mut line = format!(
            "{:<15} {:<4} {}",
            found.id,
            found.status.word(),
            found.message
        );
        if let Some(next) = &found.next {
            let _ = write!(line, ". Next: {next}");
        }
        // A path can hold any character, and one finding is one line.
        for c in line.chars() {
            if c.is_control() {
                out.extend(c.escape_default());
            } else {
                out.push(c);
            }
        }
        out.push('\n');
    }
    let _ = writeln!(out, "exobrain {VERSION}: {failed} failed");
    out
}

/// The value of [`VARIABLE`]. An empty one counts as unset.
fn variable() -> Option<PathBuf> {
    std::env::var_os(VARIABLE)
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
}

fn tools() -> Vec<Finding> {
    let present = |check: Check, name: &str, next: &str| match probe::tool(name) {
        Ok(path) => check.ok(path.display().to_string()),
        Err(missing) => check.fail(missing, next),
    };
    vec![
        present(GIT, "git", "install git on the host"),
        if variable().is_some() {
            GH.note(format!(
                "not needed to read the chapters, because {VARIABLE} is set"
            ))
        } else {
            present(
                GH,
                "gh",
                "install gh on the host, or set EXOBRAIN_TECH to a checkout of exobrain-tech",
            )
        },
    ]
}

fn sources(has_git: bool) -> Vec<Finding> {
    let Some(folder) = variable() else {
        return vec![
            CHECKOUT.note(format!(
                "{VARIABLE} is not set, so the skills read exobrain-tech from GitHub"
            )),
            TAG.note("not checked, because there is no checkout"),
        ];
    };
    if !has_git {
        let reason = "not checked, because git is missing";
        return vec![CHECKOUT.note(reason), TAG.note(reason)];
    }
    match exobrain_tech(&folder) {
        Ok(()) => vec![CHECKOUT.ok(folder.display().to_string()), tag(&folder)],
        Err(cause) => vec![
            CHECKOUT.fail(
                format!("{VARIABLE} names {}, {cause}", folder.display()),
                format!("set {VARIABLE} to a checkout of exobrain-tech, or unset it"),
            ),
            TAG.note("not checked, because there is no usable checkout"),
        ],
    }
}

/// Make sure that `folder` is the root of a checkout of exobrain-tech.
///
/// The proof is a file of the commit that is checked out. A linked worktree
/// and a fork hold it, whatever their folder and their remote are called.
fn exobrain_tech(folder: &Path) -> Result<(), String> {
    if !folder.is_absolute() {
        return Err("which is not an absolute path".to_owned());
    }
    match fs::metadata(folder) {
        Ok(meta) if meta.is_dir() => {}
        Ok(_) => return Err("which is not a folder".to_owned()),
        Err(e) if e.kind() == ErrorKind::NotFound => return Err("which does not exist".to_owned()),
        Err(e) => return Err(format!("which cannot be read: {e}")),
    }
    let checkout = origin::checkout_at(folder)
        .map_err(|e| format!("which is not a readable git checkout: {e}"))?;
    if fs::canonicalize(folder).ok().as_ref() != Some(&checkout.root) {
        return Err(format!(
            "which is not the root of its checkout {}",
            checkout.root.display()
        ));
    }
    let (path, name) = MARKER;
    let is_ours = local_git(folder, &["show", &format!("HEAD:{path}")])
        .and_then(|text| toml::from_str::<toml::Table>(&text).ok())
        .is_some_and(|manifest| {
            manifest
                .get("package")
                .and_then(|package| package.get("name"))
                .and_then(toml::Value::as_str)
                == Some(name)
        });
    if is_ours {
        Ok(())
    } else {
        Err(format!(
            "which is not a checkout of exobrain-tech: its current commit holds no {path} of the \
            package {name}"
        ))
    }
}

/// The stdout of a git query that succeeds and that fetches no object, also
/// in a partial clone.
fn local_git(folder: &Path, args: &[&str]) -> Option<String> {
    let output = origin::git()
        .env("GIT_NO_LAZY_FETCH", "1")
        .current_dir(folder)
        .args(args)
        .output()
        .ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).into_owned())
}

/// The release tag of the running CLI.
fn tag(folder: &Path) -> Finding {
    let name = format!("v{VERSION}");
    let reference = format!("refs/tags/{name}");
    if local_git(folder, &["rev-parse", "--verify", "--quiet", &reference]).is_some() {
        return TAG.ok(name);
    }
    TAG.fail(
        format!("the checkout holds no tag {name}, the release of this exobrain"),
        format!(
            "run `git -C \"${VARIABLE}\" fetch --tags`; if the tag is still missing, its remote \
            does not carry it, or this exobrain is a development build with no release, so fetch \
            from the upstream repository or run a released exobrain"
        ),
    )
}

fn skills(has_git: bool) -> Vec<Finding> {
    let mut findings = Vec::new();
    let host = match Target::of(Scope::Host) {
        Ok(target) => {
            findings.extend(landed(HOST, &target));
            Some(target)
        }
        Err(e) => {
            findings.push(HOST.fail(
                e.to_string(),
                "set HOME, and XDG_STATE_HOME where the environment holds it, to an absolute path",
            ));
            None
        }
    };
    let project = if has_git {
        match project() {
            Ok(target) => {
                findings.extend(landed(PROJECT, &target));
                Some(target)
            }
            Err(finding) => {
                findings.push(finding);
                None
            }
        }
    } else {
        findings.push(PROJECT.note("not checked, because git is missing"));
        None
    };
    findings.extend(owner(host.as_ref(), project.as_ref()));
    findings
}

/// The project of the working folder, or the finding that says why there is
/// none.
fn project() -> Result<Target, Finding> {
    Target::of(Scope::Project).map_err(|e| match e {
        // The home is a work tree of its own, which is no project.
        Error::Landing(_) => {
            PROJECT.note("the git work tree here is the home, which is no project")
        }
        Error::NotGit(_) if matches!(origin::repository_above(Path::new(".")), Ok(None)) => {
            PROJECT.note("the working folder is in no git work tree")
        }
        e => PROJECT.fail(
            e.to_string(),
            "repair the repository until `git status` succeeds in the working folder",
        ),
    })
}

/// Compare the landing of `target` with its record and the running CLI.
fn landed(check: Check, target: &Target) -> Vec<Finding> {
    let root = target.root.display();
    match inspect(target) {
        Ok(None) => vec![check.note(format!("no landed skill in {root}"))],
        Ok(Some(found)) => {
            let failures = differences(check, target.scope, &found);
            if failures.is_empty() {
                vec![check.ok(format!("the landing in {root} matches exobrain {VERSION}"))]
            } else {
                failures
            }
        }
        Err(e) => vec![check.fail(
            e.to_string(),
            format!(
                "repair what the message names, or move {} and the exobrain skill folders away \
                and land the skills again",
                target.record_path().display()
            ),
        )],
    }
}

/// One finding for each cause that sets a landing apart.
fn differences(check: Check, scope: Scope, found: &Inspection) -> Vec<Finding> {
    let with = |status: FileStatus| {
        found
            .files
            .iter()
            .filter(move |file| file.status == status)
            .map(|file| file.destination.as_str())
            .collect::<Vec<_>>()
    };
    let newer = found
        .version
        .as_ref()
        .filter(|version| semver::Version::parse(VERSION).is_ok_and(|running| **version > running));
    let repair = repair(scope, found, newer);
    let mut findings = Vec::new();
    if found.interrupted {
        findings.push(check.fail(
            "a run of `exobrain skill` stopped before it finished",
            format!("run {repair}"),
        ));
    }
    if let Some(newer) = newer {
        findings.push(check.fail(
            format!("exobrain {newer} landed the skills, and this is the older {VERSION}"),
            format!(
                "run exobrain {newer}, or go back with `exobrain skill uninstall --scope {}` \
                and land the skills again",
                scope.word()
            ),
        ));
    } else {
        // Beside a newer record, these three only repeat that this CLI is older.
        for (status, cause) in [
            (FileStatus::Missing, "missing"),
            (FileStatus::Behind, "from another version of exobrain"),
            (
                FileStatus::Retired,
                "no longer part of a skill, and still there",
            ),
        ] {
            let files = with(status);
            if !files.is_empty() {
                findings.push(check.fail(
                    format!("{cause}: {}", files.join(", ")),
                    format!("run {repair}"),
                ));
            }
        }
    }
    let edited = with(FileStatus::Edited);
    if !edited.is_empty() {
        findings.push(check.fail(
            format!("edited after the landing: {}", edited.join(", ")),
            format!("move each one away, and then run {repair}"),
        ));
    }
    if !found.unlisted.is_empty() {
        findings.push(check.fail(
            format!("in no landing record: {}", found.unlisted.join(", ")),
            "move each one out of the skill folder, because it stops the next landing",
        ));
    }
    findings
}

/// The command that repairs a landing, and the exobrain that runs it. A
/// project whose landing holds no skill of the CLI has only files to remove.
fn repair(scope: Scope, found: &Inspection, newer: Option<&semver::Version>) -> String {
    let landed: BTreeSet<&str> = found.files.iter().map(SkillFile::skill).collect();
    let names: Vec<&str> = SKILLS
        .iter()
        .map(|skill| skill.name)
        .filter(|name| landed.contains(name))
        .collect();
    let command = match scope {
        Scope::Host => "`exobrain skill install --scope host`".to_owned(),
        Scope::Project if names.is_empty() => {
            "`exobrain skill uninstall --scope project`".to_owned()
        }
        Scope::Project => format!(
            "`exobrain skill install --scope project {}`",
            names.join(" ")
        ),
    };
    match (newer, scope) {
        (Some(newer), _) => format!("{command} with exobrain {newer}"),
        (None, Scope::Host) => command,
        (None, Scope::Project) => format!("{command} with the exobrain that the project pins"),
    }
}

/// Make sure that no skill has a copy in both scopes.
fn owner(host: Option<&Target>, project: Option<&Target>) -> Vec<Finding> {
    let (Some(host), Some(project)) = (host, project) else {
        return vec![OWNER.note("not checked, because only one scope can be read here")];
    };
    let both = in_both_scopes(host, project);
    if both.is_empty() {
        return vec![OWNER.ok("no skill is in both scopes")];
    }
    vec![OWNER.fail(
        format!(
            "in both scopes, where the host copy hides the project copy in Claude Code: {}",
            both.join(", ")
        ),
        "keep the scope where exobrain is installed, and clear the other one with `exobrain skill \
        uninstall --scope <host|project>`",
    )]
}
