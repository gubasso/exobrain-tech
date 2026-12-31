//! The repository of the working folder: its project folder and each of its
//! worktrees. It reads the project and changes nothing.

use std::path::{Path, PathBuf};

use super::git::{REAL, fields, git_in, line, path, run};
use crate::error::{Failure, Kind};

/// What git says about one checkout.
pub(super) struct Checkout {
    /// The top folder.
    pub top: PathBuf,
    /// The git folder that all worktrees share.
    pub common: PathBuf,
    /// The git folder of this worktree alone.
    pub git_dir: PathBuf,
    /// The object format, `sha1` or `sha256`.
    pub format: String,
    /// Whether the index refers to a second file.
    pub split_index: bool,
}

/// One entry of `git worktree list`.
#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct Worktree {
    /// The top folder.
    pub path: PathBuf,
    /// The commit of `HEAD`, absent before the first commit.
    pub head: Option<String>,
    /// The branch, absent on a detached `HEAD`.
    pub branch: Option<String>,
    bare: bool,
}

/// The repository of the working folder.
pub(super) struct Project {
    /// The current checkout.
    pub current: Checkout,
    /// The folder that the saves belong to: the main checkout, or the bare
    /// folder.
    pub folder: PathBuf,
    /// Whether [`Self::folder`] is a bare repository.
    pub bare: bool,
}

/// Ask git, started in `dir`, which checkout it is in.
pub(super) fn checkout(dir: &Path) -> Result<Checkout, Failure> {
    let out = run(git_in(dir).args([
        "rev-parse",
        "--path-format=absolute",
        "--show-toplevel",
        "--git-common-dir",
        "--git-dir",
        "--show-object-format",
        "--shared-index-path",
    ]))
    .map_err(|e| {
        if REAL.program.is_none() || e.message.contains("did not run") {
            return e;
        }
        Failure::new(
            Kind::NotARepository,
            "the folder is in no worktree of a git repository",
        )
        .at(&std::path::absolute(dir).unwrap_or_default().display())
        .because(&e.why.unwrap_or_default())
        .next("run the command in a worktree of a git repository")
    })?;
    let mut lines = out.split(|byte| *byte == b'\n');
    let mut next = || path(lines.next().unwrap_or_default());
    Ok(Checkout {
        top: next(),
        common: next(),
        git_dir: next(),
        format: next().display().to_string(),
        split_index: !next().as_os_str().is_empty(),
    })
}

/// Parse `git worktree list --porcelain -z`. An empty field ends an entry.
fn parse_worktrees(out: &[u8]) -> Vec<Worktree> {
    let mut worktrees = Vec::new();
    let mut entry = Worktree::default();
    for field in fields(out) {
        let mut parts = field.splitn(2, |byte| *byte == b' ');
        let key = parts.next().unwrap_or_default();
        let value = parts.next().unwrap_or_default();
        let text = || String::from_utf8_lossy(value).into_owned();
        match key {
            b"worktree" => entry.path = path(value),
            b"HEAD" => entry.head = Some(text()).filter(|id| id.bytes().any(|b| b != b'0')),
            b"branch" => {
                let name = text();
                entry.branch = Some(name.strip_prefix("refs/heads/").unwrap_or(&name).to_owned());
            }
            b"bare" => entry.bare = true,
            b"" => worktrees.push(std::mem::take(&mut entry)),
            _ => {}
        }
    }
    worktrees
}

impl Project {
    /// Find the repository of the working folder.
    pub(super) fn find() -> Result<Self, Failure> {
        Self::at(Path::new("."))
    }

    /// Find the repository of the folder `dir`.
    pub(super) fn at(dir: &Path) -> Result<Self, Failure> {
        let current = checkout(dir)?;
        if current.git_dir == current.common {
            let folder = current.top.clone();
            return Ok(Self {
                current,
                folder,
                bare: false,
            });
        }
        let first = list(&current.top)?.into_iter().next().unwrap_or_default();
        let bare = first.bare;
        let folder = if bare {
            current.common.clone()
        } else {
            first.path
        };
        let project = Self {
            current,
            folder,
            bare,
        };
        if !bare && !project.owns(&project.folder) {
            let why = format!("git names {}", project.folder.display());
            return Err(
                Failure::new(Kind::NoMainCheckout, "cannot find the main checkout")
                    .at(&project.current.top.display())
                    .because(&why)
                    .next(
                        "run the command in the main checkout, which saves each linked worktree too",
                    ),
            );
        }
        Ok(project)
    }

    /// Whether git, started in `dir`, leads back to this repository and to
    /// `dir` as the top folder.
    fn owns(&self, dir: &Path) -> bool {
        checkout(dir).is_ok_and(|found| found.top == dir && found.common == self.current.common)
    }

    /// Whether the working folder is in the main checkout.
    pub(super) fn in_main_checkout(&self) -> bool {
        self.current.top == self.folder
    }

    /// Each worktree that has files, the main checkout first, and the path
    /// of each one whose folder is gone.
    pub(super) fn worktrees(&self) -> Result<(Vec<Worktree>, Vec<Worktree>), Failure> {
        let mut entries = list(&self.current.top)?;
        if self.bare {
            entries.remove(0);
        } else if let Some(main) = entries.first_mut() {
            // Beside a separate git folder, git names that folder here.
            main.path.clone_from(&self.folder);
        }
        Ok(entries.into_iter().partition(|entry| {
            entry.path == self.folder || entry.path == self.current.top || self.owns(&entry.path)
        }))
    }

    /// The settings of the project that change how git reads a file.
    pub(super) fn file_settings(&self) -> Vec<String> {
        let names = r"^core\.(filemode|symlinks)$";
        // git exits 1 where no setting matches.
        line(
            git_in(&self.current.top).args(["config", "--get-regexp", names]),
            b"",
        )
        .unwrap_or_default()
        .lines()
        .map(|setting| setting.replacen(' ', "=", 1))
        .collect()
    }
}

fn list(dir: &Path) -> Result<Vec<Worktree>, Failure> {
    let out = run(git_in(dir).args(["worktree", "list", "--porcelain", "-z"]))?;
    Ok(parse_worktrees(&out))
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::parse_worktrees;

    #[test]
    fn a_worktree_list_keeps_what_each_entry_says() {
        let out = b"worktree /p/.bare\0bare\0\0\
            worktree /p/a b\0HEAD 0000\0branch refs/heads/x/y\0\0\
            worktree /p/c\0HEAD 12ab\0detached\0locked why\0\0";
        let found = parse_worktrees(out);
        assert!(found[0].bare);
        assert_eq!(found[1].path, Path::new("/p/a b"));
        assert_eq!(found[1].head, None);
        assert_eq!(found[1].branch.as_deref(), Some("x/y"));
        assert_eq!(found[2].head.as_deref(), Some("12ab"));
        assert_eq!(found[2].branch, None);
        assert_eq!(found.len(), 3);
    }
}
