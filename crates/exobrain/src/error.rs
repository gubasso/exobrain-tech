//! The one error type and its exit code.

use thiserror::Error;

/// The exit code of a usage or environment error.
pub const USAGE: u8 = 2;

/// A failure that stops a command.
#[derive(Debug, Error)]
pub enum Error {
    /// The working folder is not inside a git work tree.
    #[error("not inside a git work tree: {0}")]
    NotGit(String),
    /// A filesystem read failed.
    #[error("{what}: {source}")]
    Io {
        /// What the command was reading.
        what: String,
        /// The underlying failure.
        source: std::io::Error,
    },
    /// A deny list holds no entry, or its matcher cannot be built.
    #[error("deny list {0}")]
    DenyList(String),
    /// A `git ls-files` query failed.
    #[error("git ls-files failed in {path}: {reason}")]
    GitFiles {
        /// The folder the query ran in.
        path: String,
        /// The message of git.
        reason: String,
    },
    /// A skill landing cannot run on its target.
    #[error("{0}")]
    Landing(String),
    /// The `nix path-info` query failed.
    #[error("nix path-info failed: {0}")]
    Nix(String),
}

impl Error {
    /// The process exit code: every error is a usage or environment error.
    #[must_use]
    pub const fn exit_code(&self) -> u8 {
        USAGE
    }
}
