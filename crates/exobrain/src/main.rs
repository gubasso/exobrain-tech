//! Binary entry point.
//!
//! `main` is the process boundary and nothing else: it parses, dispatches,
//! and maps the outcome to an exit code. Behavior lives in `commands`.

use std::process::ExitCode;

use clap::Parser;
use exobrain::cli::{Cli, Commands};
use exobrain::error::Failure;
use exobrain::{commands, output};

fn main() -> ExitCode {
    let cli = match Cli::try_parse() {
        Ok(cli) => cli,
        Err(err) => {
            if err.exit_code() != 0 && wants_error_object() {
                output::error_object(&Failure::usage(&err));
                return ExitCode::from(exobrain::error::USAGE);
            }
            // Help and version are successes that clap reports through
            // its error type. A real usage error exits 2.
            let _ = err.print();
            return if err.exit_code() == 0 {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(exobrain::error::USAGE)
            };
        }
    };
    commands::skill::name_an_old_host_landing(&cli.command);
    let result = match &cli.command {
        Commands::DenyScan(args) => commands::deny_scan::run(args),
        Commands::Doctor(args) => Ok(commands::doctor::run(args)),
        Commands::GitSave(args) => commands::git_save::run(args),
        Commands::HostCheck(args) => commands::host_check::run(args),
        Commands::Hooks(args) => commands::hooks::run(args),
        Commands::Outdated(args) => commands::outdated::run(args),
        Commands::Skill(args) => commands::skill::run(args),
        Commands::StoreGuard(args) => commands::store_guard::run(args),
    };
    match result {
        Ok(code) => ExitCode::from(code),
        Err(e) => {
            output::error(&e);
            ExitCode::from(e.exit_code())
        }
    }
}

/// Whether a call that clap refused asks for its error as one object. Only
/// `git-save` prints that object.
fn wants_error_object() -> bool {
    let mut args = std::env::args_os().skip(1).take_while(|arg| arg != "--");
    args.next().is_some_and(|verb| verb == "git-save") && args.any(|arg| arg == "--json")
}
