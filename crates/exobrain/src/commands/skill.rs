//! `exobrain skill`: print and land the agent skills that the binary carries.
//!
//! Each skill is a package folder under `crates/exobrain/skills/<name>/`:
//! a `SKILL.md` and the files it names, such as `references/<task>.md`.
//! The binary embeds every file at compile time, so a project reads the
//! skill of the CLI on its host with no checkout of exobrain-tech. A test
//! holds the table below equal to the folder.

use std::collections::BTreeSet;
use std::path::PathBuf;

use crate::cli::Commands;
use crate::cli::skill::{InstallArgs, ScopeArg, SkillArgs, SkillCommand, UninstallArgs, ViewArgs};
use crate::created::{self, Created};
use crate::error::{Error, USAGE};
use crate::landing::{Plan, Scope, Session, SkillFile, Target, VERSION, older_host_landing};
use crate::output;

/// The file that `view` prints when the call names none.
pub const ENTRY: &str = "SKILL.md";

/// One embedded skill: its name, and each file of its package with its
/// path relative to the package folder.
pub struct Skill {
    /// The name, which is also the name of the package folder.
    pub name: &'static str,
    /// Each file of the package, as `(path, contents)`.
    pub files: &'static [(&'static str, &'static str)],
}

/// Every skill that the binary carries.
pub const SKILLS: &[Skill] = &[
    Skill {
        name: "exobrain-clean-room",
        files: &[
            (
                "SKILL.md",
                include_str!("../../skills/exobrain-clean-room/SKILL.md"),
            ),
            (
                "references/build-lead.md",
                include_str!("../../skills/exobrain-clean-room/references/build-lead.md"),
            ),
            (
                "references/builder.md",
                include_str!("../../skills/exobrain-clean-room/references/builder.md"),
            ),
            (
                "references/reviewer.md",
                include_str!("../../skills/exobrain-clean-room/references/reviewer.md"),
            ),
            (
                "references/spec-auditor.md",
                include_str!("../../skills/exobrain-clean-room/references/spec-auditor.md"),
            ),
            (
                "references/spec-writer.md",
                include_str!("../../skills/exobrain-clean-room/references/spec-writer.md"),
            ),
            (
                "references/test-writer.md",
                include_str!("../../skills/exobrain-clean-room/references/test-writer.md"),
            ),
        ],
    },
    Skill {
        name: "exobrain-dev-secrets",
        files: &[
            (
                "SKILL.md",
                include_str!("../../skills/exobrain-dev-secrets/SKILL.md"),
            ),
            (
                "references/agents.md",
                include_str!("../../skills/exobrain-dev-secrets/references/agents.md"),
            ),
            (
                "references/host.md",
                include_str!("../../skills/exobrain-dev-secrets/references/host.md"),
            ),
            (
                "references/project.md",
                include_str!("../../skills/exobrain-dev-secrets/references/project.md"),
            ),
        ],
    },
    Skill {
        name: "exobrain-git-save-setup",
        files: &[(
            "SKILL.md",
            include_str!("../../skills/exobrain-git-save-setup/SKILL.md"),
        )],
    },
    Skill {
        name: "exobrain-hooks-setup",
        files: &[
            (
                "SKILL.md",
                include_str!("../../skills/exobrain-hooks-setup/SKILL.md"),
            ),
            (
                "references/gate.md",
                include_str!("../../skills/exobrain-hooks-setup/references/gate.md"),
            ),
            (
                "references/host-cli.md",
                include_str!("../../skills/exobrain-hooks-setup/references/host-cli.md"),
            ),
            (
                "references/runner.md",
                include_str!("../../skills/exobrain-hooks-setup/references/runner.md"),
            ),
            (
                "references/sets.md",
                include_str!("../../skills/exobrain-hooks-setup/references/sets.md"),
            ),
        ],
    },
];

