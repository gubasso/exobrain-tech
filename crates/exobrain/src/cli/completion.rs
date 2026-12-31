//! Arguments of `exobrain completion`.

use clap::{Args, ValueEnum};

/// Print the completion script of a shell.
#[derive(Debug, Args)]
pub struct CompletionArgs {
    /// The shell that loads the script.
    #[arg(value_enum)]
    pub shell: Shell,
}

/// A shell that gets a script.
#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum Shell {
    /// bash.
    Bash,
    /// zsh.
    Zsh,
    /// fish.
    Fish,
}
