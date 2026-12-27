//! `exobrain deny-scan`: scan files for the strings of a deny list.
//!
//! The list holds one case-insensitive fixed string per line, and the prefix
//! `word:` makes an entry match only as a whole word. The verb asks
//! git for the tracked files under each path, so a build output or an
//! ignored file is out of scope. A path of the call that lies outside every
//! git repository has no tracked files, so the verb walks it whole and names
//! each entry that it skips. Each match prints `<file>:<line>: <entry>` on
//! stderr. The verb has no result, so stdout stays empty.

use std::collections::{BTreeSet, HashSet};
use std::ffi::{OsStr, OsString};
use std::fs::{self, DirEntry};
use std::io::ErrorKind;
use std::ops::Range;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::process::Output;

use aho_corasick::AhoCorasick;

use crate::cli::deny_scan::DenyScanArgs;
use crate::error::Error;
use crate::origin::{git, holds_git, repository_above};
use crate::output;

/// The exit code when at least one file holds an entry of the list.
pub const FOUND: u8 = 1;

/// The prefix, in any case, of an entry that matches only as a whole word.
const WORD: &str = "word:";

/// One entry of a deny list: its text as the list writes it, the lowercase
/// form that the matcher reads, and whether it matches only as a whole word.
struct Entry {
    text: String,
    folded: String,
    word: bool,
}

/// Parse a deny list: trim each line, skip a blank line and a line that
/// starts with `#`, and keep each entry once.
///
/// The error names the line of a [`WORD`] prefix with nothing after it. An
/// empty string would match every line.
fn entries(list: &str) -> Result<Vec<Entry>, String> {
    let mut seen = HashSet::new();
    let mut entries = Vec::new();
    for (index, line) in list.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (word, string) = match line.split_at_checked(WORD.len()) {
            Some((prefix, rest)) if prefix.eq_ignore_ascii_case(WORD) => (true, rest.trim_start()),
            _ => (false, line),
        };
        if string.is_empty() {
            return Err(format!("line {}: `{line}` has no text after it", index + 1));
        }
        let folded = string.to_lowercase();
        if seen.insert((word, folded.clone())) {
            entries.push(Entry {
                text: line.to_owned(),
                folded,
                word,
            });
        }
    }
    Ok(entries)
}

/// Whether the match at `span` of `line` is a whole word: no letter and no
/// digit touches it. An underscore and a hyphen are boundaries.
fn is_word(line: &str, span: Range<usize>) -> bool {
    let before = line[..span.start].chars().next_back();
    let after = line[span.end..].chars().next();
    !before.into_iter().chain(after).any(char::is_alphanumeric)
}

/// The folder that git runs in for one path, and the pathspec of the path
/// inside it.
fn split(path: &Path) -> Result<(PathBuf, PathBuf), Error> {
    let meta = fs::metadata(path).map_err(|source| Error::Io {
        what: format!("path {}", path.display()),
        source,
    })?;
    if meta.is_dir() {
        return Ok((path.to_path_buf(), PathBuf::from(".")));
    }
    let dir = match path.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent.to_path_buf(),
        _ => PathBuf::from("."),
    };
    let name = path.file_name().map_or_else(|| path.into(), PathBuf::from);
    Ok((dir, name))
}

/// One file to read, and the rule that put it in scope.
struct Target {
    path: PathBuf,
    /// The file comes from a whole scan, which names each file it skips.
    whole: bool,
}

/// Say on stderr that a whole scan leaves something out.
fn skipped(path: &Path, reason: &str) {
    output::note(&format!(
        "exobrain deny-scan: skipped {}: {reason}",
        path.display()
    ));
}

/// Run git in `dir` with untranslated messages.
fn run_git<I, S>(dir: &Path, args: I) -> Result<Output, Error>
where
    I: IntoIterator<Item = S>,
    S: AsRef<OsStr>,
{
    git()
        .env("LC_ALL", "C")
        .arg("-C")
        .arg(dir)
        .args(args)
        .output()
        .map_err(|source| Error::Io {
            what: "git".to_owned(),
            source,
        })
}

/// Each file that git tracks under `spec` in `dir`, or `None` when `dir`
/// lies outside every git repository.
///
/// Git reports a broken repository with the words it uses for no repository
/// at all, so `None` needs both that report and a filesystem that holds no
/// repository above `dir`. Every other failure of git is an error.
fn tracked(dir: &Path, spec: &Path, exclude: &[String]) -> Result<Option<Vec<Target>>, Error> {
    let mut args: Vec<OsString> = ["ls-files", "-z", "--"].map(OsString::from).to_vec();
    args.push(spec.into());
    args.extend(
        exclude
            .iter()
            .map(|pathspec| format!(":(top,exclude){pathspec}").into()),
    );
    let listed = run_git(dir, &args)?;
    if !listed.status.success() {
        let mut reason = String::from_utf8_lossy(&listed.stderr).trim().to_owned();
        if reason.contains("not a git repository") {
            match repository_above(dir)? {
                None => return Ok(None),
                Some(root) => {
                    reason = format!("the repository at {} is broken: {reason}", root.display());
                }
            }
        }
        return Err(Error::GitFiles {
            path: dir.display().to_string(),
            reason,
        });
    }
    // In a git folder with no work tree, `ls-files` succeeds and lists
    // nothing, which would read as a clean scan.
    let inside = run_git(dir, ["rev-parse", "--is-inside-work-tree"])?;
    if !inside.status.success() || inside.stdout.trim_ascii() != b"true" {
        return Err(Error::NotGit(dir.display().to_string()));
    }
    let here = dir == Path::new(".");
    Ok(Some(
        listed
            .stdout
            .split(|byte| *byte == 0)
            .filter(|rel| !rel.is_empty())
            .map(|rel| {
                let rel = Path::new(OsStr::from_bytes(rel));
                Target {
                    path: if here {
                        rel.to_path_buf()
                    } else {
                        dir.join(rel)
                    },
                    whole: false,
                }
            })
            .collect(),
    ))
}

