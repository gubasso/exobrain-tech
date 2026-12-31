//! Command-line surface: clap derive types only, one module per
//! subcommand's arguments. No behavior lives here.

pub mod completion;
pub mod config;
pub mod deny_scan;
pub mod doctor;
pub mod git_save;
pub mod hooks;
pub mod host_check;
pub mod outdated;
pub mod skill;
pub mod store_guard;
pub mod uninstall;

use clap::{Parser, Subcommand};

/// The exobrain-tech CLI: guards that enforce the rules of the knowledge base.
#[derive(Debug, Parser)]
#[command(name = "exobrain", version = env!("EXOBRAIN_VERSION"), about, propagate_version = true)]
#[command(after_long_help = "\
Example:
    exobrain doctor
    exobrain git-save create && git reset --hard")]
pub struct Cli {
    /// Which subcommand to run.
    #[command(subcommand)]
    pub command: Commands,
}

/// Every subcommand the binary offers.
#[derive(Debug, Subcommand)]
pub enum Commands {
    /// Print the completion script of a shell.
    #[command(after_long_help = "\
Example:
    source <(exobrain completion bash)
    exobrain completion fish > ~/.config/fish/completions/exobrain.fish")]
    Completion(completion::CompletionArgs),
    /// Show each value of the configuration in use here, and its origin.
    ///
    /// The last two lines say whether the automatic save is on in this project,
    /// and whether `git` leads to its script.
    #[command(after_long_help = "\
Example:
    exobrain config
    exobrain config --json

Exit codes:
    0  Success
    2  An error, such as a wrong line in the user file or a wrong variable

Limits:
    It shows the current project. To see another one, run it there.
    It names no variable of another program, such as CI, which also switches
    `exobrain store-guard --daily` off.")]
    Config(config::ConfigArgs),
    /// Scan files for the strings of a deny list.
    ///
    /// Each match prints one line on stdout, and the scan then exits 1. The
    /// scan reads each file that the call names, tracked by git or not. In a
    /// folder of a git repository, it reads the files that git tracks. A named
    /// folder outside every git repository is scanned whole, and each entry
    /// that the scan skips there prints one line on stderr. A path that gives
    /// nothing to read prints one line there too, and does not change the exit
    /// code.
    #[command(after_long_help = "\
Example:
    exobrain deny-scan --list deny-list.txt --exclude CHANGELOG.md")]
    DenyScan(deny_scan::DenyScanArgs),
    /// Check the setup that the exobrain skills need, and change nothing.
    ///
    /// Every check runs before the command exits, and each finding prints one
    /// line on stdout. A failed one names its cause and the next action. Exits
    /// 0 when no check fails and 1 when one fails.
    #[command(after_long_help = "\
Example:
    exobrain doctor
    exobrain doctor skills --json")]
    Doctor(doctor::DoctorArgs),
    /// Save the whole work of a git repository outside it, and give it back.
    ///
    /// The usual form is one line: `exobrain git-save create && git reset --hard`.
    GitSave(git_save::GitSaveArgs),
    /// Check the host tools that host-requirements.toml lists.
    #[command(after_long_help = "\
Example:
    exobrain host-check
    exobrain host-check git")]
    HostCheck(host_check::HostCheckArgs),
    /// Hold the hook revisions of a project to its exobrain-tech tag.
    #[command(after_long_help = "\
Example:
    exobrain hooks sync")]
    Hooks(hooks::HooksArgs),
    /// Print the man page, which names every command.
    #[command(after_long_help = "\
Example:
    exobrain man | man -l -")]
    Man,
    /// Report what is behind, change nothing, and always exit 0 (for `.envrc`).
    ///
    /// Each lock whose nixpkgs pin is over 30 days old prints one line on
    /// stderr. The limit is fixed. Each root input pinned at a version tag
    /// of a GitHub repository with a newer tag prints one line too. The
    /// latest tag of each repository is read through `gh` once a week. A
    /// newer exobrain CLI, and the hook revisions of a newer exobrain-tech
    /// tag that `.pre-commit-config.yaml` selects, print one line each.
    #[command(after_long_help = "\
Example:
    exobrain outdated --refresh")]
    Outdated(outdated::OutdatedArgs),
    /// Print and land the agent skills that the binary carries.
    #[command(after_long_help = "\
Example:
    exobrain skill list
    exobrain skill install --scope host")]
    Skill(skill::SkillArgs),
    /// Find copies of this checkout in the Nix store.
    #[command(after_long_help = "\
Example:
    exobrain store-guard
    exobrain store-guard --min-size 1G --json")]
    StoreGuard(store_guard::StoreGuardArgs),
    /// Remove the files that exobrain created outside its package.
    ///
    /// These are the script `git` of the automatic save, its user file while
    /// nobody edited it, and the skills in the home. The command shows them
    /// and asks. The program stays, and so do the skills in a project.
    #[command(after_long_help = "\
Example:
    exobrain uninstall
    exobrain uninstall --delete-saves

Exit codes:
    0  Success, also where nothing is left to remove or an edited file stays
    2  An error. The parts that do not depend on it are done
    3  The script `git` cannot go, or another file is in its place, so nothing
    was removed. The program must stay, because that file can still call it

Saves:
    `--delete-saves` deletes every save of every project, after the files above.
    It first shows each project with its saves and their size. It does not read
    the policy of `exobrain git-save prune`: `keep`, `older_than`, and
    `gone = false` protect nothing here. If the removal of a file fails, all
    saves stay. If a project has an error, only its saves stay.

What stays:
    The saves of `exobrain git-save`, without `--delete-saves`. The output names
    their folder.
    An edited file. The output names it.
    A schedule of your own for `exobrain git-save prune`. The output names it
    where it has the name exobrain-git-save-prune in the systemd folder of the
    user. The command cannot see another name or another scheduler, such as
    cron.
    The program, the list of the created files, and the script uninstall.sh in
    the data folder. That script calls this command, and then removes the rest
    and the program.")]
    Uninstall(uninstall::UninstallArgs),
}
