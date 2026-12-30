//! The one error type and its exit code.

use std::path::Path;

use serde::Serialize;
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
    /// A command failed with a stable kind of error.
    #[error(transparent)]
    Failed(#[from] Failure),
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

/// What kind of error it is. A name never changes its meaning.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Kind {
    /// The call has a wrong option or argument.
    BadUsage,
    /// The working folder is in no worktree of a git repository.
    NotARepository,
    /// The main checkout cannot be found.
    NoMainCheckout,
    /// No save has the id.
    NoSuchSave,
    /// The save does not hold the named part.
    NotInSave,
    /// The folder of the saves, or a file for the work, cannot be used.
    StateFolder,
    /// A git command failed, or git did not run.
    GitFailed,
}

/// An error with a stable kind and a next step, which `--json` prints as one
/// object.
#[derive(Debug, Error, Serialize)]
#[error("{message}{}", next_step.as_ref().map(|step| format!("\n  next: {step}")).unwrap_or_default())]
pub struct Failure {
    /// The stable name of the cause.
    pub kind: Kind,
    /// What failed, and why.
    pub message: String,
    /// What the caller can do, where it is known.
    pub next_step: Option<String>,
}

impl Failure {
    pub(crate) fn new(kind: Kind, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
            next_step: None,
        }
    }

    /// The error of a call that clap refused.
    #[must_use]
    pub fn usage(error: &clap::Error) -> Self {
        let text = error.render().to_string();
        let message = text.lines().next().unwrap_or_default();
        let message = message.strip_prefix("error: ").unwrap_or(message);
        Self::new(Kind::BadUsage, message).next("`--help` shows each option of the command")
    }

    pub(crate) fn next(mut self, step: impl Into<String>) -> Self {
        self.next_step = Some(step.into());
        self
    }

    /// A folder or a file that the program cannot use.
    pub(crate) fn folder(path: &Path, source: &std::io::Error) -> Self {
        let message = format!("cannot use {}: {source}", path.display());
        Self::new(Kind::StateFolder, message)
            .next("make sure that you can write there, or set XDG_STATE_HOME to another folder")
    }
}
