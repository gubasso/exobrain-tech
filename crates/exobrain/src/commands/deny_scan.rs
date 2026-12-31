//! `exobrain deny-scan`: scan files for the strings of a deny list.
//!
//! The list holds one case-insensitive fixed string per line, and the prefix
//! `word:` makes an entry match only as a whole word. A line with the prefix
//! `allow:` is an exception: a match inside that exact name does not count.
//!
//! The verb asks git for the tracked files under each folder, so a build
//! output or an ignored file is out of scope. A file that the call names is in
//! scope, tracked or not. A folder of the call that lies outside every git
//! repository has no tracked files, so the verb walks it whole and names each
//! entry that it skips. A path of the call that gives nothing to read prints a
//! line on stderr that says why. Each match prints `<file>:<line>: <entry>` on
//! stdout, because the matches are the result.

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

/// The prefix, in any case, of an exception: an exact name that no entry
/// matches inside of.
const ALLOW: &str = "allow:";

/// What a line of a deny list asks for.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Form {
    /// An entry that matches inside a longer word too.
    Plain,
    /// An entry with the prefix [`WORD`].
    Word,
    /// An exception, with the prefix [`ALLOW`].
    Allow,
}

/// One entry of a deny list: its text as the list writes it, and whether it
/// matches only as a whole word.
struct Entry {
    text: String,
    word: bool,
}

/// A deny list: its entries, the matcher of their lowercase forms in the same
/// order, and the matcher of the lowercase exceptions.
struct DenyList {
    entries: Vec<Entry>,
    matcher: AhoCorasick,
    exceptions: AhoCorasick,
}

/// The form of a text that a match compares. The lowercase of a Greek sigma
/// depends on the letters around it, so both of its forms are one here.
fn folded(text: &str) -> String {
    text.to_lowercase().replace('ς', "σ")
}

/// The form of a trimmed line of a deny list, and its text with no prefix.
fn form(line: &str) -> (Form, &str) {
    for (prefix, form) in [(WORD, Form::Word), (ALLOW, Form::Allow)] {
        if let Some((start, rest)) = line.split_at_checked(prefix.len())
            && start.eq_ignore_ascii_case(prefix)
        {
            return (form, rest.trim_start());
        }
    }
    (Form::Plain, line)
}

impl DenyList {
    /// Parse a deny list: trim each line, skip a blank line and a line that
    /// starts with `#`, and keep each entry and each exception once.
    ///
    /// The error names the line of a [`WORD`] or an [`ALLOW`] prefix with
    /// nothing after it, because an empty string is in every line. A list
    /// with no entry is an error too, and an exception is not an entry.
    fn parse(list: &str) -> Result<Self, String> {
        let mut seen = HashSet::new();
        let mut entries = Vec::new();
        let mut strings = Vec::new();
        let mut exceptions = Vec::new();
        for (index, line) in list.lines().enumerate() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let (form, string) = form(line);
            if string.is_empty() {
                return Err(format!(
                    ": line {}: `{line}` has no text after it",
                    index + 1
                ));
            }
            let folded = folded(string);
            if !seen.insert((form, folded.clone())) {
                continue;
            }
            if form == Form::Allow {
                exceptions.push(folded);
            } else {
                entries.push(Entry {
                    text: line.to_owned(),
                    word: form == Form::Word,
                });
                strings.push(folded);
            }
        }
        if entries.is_empty() {
            return Err(" holds no entry".to_owned());
        }
        let matcher = |strings| AhoCorasick::new(strings).map_err(|e| format!(": {e}"));
        Ok(Self {
            entries,
            matcher: matcher(strings)?,
            exceptions: matcher(exceptions)?,
        })
    }

    /// The entries that `line` holds, each once, in the order of the list.
    ///
    /// A match that lies completely inside one occurrence of an exception
    /// does not count. Both spans are of the lowercase line.
    fn hits(&self, line: &str) -> impl Iterator<Item = &Entry> {
        let folded = folded(line);
        let mut matches = self
            .matcher
            .find_overlapping_iter(&folded)
            .filter(|m| !self.entries[m.pattern().as_usize()].word || is_word(&folded, m.range()))
            .peekable();
        let mut allowed = Vec::new();
        if matches.peek().is_some() {
            allowed.extend(
                self.exceptions
                    .find_overlapping_iter(&folded)
                    .map(|m| m.range())
                    .filter(|span| is_word(&folded, span.clone())),
            );
        }
        let hits: BTreeSet<usize> = matches
            .filter(|m| {
                !allowed
                    .iter()
                    .any(|span| span.start <= m.start() && m.end() <= span.end)
            })
            .map(|m| m.pattern().as_usize())
            .collect();
        hits.into_iter().map(|hit| &self.entries[hit])
    }
}

