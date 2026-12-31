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
    /// git did not run.
    #[error("not inside a git work tree: git did not run: {0}")]
    NoGit(std::io::Error),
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
    /// The configuration of the program has an error.
    #[error(transparent)]
    Config(Failure),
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
    /// The user file or a variable of `exobrain` has an error.
    ConfigInvalid,
    /// A git command failed, or git did not run.
    GitFailed,
    /// A nix command failed, or nix did not run.
    NixFailed,
    /// Another file or folder cannot be read or written.
    IoFailed,
}

/// An error with a stable kind, which `--json` prints as one object.
#[derive(Debug, Error, Serialize)]
pub struct Failure {
    /// The stable name of the cause.
    pub kind: Kind,
    /// What failed.
    pub message: String,
    /// The file, the folder, or the line, where one is known.
    #[serde(rename = "where")]
    pub place: Option<String>,
    /// The cause, where it is known.
    pub why: Option<String>,
    /// What the caller can do, where it is known.
    pub next_step: Option<String>,
}

impl From<Error> for Failure {
    fn from(error: Error) -> Self {
        match error {
            Error::Failed(failure) | Error::Config(failure) => failure,
            Error::NotGit(why) => Self::new(Kind::NotARepository, "not inside a git work tree")
                .because(&why)
                .next("run the command in a worktree of a git repository"),
            Error::NoGit(why) => Self::new(Kind::GitFailed, "git did not run")
                .because(&why)
                .next("make sure that git is on the PATH"),
            Error::GitFiles { path, reason } => Self::new(Kind::GitFailed, "git ls-files failed")
                .at(&path)
                .because(&reason),
            Error::Nix(why) => Self::new(Kind::NixFailed, "nix path-info failed").because(&why),
            Error::Io { what, source } => Self::new(Kind::IoFailed, what).because(&source),
            Error::Landing(message) => Self::new(Kind::IoFailed, message),
            Error::DenyList(_) => Self::new(Kind::BadUsage, error.to_string()),
        }
    }
}

impl std::fmt::Display for Failure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)?;
        for (name, part) in [
            ("where: ", &self.place),
            ("why:   ", &self.why),
            ("hint:  ", &self.next_step),
        ] {
            if let Some(part) = part {
                // A message of git can have several lines.
                write!(f, "\n  {name}{}", part.replace('\n', "\n         "))?;
            }
        }
        Ok(())
    }
}

impl Failure {
    pub(crate) fn new(kind: Kind, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
            place: None,
            why: None,
            next_step: None,
        }
    }

    pub(crate) fn at(mut self, place: &impl ToString) -> Self {
        self.place = Some(place.to_string());
        self
    }

    pub(crate) fn because(mut self, why: &impl ToString) -> Self {
        self.why = Some(why.to_string());
        self
    }

    /// The error of a call that clap refused.
    #[must_use]
    pub fn usage(error: &clap::Error) -> Self {
        let text = error.render().to_string();
        let mut lines = text.lines();
        let message = lines.next().unwrap_or_default();
        let message = message.strip_prefix("error: ").unwrap_or(message);
        // The detail is indented below the first line, before an empty line.
        let detail: Vec<&str> = lines
            .map_while(|line| line.strip_prefix("  "))
            .map(str::trim)
            .collect();
        Self {
            why: (!detail.is_empty()).then(|| detail.join(", ")),
            ..Self::new(Kind::BadUsage, message.trim_end_matches(':'))
                .next("`--help` shows each option of the command")
        }
    }

    pub(crate) fn next(mut self, step: impl Into<String>) -> Self {
        self.next_step = Some(step.into());
        self
    }

    /// A folder or a file that the program cannot use.
    pub(crate) fn folder(path: &Path, source: &std::io::Error) -> Self {
        Self::new(Kind::StateFolder, "a file or a folder cannot be used")
            .at(&path.display())
            .because(source)
            .next("make sure that you can write there, or set XDG_STATE_HOME to another folder")
    }
}
