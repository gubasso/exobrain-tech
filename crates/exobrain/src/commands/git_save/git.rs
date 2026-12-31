//! How `git-save` runs git, and how it looks at a file.
//!
//! Every git process of a save starts in [`git_in`], so the switches for
//! hooks, for programs of the configuration, and for the network stand here
//! once. The switch for filters is [`super::store::ATTRIBUTES`].

use std::ffi::OsString;
use std::io::Read as _;
use std::io::Write as _;
use std::os::unix::ffi::OsStringExt as _;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::LazyLock;

use crate::error::{Failure, Kind};

/// Run no hook file, no hook of the configuration for an event that these
/// commands fire, and no file system monitor.
const NO_PROGRAMS: [&str; 6] = [
    "core.hooksPath=/dev/null",
    "hook.reference-transaction.enabled=false",
    "hook.post-index-change.enabled=false",
    "hook.pre-auto-gc.enabled=false",
    "core.fsmonitor=false",
    // git starts `git status` in a submodule without this.
    "diff.ignoreSubmodules=dirty",
];

/// Reach only a repository on this machine, and fetch no absent object of a
/// partial clone. `GIT_ALLOW_PROTOCOL` binds each child process too.
const NO_NETWORK: [(&str, &str); 2] = [("GIT_ALLOW_PROTOCOL", "file"), ("GIT_NO_LAZY_FETCH", "1")];

/// The line by which each copy of the script is known.
pub(super) const SCRIPT_MARK: &str = "# exobrain git-save setup wrote this script.";

/// The variable in which the script names itself to `run`.
const CALLED: &str = "EXOBRAIN_GIT_SAVE_SCRIPT";

/// The places where a git or the script can stand.
pub(super) struct Places {
    /// The path `git` in each folder of the `PATH`.
    on_path: Vec<PathBuf>,
    /// The script that was called, where one was.
    called: Option<PathBuf>,
    /// Where the script that counts stands in `on_path`.
    script: Option<usize>,
}

impl Places {
    /// The places of this call, or of `setup`, which no script calls.
    pub(super) fn find(is_setup: bool) -> Self {
        let on_path = each_on_path("git");
        let called = std::env::var_os(CALLED)
            .filter(|_| !is_setup)
            .and_then(|script| std::path::absolute(script).ok())
            .filter(|script| is_script(script));
        // A wrapper behind another script can start this one, so only its own
        // place on the `PATH` counts.
        let script = on_path.iter().position(|file| {
            called
                .as_ref()
                .map_or_else(|| is_script(file), |called| called == file)
        });
        Self {
            on_path,
            called,
            script,
        }
    }

    /// The first git behind the script on the `PATH`.
    fn behind(&self, is_git: impl Fn(&PathBuf) -> bool) -> Option<PathBuf> {
        let files = &self.on_path[self.script?..];
        files.iter().find(|file| is_git(file)).cloned()
    }

    /// Each git that a script names.
    fn recorded(&self) -> impl Iterator<Item = PathBuf> {
        let scripts = self.called.iter().chain(&self.on_path).cloned();
        scripts
            .chain(super::setup::script_path())
            .filter(|file| is_script(file))
            .filter_map(|script| {
                let text = std::fs::read(script).ok()?;
                super::setup::git_in(&String::from_utf8_lossy(&text))
            })
    }

    /// The git of this call.
    fn git(&self) -> Option<PathBuf> {
        let is_git = |file: &PathBuf| is_program(file) && !is_script(file);
        let first = || self.on_path.iter().find(|file| is_git(file)).cloned();
        let recorded = || self.recorded().find(is_git);
        if self.called.is_none() && self.script.is_none() {
            return first().or_else(recorded);
        }
        self.behind(is_git).or_else(recorded).or_else(first)
    }

    /// The git that `setup` records. One in front of the script can be a
    /// wrapper that starts the script, and a clean-up of the Nix store can
    /// delete one there.
    pub(super) fn git_to_record(&self) -> Option<PathBuf> {
        let store = crate::variables::store_dir().value;
        let is_git =
            |file: &PathBuf| is_program(file) && !is_script(file) && !file.starts_with(&store);
        let first = || self.on_path.iter().find(|file| is_git(file)).cloned();
        self.behind(is_git)
            .or_else(|| self.recorded().find(is_git))
            .or_else(|| first().filter(|_| self.script.is_none()))
    }
}

