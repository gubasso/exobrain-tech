//! Arguments of `exobrain config`.

use clap::Args;

/// Arguments of `exobrain config`.
#[derive(Debug, Args)]
pub struct ConfigArgs {
    /// Print one JSON object.
    #[arg(long)]
    pub json: bool,
}