/// Name a host landing that is older than the CLI, in one line on stderr.
///
/// The line has a condition, because a project can pin a newer CLI than the
/// host runs. `skill-landing:names-an-old-host-landing` gives the reason of
/// each silent command.
pub fn name_an_old_host_landing(command: &Commands) {
    let silent = match command {
        Commands::Completion(_)
        | Commands::DenyScan(_)
        | Commands::GitSave(_)
        | Commands::Man
        | Commands::Uninstall(_) => true,
        Commands::Skill(args) => matches!(
            args.command,
            SkillCommand::Install(_) | SkillCommand::Uninstall(_)
        ),
        Commands::StoreGuard(args) => args.daily,
        _ => false,
    };
    if silent {
        return;
    }
    if let Some(version) = older_host_landing() {
        output::note(&format!(
            "exobrain: the skills in the home are from exobrain {version}, and this is {VERSION}; \
            if the host runs {VERSION}, run `exobrain skill install --scope host`"
        ));
    }
}

/// Run one skill command, returning the exit code.
///
/// # Errors
///
/// A landing that cannot start or finish. An unknown skill or file prints
/// its reason and exits 2.
pub fn run(args: &SkillArgs) -> Result<u8, Error> {
    match &args.command {
        SkillCommand::List => {
            let names: String = SKILLS.iter().flat_map(|s| [s.name, "\n"]).collect();
            output::result(&names);
            Ok(0)
        }
        SkillCommand::View(view_args) => Ok(view(view_args)),
        SkillCommand::Install(install_args) => install(install_args),
        SkillCommand::Uninstall(uninstall_args) => uninstall(uninstall_args),
    }
}

/// The skill named `name`. An unknown name prints its reason.
fn find(name: &str) -> Option<&'static Skill> {
    let skill = SKILLS.iter().find(|s| s.name == name);
    if skill.is_none() {
        output::note(&format!(
            "exobrain: no skill named {name:?}; `exobrain skill list` names each one"
        ));
    }
    skill
}

/// The exit code of a run that kept an edited file.
const KEPT: u8 = 1;

fn install(args: &InstallArgs) -> Result<u8, Error> {
    let scope = Scope::from(args.scope);
    match (scope, args.names.is_empty()) {
        (Scope::Host, false) => {
            output::note("exobrain: --scope host lands every skill and takes no name");
            return Ok(USAGE);
        }
        (Scope::Project, true) => {
            output::note(
                "exobrain: --scope project takes the name of each skill to land; \
                `exobrain skill list` names each one",
            );
            return Ok(USAGE);
        }
        _ => {}
    }
    let Some(named) = args
        .names
        .iter()
        .map(|n| find(n))
        .collect::<Option<Vec<_>>>()
    else {
        return Ok(USAGE);
    };
    let target = Target::of(scope)?;
    let session = Session::open(target.clone())?;
    let plan = session.plan_install(&named)?;
    let created = match scope {
        Scope::Host => {
            let home = created::home().unwrap_or_default();
            let files = plan.recorded();
            let files = files.map(|(path, digest)| (home.join(path), digest.clone()));
            Some(Created::plan(files.collect(), deleted(&plan))?)
        }
        Scope::Project => None,
    };
    announce(&target, &plan, created.as_ref());
    apply(session, &plan)?;
    let script = created
        .as_ref()
        .and_then(|created| Some(created.kept()?.display().to_string()));
    if let Some(created) = created {
        created.finish()?;
    }
    for path in plan.kept.iter().chain(&script) {
        output::note(&format!(
            "exobrain: {path} is edited and stays; to take the file of exobrain {VERSION}, \
            move it away and run the command again"
        ));
    }
    warn_about_the_other_scope(&target, &plan);
    if scope == Scope::Project {
        let unnamed: BTreeSet<&str> = plan
            .deletes
            .iter()
            .chain(&plan.writes)
            .map(SkillFile::skill)
            .filter(|skill| args.names.iter().all(|name| name != skill))
            .collect();
        for skill in unnamed {
            output::result(&format!(
                "also moved, because the landing holds one version: {skill}\n"
            ));
        }
    }
    output::result(&format!(
        "landed at exobrain {VERSION}: {}\n",
        plan.skills.join(", ")
    ));
    let kept = !plan.kept.is_empty() || script.is_some();
    Ok(if kept { KEPT } else { 0 })
}

