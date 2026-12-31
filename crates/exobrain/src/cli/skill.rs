//! Arguments of `exobrain skill`.

use clap::{Args, Subcommand, ValueEnum};

use crate::landing::Scope;

/// Print and land the agent skills that the binary carries.
#[derive(Debug, Args)]
pub struct SkillArgs {
    /// Which skill command to run.
    #[command(subcommand)]
    pub command: SkillCommand,
}

/// Every command of `exobrain skill`.
#[derive(Debug, Subcommand)]
pub enum SkillCommand {
    /// List the skills that the binary carries.
    #[command(after_long_help = "\
Example:
    exobrain skill list")]
    List,
    /// Print one skill's `SKILL.md`, or one file of its package.
    #[command(
        alias = "show",
        after_long_help = "\
Example:
    exobrain skill view exobrain-hooks-setup
    exobrain skill view exobrain-hooks-setup --file references/runner.md"
    )]
    View(ViewArgs),
    /// Land the skills of this version as plain files under
    /// `.claude/skills/` and `.agents/skills/`.
    ///
    /// A second run moves each unedited file to this version, deletes an
    /// unedited file that this version no longer carries, and keeps an
    /// edited one. Exits 0 when every file is the one of this version, 1
    /// when the run kept an edited file, and 2 when it stopped. A run that
    /// stops names each file that it changed.
    #[command(after_long_help = "\
Example:
    exobrain skill install --scope host
    exobrain skill install --scope project exobrain-hooks-setup")]
    Install(InstallArgs),
    /// Remove each landed file that nobody edited.
    ///
    /// Exits 0 when no landed file is left, 1 when the run kept an edited
    /// file, and 2 when it stopped. A run that stops names each file that it
    /// changed.
    #[command(after_long_help = "\
Example:
    exobrain skill uninstall --scope host")]
    Uninstall(UninstallArgs),
}

/// The value of `--scope`.
#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum ScopeArg {
    /// The home: for an exobrain that the host installs.
    Host,
    /// The git work tree of the working folder: for an exobrain that the
    /// project pins.
    Project,
}

impl From<ScopeArg> for Scope {
    fn from(arg: ScopeArg) -> Self {
        match arg {
            ScopeArg::Host => Self::Host,
            ScopeArg::Project => Self::Project,
        }
    }
}

/// Arguments of `exobrain skill install`.
#[derive(Debug, Args)]
pub struct InstallArgs {
    /// Where the skills land: where this exobrain is installed.
    #[arg(long, value_enum)]
    pub scope: ScopeArg,
    /// Each skill to land at the project scope. The skills that are landed
    /// there already move too. The host scope takes no name, because it
    /// lands every skill.
    #[arg(value_name = "NAME")]
    pub names: Vec<String>,
}

/// Arguments of `exobrain skill uninstall`.
#[derive(Debug, Args)]
pub struct UninstallArgs {
    /// Which landing to remove.
    #[arg(long, value_enum)]
    pub scope: ScopeArg,
}

/// Arguments of `exobrain skill view`.
#[derive(Debug, Args)]
pub struct ViewArgs {
    /// The skill's name.
    #[arg(value_name = "NAME")]
    pub name: String,
    /// One file of the package, relative to the skill's folder, such as
    /// `references/runner.md`.
    #[arg(long, value_name = "PATH")]
    pub file: Option<String>,
}