/// Whether the match at `span` of `line` is a whole word: no letter and no
/// digit touches it. An underscore, a dot, and a hyphen are boundaries.
fn is_word(line: &str, span: Range<usize>) -> bool {
    let before = line[..span.start].chars().next_back();
    let after = line[span.end..].chars().next();
    !before.into_iter().chain(after).any(char::is_alphanumeric)
}

/// The folder that holds a named file, and the name of the file inside it.
fn split(file: &Path) -> (PathBuf, PathBuf) {
    let dir = match file.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent.to_path_buf(),
        _ => PathBuf::from("."),
    };
    let name = file.file_name().map_or_else(|| file.into(), PathBuf::from);
    (dir, name)
}

/// The path of the report for `rel`, a path that git names in `dir`.
fn under(dir: &Path, rel: &Path) -> PathBuf {
    if dir == Path::new(".") {
        rel.to_path_buf()
    } else {
        dir.join(rel)
    }
}

/// One file to read, and the rule that put it in scope.
struct Target {
    path: PathBuf,
    /// The call names the file, or a whole scan found it. The scan follows a
    /// symbolic link here, and says when it skips the file.
    whole: bool,
}

/// The files to read under one path of the call.
struct Root {
    path: PathBuf,
    targets: Vec<Target>,
}

/// Say on stderr that the scan does not read something.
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

/// Each path that `git ls-files` lists in `dir` for `args`, less each
/// pathspec of `exclude`, or `None` when `dir` lies outside every git
/// repository.
///
/// Git reports a broken repository with the words it uses for no repository
/// at all, so `None` needs both that report and a filesystem that holds no
/// repository above `dir`. Every other failure of git is an error.
fn list(dir: &Path, args: &[&OsStr], exclude: &[String]) -> Result<Option<Vec<PathBuf>>, Error> {
    let failed = |stderr: &[u8]| Error::GitFiles {
        path: dir.display().to_string(),
        reason: String::from_utf8_lossy(stderr).trim().to_owned(),
    };
    // In a git folder with no work tree, `ls-files` succeeds and lists
    // nothing, which would read as a clean scan.
    let inside = run_git(dir, ["rev-parse", "--is-inside-work-tree"])?;
    if !inside.status.success() {
        let reason = String::from_utf8_lossy(&inside.stderr).trim().to_owned();
        if !reason.contains("not a git repository") {
            return Err(failed(&inside.stderr));
        }
        let Some(root) = repository_above(dir)? else {
            return Ok(None);
        };
        return Err(Error::GitFiles {
            path: dir.display().to_string(),
            reason: format!("the repository at {} is broken: {reason}", root.display()),
        });
    }
    if inside.stdout.trim_ascii() != b"true" {
        return Err(Error::NotGit(dir.display().to_string()));
    }
    let mut command: Vec<OsString> = ["ls-files", "-z"].map(OsString::from).to_vec();
    command.extend(args.iter().map(OsString::from));
    command.extend(
        exclude
            .iter()
            .map(|pathspec| format!(":(top,exclude){pathspec}").into()),
    );
    let listed = run_git(dir, &command)?;
    if !listed.status.success() {
        return Err(failed(&listed.stderr));
    }
    Ok(Some(
        listed
            .stdout
            .split(|byte| *byte == 0)
            .filter(|rel| !rel.is_empty())
            .map(|rel| PathBuf::from(OsStr::from_bytes(rel)))
            .collect(),
    ))
}

/// Each path that git tracks under the folder `dir`, or `None` when `dir`
/// lies outside every git repository.
fn tracked(dir: &Path, exclude: &[String]) -> Result<Option<Vec<PathBuf>>, Error> {
    list(dir, &["--", "."].map(OsStr::new), exclude)
}