/// Remove the landing of the home for `exobrain uninstall`, or only show it.
/// Returns whether there is one.
///
/// # Errors
///
/// A landing that cannot be read or removed.
pub(super) fn uninstall_from_host(dry_run: bool) -> Result<bool, Error> {
    let target = Target::of(Scope::Host)?;
    let session = Session::open(target.clone())?;
    let is_landed = session.is_landed();
    if is_landed && dry_run {
        let plan = session.plan_uninstall()?;
        announce(&target, &plan, None);
        for path in &plan.kept {
            output::note(&format!("exobrain: {path} is edited and stays"));
        }
    } else if is_landed {
        drop(session);
        uninstall(&UninstallArgs {
            scope: ScopeArg::Host,
        })?;
    }
    Ok(is_landed)
}

fn uninstall(args: &UninstallArgs) -> Result<u8, Error> {
    let target = Target::of(Scope::from(args.scope))?;
    let session = Session::open(target.clone())?;
    if !session.is_landed() {
        output::result(&format!(
            "no landed skill at the {} scope\n",
            target.scope.word()
        ));
        return Ok(0);
    }
    let plan = session.plan_uninstall()?;
    let created = match target.scope {
        Scope::Host => Some(Created::plan_removal(deleted(&plan))?),
        Scope::Project => None,
    };
    announce(&target, &plan, created.as_ref());
    apply(session, &plan)?;
    if let Some(created) = created {
        created.finish()?;
    }
    for path in &plan.kept {
        output::note(&format!(
            "exobrain: {path} is edited and stays; no record lists it now"
        ));
    }
    output::result(&format!(
        "removed the landing of the {} scope\n",
        target.scope.word()
    ));
    Ok(if plan.kept.is_empty() { 0 } else { KEPT })
}

/// The path of each file that `plan` deletes at the host scope, as the list of
/// created files names it.
fn deleted(plan: &Plan) -> Vec<PathBuf> {
    let home = created::home().unwrap_or_default();
    let files = plan.deletes.iter();
    files.map(|file| home.join(&file.destination)).collect()
}

/// Print the target and each change, before the first one.
fn announce(target: &Target, plan: &Plan, created: Option<&Created>) {
    let mut text = format!("{} scope: {}\n", target.scope.word(), target.root.display());
    for (verb, files) in [("delete", &plan.deletes), ("write", &plan.writes)] {
        for file in files {
            text.extend([verb, " ", &file.destination, "\n"]);
        }
    }
    for path in created.iter().flat_map(|created| created.writes()) {
        text.extend(["write ", &path.display().to_string(), "\n"]);
    }
    output::result(&text);
}

fn apply(session: Session, plan: &Plan) -> Result<(), Error> {
    let mut changed = Vec::new();
    session.apply(plan, &mut changed).inspect_err(|_| {
        let changed = if changed.is_empty() {
            "no skill file".to_owned()
        } else {
            changed.join(", ")
        };
        output::note(&format!(
            "exobrain: the run stopped after it changed {changed}; the same command repairs it"
        ));
    })
}

/// Warn about each skill of `plan` that the other scope holds too.
fn warn_about_the_other_scope(target: &Target, plan: &Plan) {
    let scope = match target.scope {
        Scope::Host => Scope::Project,
        Scope::Project => Scope::Host,
    };
    // A host landing outside a project has no other scope to look at.
    let Ok(other) = Target::of(scope) else {
        return;
    };
    for name in plan.skills.iter().filter(|name| other.holds(name)) {
        output::note(&format!(
            "exobrain: warning: {name} is at the {} scope too, in {}; one skill has one owner, \
            and Claude Code reads the copy of the host",
            other.scope.word(),
            other.root.display()
        ));
    }
}

fn view(args: &ViewArgs) -> u8 {
    let Some(skill) = find(&args.name) else {
        return USAGE;
    };
    let path = args.file.as_deref().unwrap_or(ENTRY);
    let Some((_, text)) = skill.files.iter().find(|(p, _)| *p == path) else {
        let known: Vec<&str> = skill.files.iter().map(|(p, _)| *p).collect();
        output::note(&format!(
            "exobrain: skill {} holds no file {path:?}; it holds {}",
            skill.name,
            known.join(", ")
        ));
        return USAGE;
    };
    output::result(text);
    0
}
