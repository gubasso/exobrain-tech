//! Arguments of `exobrain deny-scan`.

use std::path::PathBuf;

use clap::Args;

/// Scan files for the strings of a deny list.
///
/// In a git repository, the scan reads the files that git tracks. A named
/// path outside every git repository is scanned whole, and each entry that
/// the scan skips there prints one line on stderr.
#[derive(Debug, Args)]
pub struct DenyScanArgs {
    /// The deny list: one case-insensitive fixed string per line, `#` for a
    /// comment, and a blank line skipped. The prefix `word:` makes an entry
    /// match only as a whole word, so `word:cat` does not match `concat`.
    #[arg(long, value_name = "FILE")]
    pub list: PathBuf,
    /// A git pathspec to leave out, from the root of the repository that
    /// holds each path. Repeat it for more than one. It does not
    /// apply to a file outside every repository.
    #[arg(long, value_name = "PATHSPEC")]
    pub exclude: Vec<String>,
    /// The folders and files to scan. With none, the current folder,
    /// which must then be in a git repository.
    #[arg(value_name = "PATH")]
    pub paths: Vec<PathBuf>,
}
