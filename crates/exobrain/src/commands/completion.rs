//! `exobrain completion`: the completion script of a shell, from the
//! definition of the command line.

use clap::CommandFactory as _;
use clap_complete::shells;

use crate::cli::Cli;
use crate::cli::completion::{CompletionArgs, Shell};
use crate::output;

/// Print the script.
pub fn run(args: &CompletionArgs) {
    let shell = match args.shell {
        Shell::Bash => shells::Shell::Bash,
        Shell::Zsh => shells::Shell::Zsh,
        Shell::Fish => shells::Shell::Fish,
    };
    let mut script = Vec::new();
    clap_complete::generate(shell, &mut Cli::command(), "exobrain", &mut script);
    output::bytes(&script);
}
