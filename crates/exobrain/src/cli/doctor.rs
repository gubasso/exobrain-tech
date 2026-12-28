//! Arguments of `exobrain doctor`.

use clap::{Args, ValueEnum};

/// Check the setup that the exobrain skills need.
#[derive(Debug, Args)]
pub struct DoctorArgs {
    /// Print only one category of checks. A missing host tool prints in every
    /// category, because the other checks need it.
    #[arg(value_enum)]
    pub category: Option<Category>,
    /// Print one JSON object on stdout.
    #[arg(long)]
    pub json: bool,
}

/// A category of checks, in the order of the report.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum Category {
    /// The host tools that the skills call.
    Tools,
    /// The checkout of exobrain-tech that the skills read.
    Sources,
    /// The landed skills of the host and of the project.
    Skills,
}
