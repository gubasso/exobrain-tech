//! Arguments of `exobrain deny-scan`.

use std::path::PathBuf;

use clap::Args;

/// Scan the files that git tracks for the strings of a deny list.
#[derive(Debug, Args)]
pub struct DenyScanArgs {
    /// The deny list: one case-insensitive fixed string per line, `#` for a
    /// comment, and a blank line skipped.
    #[arg(long, value_name = "FILE")]
    pub list: PathBuf,
    /// A git pathspec to leave out, from the root of the repository that
    /// holds each path. Repeat it for more than one.
    #[arg(long, value_name = "PATHSPEC")]
    pub exclude: Vec<String>,
    /// The folders and files to scan. With none, the current folder.
    #[arg(value_name = "PATH")]
    pub paths: Vec<PathBuf>,
}