/// Whether an `--exclude` matches the file `name` in `dir`, tracked or not,
/// or `None` when `dir` lies outside every git repository.
///
/// Only a file that git lists without the pathspecs, and not with them, is
/// excluded. A file that git never lists stays in scope.
fn excluded(dir: &Path, name: &Path, exclude: &[String]) -> Result<Option<bool>, Error> {
    let mut spec = OsString::from(":(literal)");
    spec.push(name);
    let args = [
        OsStr::new("--cached"),
        OsStr::new("--others"),
        OsStr::new("--"),
        &spec,
    ];
    let Some(kept) = list(dir, &args, exclude)? else {
        return Ok(None);
    };
    if exclude.is_empty() || !kept.is_empty() {
        return Ok(Some(false));
    }
    Ok(list(dir, &args, &[])?.map(|all| !all.is_empty()))
}

/// The targets that git names in `dir`.
fn in_repository(dir: &Path, files: &[PathBuf]) -> Vec<Target> {
    files
        .iter()
        .map(|rel| Target {
            path: under(dir, rel),
            whole: false,
        })
        .collect()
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
            let files = tracked(&path, exclude)?
                .ok_or_else(|| Error::NotGit(path.display().to_string()))?;
            skipped(&path, "the files that its git repository does not track");
            targets.extend(in_repository(&path, &files));
        } else {
            walk(&path, exclude, targets)?;
        }
    }
    Ok(())
}

/// Each tracked file to scan under a folder in a repository. With no such
/// file, say why.
fn folder(dir: &Path, files: &[PathBuf], exclude: &[String]) -> Result<Vec<Target>, Error> {
    if files.is_empty() {
        let hidden = !exclude.is_empty() && tracked(dir, &[])?.is_some_and(|all| !all.is_empty());
        skipped(
            dir,
            if hidden {
                "an --exclude matches each file that git tracks under it"
            } else {
                "git tracks no file under it"
            },
        );
    }
    Ok(in_repository(dir, files))
}

/// Each file to scan under one path that the call names. A symbolic link is
/// followed.
fn named(path: &Path, exclude: &[String]) -> Result<Vec<Target>, Error> {
    let meta = fs::metadata(path).map_err(|source| Error::Io {
        what: format!("path {}", path.display()),
        source,
    })?;
    let mut targets = Vec::new();
    if meta.is_dir() {
        if let Some(files) = tracked(path, exclude)? {
            return folder(path, &files, exclude);
        }
        walk(path, exclude, &mut targets)?;
        if targets.is_empty() {
            output::note(&format!(
                "exobrain deny-scan: {} holds no file to scan",
                path.display()
            ));
        }
        return Ok(targets);
    }
    let (dir, name) = split(path);
    let hidden = excluded(&dir, &name, exclude)?;
    // Inside a repository, a file keeps the name that a scan of its folder
    // gives it, so the report never holds one match twice.
    let path = match hidden {
        Some(_) => under(&dir, &name),
        None => path.to_path_buf(),
    };
    if hidden == Some(true) {
        skipped(&path, "an --exclude matches it");
    } else if meta.is_file() {
        targets.push(Target { path, whole: true });
    } else {
        skipped(&path, "not a regular file");
    }
    Ok(targets)
}

/// Print each match of one file and count them, or `None` when the scan
/// does not read the file.
///
/// The scan reads no tracked file that the work tree no longer holds, no
/// tracked file that is not a regular file, and no file with a NUL byte.
fn scan(file: &Path, whole: bool, list: &DenyList) -> Result<Option<usize>, Error> {
    let failed = |source| Error::Io {
        what: format!("file {}", file.display()),
        source,
    };
    if !whole {
        match fs::symlink_metadata(file) {
            Ok(meta) if meta.is_file() => {}
            Ok(_) => return Ok(None),
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
            Err(source) => return Err(failed(source)),
        }
    }
    let bytes = fs::read(file).map_err(failed)?;
    if bytes.contains(&0) {
        if whole {
            skipped(file, "it holds a NUL byte");
        }
        return Ok(None);
    }
    let text = String::from_utf8_lossy(&bytes);
    let mut found = 0;
    for (index, line) in text.lines().enumerate() {
        for entry in list.hits(line) {
            output::result(&format!(
                "{}:{}: {}\n",
                file.display(),
                index + 1,
                entry.text
            ));
            found += 1;
        }
    }
    Ok(Some(found))
}

