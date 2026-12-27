//! Arguments of `exobrain doctor`.

use clap::{Args, ValueEnum};

/// Check the setup that the exobrain skills need.
#[derive(Debug, Args)]
pub struct DoctorArgs {
    /// Print only one group of checks. A missing host tool prints in every
    /// group, because the other checks need it.
    #[arg(long, value_enum)]
    pub scope: Option<Group>,
    /// Print one JSON object on stdout.
    #[arg(long)]
    pub json: bool,
}

/// A group of checks, in the order of the report.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum Group {
    /// The host tools that the skills call.
    Tools,
    /// The checkout of exobrain-tech that the skills read.
    Sources,
    /// The landed skills of the host and of the project.
    Skills,
}
