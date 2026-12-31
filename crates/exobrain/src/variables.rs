//! The variables of `exobrain` itself, with one reader for each.
//!
//! The program and `exobrain config` call the same reader, so they cannot
//! disagree. An empty variable counts as not set.

use std::ffi::OsString;
use std::path::PathBuf;

/// The name of the variable with the checkout of exobrain-tech.
pub const EXOBRAIN_TECH: &str = "EXOBRAIN_TECH";

/// The name of the variable with the limit of a build folder.
pub const TARGET_LIMIT: &str = "EXOBRAIN_TARGET_LIMIT";

/// A variable with the value in use.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Variable<T> {
    /// The name of the variable.
    pub name: &'static str,
    /// The value that the program uses.
    pub value: T,
    /// Whether the environment sets it. If not, the value is the default.
    pub set: bool,
}

fn read(name: &str) -> Option<OsString> {
    std::env::var_os(name).filter(|value| !value.is_empty())
}

fn path(name: &'static str, default: &str) -> Variable<PathBuf> {
    let found = read(name);
    Variable {
        name,
        set: found.is_some(),
        value: found.map_or_else(|| PathBuf::from(default), PathBuf::from),
    }
}

/// The checkout of exobrain-tech that the skills read, where one is named.
#[must_use]
pub fn checkout() -> Variable<Option<PathBuf>> {
    let value = read(EXOBRAIN_TECH).map(PathBuf::from);
    Variable {
        name: EXOBRAIN_TECH,
        set: value.is_some(),
        value,
    }
}

/// Whether the daily guard runs: `false` only where the variable is `0`.
#[must_use]
pub fn store_guard() -> Variable<bool> {
    let name = "EXOBRAIN_STORE_GUARD";
    let found = read(name);
    let off = |value: &OsString| value.to_string_lossy().trim() == "0";
    Variable {
        name,
        set: found.is_some(),
        value: !found.as_ref().is_some_and(off),
    }
}

/// The limit of a build folder in bytes, 10 GB by default.
///
/// # Errors
///
/// The reason why the value is no size.
pub fn target_limit() -> Result<Variable<u64>, String> {
    let found = read(TARGET_LIMIT);
    let value = match &found {
        Some(text) => crate::cli::store_guard::parse_size(text.to_str().ok_or("not a size")?)?,
        None => 10_000_000_000,
    };
    Ok(Variable {
        name: TARGET_LIMIT,
        set: found.is_some(),
        value,
    })
}

/// The folder of the Nix store.
#[must_use]
pub fn store_dir() -> Variable<PathBuf> {
    path("EXOBRAIN_STORE_DIR", "/nix/store")
}

/// The `nix` program, from the `PATH` by default.
#[must_use]
pub fn nix_bin() -> Variable<PathBuf> {
    path("EXOBRAIN_NIX_BIN", "nix")
}