/// The git that does the work.
pub(super) struct RealGit {
    /// Its full path, or nothing where none exists.
    pub program: Option<PathBuf>,
    /// The `PATH` with no folder of the script. It holds the folder of the
    /// git, so it is not empty, which means the current folder.
    path: OsString,
}

/// The real git, found once.
pub(super) static REAL: LazyLock<RealGit> = LazyLock::new(|| {
    let places = Places::find(false);
    let program = places.git();
    let others = places.on_path.iter().filter(|file| !is_script(file));
    let mut folders: Vec<&Path> = others.filter_map(|file| file.parent()).collect();
    if let Some(folder) = program.as_deref().and_then(Path::parent)
        && !folders.contains(&folder)
    {
        folders.push(folder);
    }
    RealGit {
        path: std::env::join_paths(folders).unwrap_or_default(),
        program,
    }
});

/// The error of a call that finds no git.
pub(super) fn no_git() -> Failure {
    let path = std::env::var_os("PATH").unwrap_or_default();
    let mut recorded: Vec<String> = Vec::new();
    for git in Places::find(false).recorded() {
        let git = git.display().to_string();
        if !recorded.contains(&git) {
            recorded.push(git);
        }
    }
    let why = if recorded.is_empty() {
        "the script names no git either".to_owned()
    } else {
        format!("the script names {}, which is no git", recorded.join(", "))
    };
    Failure::new(
        Kind::GitFailed,
        "there is no git behind the script on the PATH",
    )
    .at(&format!("PATH={}", path.display()))
    .because(&why)
    .next("install git, and run `exobrain git-save setup` with it on the PATH")
}

/// Start the real git with no variable of the script.
pub(super) fn real_git() -> Result<Command, Failure> {
    let mut git = Command::new(REAL.program.as_deref().ok_or_else(no_git)?);
    git.env_remove(CALLED);
    Ok(git)
}

/// The full path of `name` in each folder of the `PATH`. An empty entry means
/// the current folder, where a project can hold a program, so it is left out.
fn each_on_path(name: &str) -> Vec<PathBuf> {
    let path = std::env::var_os("PATH").unwrap_or_default();
    std::env::split_paths(&path)
        .filter(|folder| !folder.as_os_str().is_empty())
        .filter_map(|folder| std::path::absolute(folder.join(name)).ok())
        .collect()
}

/// The first program with this name on the `PATH`, with no link resolved.
pub(super) fn on_path(name: &str) -> Option<PathBuf> {
    each_on_path(name).into_iter().find(|file| is_program(file))
}

fn is_program(file: &Path) -> bool {
    std::fs::metadata(file)
        .is_ok_and(|found| found.is_file() && found.permissions().mode() & 0o111 != 0)
}

/// Whether a file is the script, a link to it, or a copy.
pub(super) fn is_script(file: &Path) -> bool {
    let mut head = Vec::new();
    std::fs::File::open(file)
        .and_then(|file| file.take(256).read_to_end(&mut head))
        .is_ok_and(|_| String::from_utf8_lossy(&head).contains(SCRIPT_MARK))
}

/// A git command in `dir` that runs no hook and reaches no network.
pub(super) fn git_in(dir: &Path) -> Command {
    // With no git, `feed` starts nothing, and this path is no program.
    let program = REAL.program.as_deref().unwrap_or_else(|| Path::new("/"));
    let mut git = crate::origin::without_repository(Command::new(program));
    git.current_dir(dir)
        .env_remove(CALLED)
        .env("PATH", &REAL.path)
        .envs(NO_NETWORK)
        .env("GIT_OPTIONAL_LOCKS", "0")
        .env("GIT_LITERAL_PATHSPECS", "1")
        .arg("--no-pager");
    // With no identity, git asks the network for the name of the host.
    for role in ["AUTHOR", "COMMITTER"] {
        git.env(format!("GIT_{role}_NAME"), "exobrain git-save")
            .env(format!("GIT_{role}_EMAIL"), "git-save@localhost");
    }
    for setting in NO_PROGRAMS {
        git.args(["-c", setting]);
    }
    git
}

/// Run a git command with `input` on its stdin, and return its stdout.
pub(super) fn feed(git: &mut Command, input: &[u8]) -> Result<Vec<u8>, Failure> {
    if REAL.program.is_none() {
        return Err(no_git());
    }
    let absent = |e| Failure::new(Kind::GitFailed, "git did not run").because(&e);
    let mut child = git
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(absent)?;
    let stdin = child.stdin.take();
    let output = std::thread::scope(|scope| {
        // A git that stops early closes its stdin. Its exit code tells why.
        scope.spawn(move || stdin.map(|mut pipe| pipe.write_all(input)));
        child.wait_with_output()
    })
    .map_err(absent)?;
    if output.status.success() {
        return Ok(output.stdout);
    }
    let reason = String::from_utf8_lossy(&output.stderr);
    Err(Failure::new(Kind::GitFailed, "git failed").because(&reason.trim()))
}

