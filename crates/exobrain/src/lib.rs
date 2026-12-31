//! exobrain: the guards that enforce the rules of the exobrain-tech
//! knowledge base.
//!
//! The library exists so the crate's own tests can link the modules; the
//! `exobrain` binary in `main.rs` is the product. `cli` holds the argument
//! surface, `commands` the handlers and the embedded skills, `store` the
//! store listing and the `nix path-info` query, `origin` the lookup of
//! a checkout and the attribution of a copy, `stamp` the daily stamp and its
//! lock, `switch` the off switches, `variables` the variables of the program, `manifest` the parse of
//! `host-requirements.toml`, `probe` the lookup of a host tool and the
//! version cache of `host-check`, `landing` the landing of the embedded skills and its
//! record, `created` the list of created files and the uninstall script,
//! `release_cache` the latest tags that `outdated` reads
//! through `gh`, `output` the one place that prints, and `error` the
//! exit codes.

pub mod cli;
pub mod commands;
pub mod created;
pub mod error;
pub mod landing;
pub mod manifest;
pub mod origin;
pub mod output;
pub mod probe;
pub mod release_cache;
pub mod stamp;
pub mod store;
pub mod switch;
pub mod variables;
