//! `exobrain deny-scan`: scan the files that git tracks for the strings of
//! a deny list.
//!
//! The list holds one case-insensitive fixed string per line. The verb asks
//! git for the tracked files under each path, so a build output or an
//! ignored file is out of scope, and it reads each file as lines. Each
//! match prints `<file>:<line>: <entry>` on stderr. The verb has no result,
//! so stdout stays empty.

use std::collections::{BTreeSet, HashSet};
use std::ffi::OsStr;
use std::fs;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};

use aho_corasick::AhoCorasick;

use crate::cli::deny_scan::DenyScanArgs;
use crate::error::Error;
use crate::origin::git;
use crate::output;

/// The exit code when at least one file holds an entry of the list.
pub const FOUND: u8 = 1;

/// One entry of a deny list: its text as the list writes it, and the
/// lowercase form that the matcher reads.
struct Entry {
    text: String,
    folded: String,
}

/// Parse a deny list: trim each line, skip a blank line and a line that
/// starts with `#`, and keep each entry once.
fn entries(list: &str) -> Vec<Entry> {
    let mut seen = HashSet::new();
    list.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .filter_map(|line| {
            let folded = line.to_lowercase();
            seen.insert(folded.clone()).then(|| Entry {
                text: line.to_owned(),
                folded,
            })
        })
        .collect()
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

/// Each file that git tracks under `path`, as the path to read and the path
/// to print.
fn tracked(path: &Path, exclude: &[String]) -> Result<Vec<PathBuf>, Error> {
    let (dir, spec) = split(path)?;
    let mut command = git();
    command
        .arg("-C")
        .arg(&dir)
        .args(["ls-files", "-z", "--"])
        .arg(&spec);
    for pathspec in exclude {
        command.arg(format!(":(top,exclude){pathspec}"));
    }
    let output = command.output().map_err(|source| Error::Io {
        what: "git".to_owned(),
        source,
    })?;
    if !output.status.success() {
        let reason = String::from_utf8_lossy(&output.stderr).trim().to_owned();
        return Err(if reason.contains("not a git repository") {
            Error::NotGit(path.display().to_string())
        } else {
            Error::GitFiles {
                path: dir.display().to_string(),
                reason,
            }
        });
    }
    let here = dir == Path::new(".");
    Ok(output
        .stdout
        .split(|byte| *byte == 0)
        .filter(|rel| !rel.is_empty())
        .map(|rel| {
            let rel = Path::new(OsStr::from_bytes(rel));
            if here {
                rel.to_path_buf()
            } else {
                dir.join(rel)
            }
        })
        .collect())
}

/// Print each match of one file and count them.
///
/// A file that the work tree no longer holds, a file that is not a regular
/// file, and a file with a NUL byte hold no text, so they match nothing.
fn scan(file: &Path, matcher: &AhoCorasick, entries: &[Entry]) -> Result<usize, Error> {
    match fs::symlink_metadata(file) {
        Ok(meta) if meta.is_file() => {}
        Ok(_) => return Ok(0),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(0),
        Err(source) => {
            return Err(Error::Io {
                what: format!("file {}", file.display()),
                source,
            });
        }
    }
    let bytes = fs::read(file).map_err(|source| Error::Io {
        what: format!("file {}", file.display()),
        source,
    })?;
    if bytes.contains(&0) {
        return Ok(0);
    }
    let text = String::from_utf8_lossy(&bytes);
    let mut found = 0;
    for (index, line) in text.lines().enumerate() {
        let folded = line.to_lowercase();
        let hits: BTreeSet<usize> = matcher
            .find_overlapping_iter(&folded)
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
/// [`Error::Io`] when the list, a path, or a tracked file cannot be read,
/// [`Error::DenyList`] when the list holds no entry, [`Error::NotGit`] when
/// a path is outside a git work tree, and [`Error::GitFiles`] when git
/// cannot list the files.
pub fn run(args: &DenyScanArgs) -> Result<u8, Error> {
    let list = fs::read_to_string(&args.list).map_err(|source| Error::Io {
        what: format!("deny list {}", args.list.display()),
        source,
    })?;
    let entries = entries(&list);
    if entries.is_empty() {
        return Err(Error::DenyList(format!(
            "{} holds no entry",
            args.list.display()
        )));
    }
    let matcher = AhoCorasick::new(entries.iter().map(|e| e.folded.as_str()))
        .map_err(|e| Error::DenyList(format!("{}: {e}", args.list.display())))?;
    let default = [PathBuf::from(".")];
    let paths = if args.paths.is_empty() {
        &default[..]
    } else {
        &args.paths[..]
    };
    let mut files = Vec::new();
    for path in paths {
        files.extend(tracked(path, &args.exclude)?);
    }
    let mut seen = HashSet::new();
    let mut found = 0;
    for file in files {
        if seen.insert(file.clone()) {
            found += scan(&file, &matcher, &entries)?;
        }
    }
    Ok(if found == 0 { 0 } else { FOUND })
}