/// Run a git command, and return its stdout.
pub(super) fn run(git: &mut Command) -> Result<Vec<u8>, Failure> {
    feed(git, b"")
}

/// Run a git command that prints one line, such as an object id.
pub(super) fn line(git: &mut Command, input: &[u8]) -> Result<String, Failure> {
    let out = feed(git, input)?;
    Ok(String::from_utf8_lossy(&out).trim_end().to_owned())
}

/// The parts of an output that a NUL ends.
pub(super) fn fields(out: &[u8]) -> impl Iterator<Item = &[u8]> {
    let mut parts = out.split(|byte| *byte == 0);
    // What follows the last NUL is no field.
    parts.next_back();
    parts
}

/// A path from the bytes that git prints.
pub(super) fn path(bytes: &[u8]) -> PathBuf {
    PathBuf::from(OsString::from_vec(bytes.to_vec()))
}

/// What stands at a path below a worktree.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Place {
    /// Nothing, so a file can be written.
    Absent,
    /// A file or a link.
    File,
    /// Something that a file cannot replace, or a link on the way.
    Blocked(String),
    /// A device, a FIFO, or a socket, there or on the way. It hides the file.
    Special(String),
}

/// Look at `file` below `top`, and follow no link.
pub(super) fn place(top: &Path, file: &Path) -> Place {
    let mut at = top.to_path_buf();
    let mut parts = file.components().peekable();
    while let Some(part) = parts.next() {
        at.push(part);
        let Ok(found) = std::fs::symlink_metadata(&at) else {
            return Place::Absent;
        };
        let last = parts.peek().is_none();
        let below = at.strip_prefix(top).unwrap_or(&at).display();
        if !(found.is_file() || found.is_symlink() || found.is_dir()) {
            return Place::Special(format!("a special file stands at {below}"));
        }
        match (last, found.is_dir()) {
            (true, false) => return Place::File,
            (true, true) => return Place::Blocked("a folder stands there".to_owned()),
            (false, true) => {}
            (false, false) => {
                let what = if found.is_symlink() { "link" } else { "file" };
                return Place::Blocked(format!("a {what} stands at {below}"));
            }
        }
    }
    Place::Absent
}

/// A folder for temporary files that only the user can read. It goes when
/// the value drops.
pub(super) struct Temporary(pub(super) PathBuf);

impl Temporary {
    pub(super) fn new() -> Result<Self, Failure> {
        let now = jiff::Timestamp::now().as_nanosecond();
        let name = format!("exobrain-git-save-{}-{now}", std::process::id());
        let folder = std::env::temp_dir().join(name);
        private_folder(&folder, false)?;
        Ok(Self(folder))
    }
}

impl Drop for Temporary {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Make a folder with the mode 0700, its absent parents too with `parents`.
pub(super) fn private_folder(folder: &Path, parents: bool) -> Result<(), Failure> {
    use std::os::unix::fs::DirBuilderExt as _;
    std::fs::DirBuilder::new()
        .mode(0o700)
        .recursive(parents)
        .create(folder)
        .map_err(|e| Failure::folder(folder, &e))
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::{Place, fields, place};

    #[test]
    fn the_text_after_the_last_nul_is_no_field() {
        let parts: Vec<&[u8]> = fields(b"a\0\0b\0").collect();
        assert_eq!(parts, [&b"a"[..], b"", b"b"]);
        assert_eq!(fields(b"").count(), 0);
    }

    #[test]
    fn a_place_behind_a_link_or_a_file_is_blocked() {
        let dir = tempfile::tempdir().unwrap();
        let top = dir.path();
        std::fs::create_dir(top.join("d")).unwrap();
        std::fs::write(top.join("d/f"), "").unwrap();
        std::os::unix::fs::symlink("d", top.join("l")).unwrap();
        let at = |file: &str| place(top, Path::new(file));
        assert_eq!(at("d/f"), Place::File);
        assert_eq!(at("l"), Place::File);
        assert_eq!(at("x/y"), Place::Absent);
        for file in ["d", "l/f", "d/f/g"] {
            assert!(matches!(at(file), Place::Blocked(_)), "{file}");
        }
    }
}
