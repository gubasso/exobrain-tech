//! Arguments of `exobrain uninstall`.

use clap::Args;

/// Arguments of `exobrain uninstall`.
#[derive(Debug, Args)]
pub struct UninstallArgs {
    /// Remove the files with no question.
    #[arg(long)]
    pub yes: bool,
}