/// Run the scan, returning the exit code.
///
/// # Errors
///
/// [`Error::Io`] when git does not run or when the list, a path, or a file
/// in scope cannot be read, [`Error::DenyList`] when the list holds no
/// entry or a prefix with no text, [`Error::NotGit`] when a path is in a
/// git folder with no work tree or when the call names no path and runs
/// outside every repository, and [`Error::GitFiles`] when git cannot list
/// the files.
pub fn run(args: &DenyScanArgs) -> Result<u8, Error> {
    let list = fs::read_to_string(&args.list).map_err(|source| Error::Io {
        what: format!("deny list {}", args.list.display()),
        source,
    })?;
    let list = DenyList::parse(&list)
        .map_err(|reason| Error::DenyList(format!("{}{reason}", args.list.display())))?;
    let mut roots = Vec::new();
    if args.paths.is_empty() {
        // Only a path that the call names is scanned whole, so a call from
        // the wrong folder fails.
        let here = Path::new(".");
        let files = tracked(here, &args.exclude)?.ok_or_else(|| Error::NotGit(".".to_owned()))?;
        roots.push(Root {
            path: here.to_path_buf(),
            targets: folder(here, &files, &args.exclude)?,
        });
    }
    for path in &args.paths {
        roots.push(Root {
            path: path.clone(),
            targets: named(path, &args.exclude)?,
        });
    }
    // A file can be in scope by its folder and by its own name. The scan
    // reads it once, by the stricter rule of its name.
    let whole: HashSet<&Path> = roots
        .iter()
        .flat_map(|root| &root.targets)
        .filter(|target| target.whole)
        .map(|target| target.path.as_path())
        .collect();
    let mut seen = HashSet::new();
    let mut read = HashSet::new();
    let mut found = 0;
    for root in &roots {
        for target in &root.targets {
            let file = target.path.as_path();
            if seen.insert(file)
                && let Some(matches) = scan(file, whole.contains(file), &list)?
            {
                read.insert(file);
                found += matches;
            }
        }
        // A target of a whole scan already has its own line.
        if !root.targets.is_empty()
            && root
                .targets
                .iter()
                .all(|target| !target.whole && !read.contains(target.path.as_path()))
        {
            skipped(
                &root.path,
                "each file that git tracks under it is deleted, is not a regular file, or holds a NUL byte",
            );
        }
    }
    Ok(if found == 0 { 0 } else { FOUND })
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::DenyList;

    /// A text of a few characters, some with an unusual lowercase form.
    fn text() -> impl Strategy<Value = String> {
        let special = prop::sample::select(vec!['a', 'B', '_', ' ', '1', 'É', 'Σ', 'ς', 'İ', 'ß']);
        prop_oneof![
            prop::collection::vec(special, 1..6).prop_map(String::from_iter),
            ".{1,8}",
        ]
    }

    /// A text that a list can hold as an entry with no prefix.
    fn entry() -> impl Strategy<Value = String> {
        text()
            .prop_map(|text| text.trim().to_owned())
            .prop_filter("a plain entry", |text| {
                !text.is_empty() && !text.starts_with('#') && !text.contains(':')
            })
    }

    fn hits(list: &str, line: &str) -> Vec<String> {
        let list = DenyList::parse(list).unwrap();
        list.hits(line).map(|entry| entry.text.clone()).collect()
    }

    proptest! {
        #[test]
        fn no_list_and_no_line_makes_a_scan_panic(list in "(?s).*", rest in text(), line in ".*") {
            for list in [&list, &rest, &format!("word:{rest}\nallow:{rest}\n{rest}")] {
                if let Ok(list) = DenyList::parse(list) {
                    let _ = list.hits(&line).count();
                    let _ = list.hits(&format!("{line}{rest}{line}")).count();
                }
            }
        }

        #[test]
        fn an_entry_is_found_in_each_line_that_holds_it(
            entry in entry(),
            before in text(),
            after in text(),
        ) {
            let list = format!("# comment\n\n  {entry}  \n");
            for line in [format!("{before}{entry}{after}"), entry.to_lowercase()] {
                prop_assert_eq!(hits(&list, &line), [entry.clone()], "{:?}", line);
            }
        }

        #[test]
        fn a_whole_word_needs_a_boundary_and_an_exception_wins(entry in "[a-z]{1,6}") {
            let word = format!("word:{entry}");
            let both = format!("{entry}\nallow:{entry}_x");
            for (list, line, found) in [
                (&word, format!("x-{entry}_x"), Some(&word)),
                (&word, format!("{entry}x"), None),
                (&both, format!("{entry}_x"), None),
                (&both, format!("{entry}_x {entry}"), Some(&entry)),
            ] {
                let found: Vec<String> = found.cloned().into_iter().collect();
                prop_assert_eq!(hits(list, &line), found, "{:?} in {:?}", list, line);
            }
        }
    }
}