/// Collect each regular file under `dir`, a folder outside every git
/// repository, in name order.
///
/// A nested repository keeps the rule of a repository: git names its files.
fn walk(dir: &Path, exclude: &[String], targets: &mut Vec<Target>) -> Result<(), Error> {
    let failed = |source| Error::Io {
        what: format!("folder {}", dir.display()),
        source,
    };
    let mut children = fs::read_dir(dir)
        .map_err(failed)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(failed)?;
    children.sort_by_key(DirEntry::file_name);
    for child in children {
        let path = child.path();
        let kind = child.file_type().map_err(failed)?;
        if kind.is_file() {
            targets.push(Target { path, whole: true });
        } else if kind.is_symlink() {
            skipped(&path, "a symbolic link");
        } else if !kind.is_dir() {
            skipped(&path, "not a regular file");
        } else if holds_git(&path)? {
            let files = tracked(&path, Path::new("."), exclude)?
                .ok_or_else(|| Error::NotGit(path.display().to_string()))?;
            skipped(&path, "the files that its git repository does not track");
            targets.extend(files);
        } else {
            walk(&path, exclude, targets)?;
        }
    }
    Ok(())
}

/// Each file to scan under one path that the call names.
fn named(path: &Path, exclude: &[String]) -> Result<Vec<Target>, Error> {
    let (dir, spec) = split(path)?;
    if let Some(files) = tracked(&dir, &spec, exclude)? {
        return Ok(files);
    }
    let mut targets = Vec::new();
    if path.is_dir() {
        walk(path, exclude, &mut targets)?;
        if targets.is_empty() {
            output::note(&format!(
                "exobrain deny-scan: {} holds no file to scan",
                path.display()
            ));
        }
    } else if path.is_file() {
        targets.push(Target {
            path: path.to_path_buf(),
            whole: true,
        });
    } else {
        skipped(path, "not a regular file");
    }
    Ok(targets)
}

/// Print each match of one file and count them.
///
/// A tracked file that the work tree no longer holds, a tracked file that is
/// not a regular file, and a file with a NUL byte match nothing.
fn scan(target: &Target, matcher: &AhoCorasick, entries: &[Entry]) -> Result<usize, Error> {
    let file = target.path.as_path();
    let failed = |source| Error::Io {
        what: format!("file {}", file.display()),
        source,
    };
    if !target.whole {
        match fs::symlink_metadata(file) {
            Ok(meta) if meta.is_file() => {}
            Ok(_) => return Ok(0),
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(0),
            Err(source) => return Err(failed(source)),
        }
    }
    let bytes = fs::read(file).map_err(failed)?;
    if bytes.contains(&0) {
        if target.whole {
            skipped(file, "it holds a NUL byte");
        }
        return Ok(0);
    }
    let text = String::from_utf8_lossy(&bytes);
    let mut found = 0;
    for (index, line) in text.lines().enumerate() {
        let folded = line.to_lowercase();
        let hits: BTreeSet<usize> = matcher
            .find_overlapping_iter(&folded)
            .filter(|m| !entries[m.pattern().as_usize()].word || is_word(&folded, m.range()))
            .map(|m| m.pattern().as_usize())
            .collect();
        for hit in hits {
            output::note(&format!(
                "{}:{}: {}",
                file.display(),
                index + 1,
                entries[hit].text
            ));
            found += 1;
        }
    }
    Ok(found)
}

/// Run the scan, returning the exit code.
///
/// # Errors
///
/// [`Error::Io`] when git does not run or when the list, a path, or a file
/// in scope cannot be read, [`Error::DenyList`] when the list holds no
/// entry or a `word:` with no text, [`Error::NotGit`] when a path is in a
/// git folder with no work tree or when the call names no path and runs
/// outside every repository, and [`Error::GitFiles`] when git cannot list
/// the files.
pub fn run(args: &DenyScanArgs) -> Result<u8, Error> {
    let list = fs::read_to_string(&args.list).map_err(|source| Error::Io {
        what: format!("deny list {}", args.list.display()),
        source,
    })?;
    let entries = entries(&list)
        .map_err(|reason| Error::DenyList(format!("{}: {reason}", args.list.display())))?;
    if entries.is_empty() {
        return Err(Error::DenyList(format!(
            "{} holds no entry",
            args.list.display()
        )));
    }
    let matcher = AhoCorasick::new(entries.iter().map(|e| e.folded.as_str()))
        .map_err(|e| Error::DenyList(format!("{}: {e}", args.list.display())))?;
    let mut targets = Vec::new();
    if args.paths.is_empty() {
        // Only a path that the call names is scanned whole, so a call from
        // the wrong folder fails.
        let here = Path::new(".");
        let files =
            tracked(here, here, &args.exclude)?.ok_or_else(|| Error::NotGit(".".to_owned()))?;
        targets.extend(files);
    }
    for path in &args.paths {
        targets.extend(named(path, &args.exclude)?);
    }
    let mut seen = HashSet::new();
    let mut found = 0;
    for target in &targets {
        if seen.insert(&target.path) {
            found += scan(target, &matcher, &entries)?;
        }
    }
    Ok(if found == 0 { 0 } else { FOUND })
}
