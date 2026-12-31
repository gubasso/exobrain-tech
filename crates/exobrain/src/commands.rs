//! One handler per subcommand. Handlers hold the behavior; `main` only
//! dispatches, and `cli` only declares the argument surface.

pub mod completion;
pub mod config;
pub mod deny_scan;
pub mod doctor;
pub mod git_save;
pub mod hooks;
pub mod host_check;
pub mod man;
pub mod outdated;
pub mod skill;
pub mod store_guard;
pub mod uninstall;
