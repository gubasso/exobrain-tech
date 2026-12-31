//! Give the binary the line of `--version`, with the commit it comes from
//! (`cli-program:the-version-names-the-commit`).

use std::path::Path;
use std::process::Command;

/// The two variables of a build whose source has no `.git`.
const GIVEN: [&str; 2] = ["EXOBRAIN_BUILD_COMMIT", "EXOBRAIN_BUILD_DATE"];

fn main() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    for name in GIVEN {
        println!("cargo:rerun-if-env-changed={name}");
    }
    // Each commit and each switch of a branch adds a line to this file.
    let log = [
        "rev-parse",
        "--path-format=absolute",
        "--git-path",
        "logs/HEAD",
    ];
    if is_top(&root)
        && let Some(log) = git(&root, &log)
    {
        println!("cargo:rerun-if-changed={log}");
    }
    let version = version(env!("CARGO_PKG_VERSION"), &root, given());
    println!("cargo:rustc-env=EXOBRAIN_VERSION={version}");
}

/// The version, and the commit and its day where git or `given` has them.
#[must_use]
pub fn version(package: &str, root: &Path, given: Option<(String, String)>) -> String {
    match commit(root).or(given) {
        Some((commit, date)) if commit.len() >= 7 && !date.is_empty() => {
            format!("{package} ({} {date})", &commit[..7])
        }
        _ => package.to_owned(),
    }
}

/// The commit and its day from the two variables.
#[must_use]
pub fn given() -> Option<(String, String)> {
    let [commit, date] = GIVEN.map(|name| std::env::var(name).ok());
    Some((commit?, date?))
}

/// The commit of `root` and its day in UTC, if `root` is the top folder of
/// its repository.
fn commit(root: &Path) -> Option<(String, String)> {
    let show = [
        "show",
        "-s",
        "--no-show-signature",
        "--date=short-local",
        "--format=%H %cd",
    ];
    let line = is_top(root).then(|| git(root, &show))??;
    let (commit, date) = line.split_once(' ')?;
    Some((commit.to_owned(), date.to_owned()))
}

fn is_top(root: &Path) -> bool {
    git(root, &["rev-parse", "--show-toplevel"])
        .is_some_and(|top| Path::new(&top).canonicalize().ok() == root.canonicalize().ok())
}

/// The output of git in `root`. A git hook sets variables that name another
/// folder, so git gets none of them.
fn git(root: &Path, args: &[&str]) -> Option<String> {
    let mut git = Command::new("git");
    for (name, _) in std::env::vars_os() {
        if name.to_string_lossy().starts_with("GIT_") {
            git.env_remove(name);
        }
    }
    let out = git
        .env("TZ", "UTC")
        .arg("-C")
        .arg(root)
        .args(args)
        .output()
        .ok()?;
    let text = String::from_utf8(out.stdout).ok()?;
    out.status.success().then(|| text.trim_end().to_owned())
}
