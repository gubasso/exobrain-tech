//! Command-line surface: clap derive types only, one module per
//! subcommand's arguments. No behavior lives here.

pub mod completion;
pub mod deny_scan;
pub mod doctor;
pub mod git_save;
pub mod hooks;
pub mod host_check;
pub mod outdated;
pub mod skill;
pub mod store_guard;

use clap::{Parser, Subcommand};

/// The exobrain-tech CLI: guards that enforce the rules of the knowledge base.
#[derive(Debug, Parser)]
#[command(name = "exobrain", version = env!("EXOBRAIN_VERSION"), about, propagate_version = true)]
pub struct Cli {
    /// Which subcommand to run.
    #[command(subcommand)]
    pub command: Commands,
}

/// Every subcommand the binary offers.
#[derive(Debug, Subcommand)]
pub enum Commands {
    /// Print the completion script of a shell.
    Completion(completion::CompletionArgs),
    /// Scan files for the strings of a deny list.
    ///
    /// Each match prints one line on stdout, and the scan then exits 1. The
    /// scan reads each file that the call names, tracked by git or not. In a
    /// folder of a git repository, it reads the files that git tracks. A named
    /// folder outside every git repository is scanned whole, and each entry
    /// that the scan skips there prints one line on stderr. A path that gives
    /// nothing to read prints one line there too, and does not change the exit
    /// code.
    DenyScan(deny_scan::DenyScanArgs),
    /// Check the setup that the exobrain skills need, and change nothing.
    ///
    /// Every check runs before the command exits, and each finding prints one
    /// line on stdout. A failed one names its cause and the next action. Exits
    /// 0 when no check fails and 1 when one fails.
    Doctor(doctor::DoctorArgs),
    /// Save the whole work of a git repository outside it, and give it back.
    ///
    /// The usual form is one line: `exobrain git-save create && git reset --hard`.
    GitSave(git_save::GitSaveArgs),
    /// Check the host tools that host-requirements.toml lists.
    HostCheck(host_check::HostCheckArgs),
    /// Hold the hook revisions of a project to its exobrain-tech tag.
    Hooks(hooks::HooksArgs),
    /// Print the man page, which names every command.
    Man,
    /// Report what is behind, change nothing, and always exit 0 (for `.envrc`).
    ///
    /// Each lock whose nixpkgs pin is over 30 days old prints one line on
    /// stderr. The limit is fixed. Each root input pinned at a version tag
    /// of a GitHub repository with a newer tag prints one line too. The
    /// latest tag of each repository is read through `gh` once a week. A
    /// newer exobrain CLI, and the hook revisions of a newer exobrain-tech
    /// tag that `.pre-commit-config.yaml` selects, print one line each.
    Outdated(outdated::OutdatedArgs),
    /// Print and land the agent skills that the binary carries.
    Skill(skill::SkillArgs),
    /// Find copies of this checkout in the Nix store.
    StoreGuard(store_guard::StoreGuardArgs),
}
