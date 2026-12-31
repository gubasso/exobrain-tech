//! The landing of the embedded skills, and the record that attributes it.
//!
//! A landing copies whole skill packages under each of [`ROOTS`] of one
//! [`Target`], the home or a project. The record lists the version of the
//! CLI, each skill, and the SHA-256 of each file as the CLI wrote it, so a
//! file whose digest matches is the CLI's own and any other is not.
//!
//! The record is written last. A pending file beside it, written before the
//! first change, lists the digests that the run is about to write. A run
//! that stops half way therefore leaves files that the next run can still
//! attribute, at any version of the CLI. The next run repairs them.
//!
//! No write and no deletion follows a symbolic link out of the target, and
//! none follows a link inside a skill's own folder. The paths of a record
//! are data of the project, so each one is checked before use.
//!
//! [`Target`] names a scope, [`inspect`] compares its landing with the
//! embedded skills and changes nothing, and [`in_both_scopes`] names each
//! skill that two targets hold. [`Session`] holds the lock of a target and
//! is the only way to change it.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::fs;
use std::io::{ErrorKind, Write as _};
use std::os::unix::fs::OpenOptionsExt as _;
use std::path::{Path, PathBuf};

use rustix::fs::FlockOperation;
use serde::{Deserialize, Serialize};
use sha2::{Digest as _, Sha256};

use crate::commands::skill::{ENTRY, SKILLS, Skill};
use crate::error::Error;
use crate::{origin, stamp};

/// The skill folders that the CLI writes, relative to the home and to the
/// root of a project alike: the one of Claude Code and the one of Codex.
pub const ROOTS: [&str; 2] = [".claude/skills", ".agents/skills"];

/// The version of the running CLI.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// The schema of the record and of the pending file.
const SCHEMA: u32 = 1;

/// The name of the record, in the state folder or in `.exobrain/`.
const RECORD: &str = "skills.json";

/// The name of the pending file, beside the record.
const PENDING: &str = "skills.pending.json";

/// The folder of a project that holds the record.
const PROJECT_FOLDER: &str = ".exobrain";

/// The one name of a temporary file. Each run holds the lock of its target,
/// so one name is enough, and a run removes what a stopped one left.
const TEMPORARY: &str = ".exobrain-landing.tmp";

/// Where a landing goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scope {
    /// The home, for a CLI that the host installs.
    Host,
    /// The git work tree of the working folder, for a CLI that it pins.
    Project,
}

impl Scope {
    /// The word of the scope, as `--scope` takes it.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Host => "host",
            Self::Project => "project",
        }
    }
}

/// One place that can hold a landing.
#[derive(Debug, Clone)]
pub struct Target {
    /// The scope of the place.
    pub scope: Scope,
    /// The canonical folder that holds each of [`ROOTS`].
    pub root: PathBuf,
    /// The folder that holds the record.
    folder: PathBuf,
}

impl Target {
    /// The target of `scope` for the current process.
    ///
    /// # Errors
    ///
    /// No absolute home at the host scope. No git work tree at the project
    /// scope, or a work tree whose root is the home.
    pub fn of(scope: Scope) -> Result<Self, Error> {
        match scope {
            Scope::Host => {
                let root = home()?;
                let state = stamp::state_root()
                    .filter(|root| root.is_absolute())
                    .ok_or_else(|| {
                        Error::Landing("XDG_STATE_HOME is not an absolute path".to_owned())
                    })?;
                Ok(Self {
                    scope,
                    root,
                    folder: state.join("exobrain"),
                })
            }
            Scope::Project => {
                let root = origin::checkout()?.root;
                if home().is_ok_and(|home| home == root) {
                    return Err(Error::Landing(format!(
                        "the git work tree {} is the home; use --scope host",
                        root.display()
                    )));
                }
                let folder = root.join(PROJECT_FOLDER);
                Ok(Self {
                    scope,
                    root,
                    folder,
                })
            }
        }
    }

    /// The path of the landing record.
    #[must_use]
    pub fn record_path(&self) -> PathBuf {
        self.folder.join(RECORD)
    }

    fn pending_path(&self) -> PathBuf {
        self.folder.join(PENDING)
    }

    /// Whether a runtime finds a skill named `name` here, whoever wrote it.
    #[must_use]
    pub fn holds(&self, name: &str) -> bool {
        ROOTS
            .iter()
            .any(|root| self.root.join(root).join(name).join(ENTRY).exists())
    }

    /// Refuse a skill folder or a project record folder that leads out of
    /// the target.
    fn guard(&self) -> Result<(), Error> {
        for root in ROOTS {
            stays_inside(&self.root, root)?;
        }
        if self.scope == Scope::Project {
            stays_inside(&self.root, PROJECT_FOLDER)?;
        }
        Ok(())
    }
}

/// The name of each embedded skill that both targets hold.
#[must_use]
pub fn in_both_scopes(one: &Target, other: &Target) -> Vec<&'static str> {
    SKILLS
        .iter()
        .map(|skill| skill.name)
        .filter(|name| one.holds(name) && other.holds(name))
        .collect()
}

/// The canonical home.
fn home() -> Result<PathBuf, Error> {
    let home = std::env::var_os("HOME")
        .map(PathBuf::from)
        .filter(|home| home.is_absolute())
        .ok_or_else(|| Error::Landing("HOME is not an absolute path".to_owned()))?;
    fs::canonicalize(&home).map_err(|source| io(format!("read {}", home.display()), source))
}

const fn io(what: String, source: std::io::Error) -> Error {
    Error::Io { what, source }
}

/// Walk `relative` below the canonical `root`, and refuse a component that
/// is not a folder or that a symbolic link takes out of `root`.
fn stays_inside(root: &Path, relative: &str) -> Result<(), Error> {
    let mut current = root.to_path_buf();
    for part in relative.split('/') {
        current.push(part);
        let shown = current.display().to_string();
        match fs::symlink_metadata(&current) {
            Err(source) if source.kind() == ErrorKind::NotFound => return Ok(()),
            Err(source) => return Err(io(format!("read {shown}"), source)),
            Ok(meta) if meta.is_symlink() => {
                current = fs::canonicalize(&current)
                    .map_err(|source| io(format!("follow the link {shown}"), source))?;
                if !current.starts_with(root) {
                    return Err(Error::Landing(format!(
                        "{shown} is a link to {}, outside {}",
                        current.display(),
                        root.display()
                    )));
                }
            }
            Ok(_) => {}
        }
        if !current.is_dir() {
            return Err(Error::Landing(format!("{shown} is not a folder")));
        }
    }
    Ok(())
}

/// Each file of a landing, by its path below the target, with its digest.
type Files = BTreeMap<String, String>;

/// The landing record.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Record {
    schema: u32,
    version: semver::Version,
    skills: BTreeMap<String, Files>,
}

/// The pending file: each digest that an unfinished run can have written.
#[derive(Debug, Default, Serialize, Deserialize)]
struct Pending {
    schema: u32,
    files: BTreeMap<String, BTreeSet<String>>,
}

/// Only the schema of a file, read before the rest of it.
#[derive(Deserialize)]
struct SchemaOnly {
    schema: u32,
}

/// The skill that owns the path `destination`, for a path that a landing
/// can write: one of [`ROOTS`], a skill folder, and a file below it.
fn owner(destination: &str) -> Option<&str> {
    let below = ROOTS
        .iter()
        .find_map(|root| destination.strip_prefix(root)?.strip_prefix('/'))?;
    let plain = |part: &str| !matches!(part, "" | "." | "..") && !part.contains('\0');
    let (skill, file) = below.split_once('/')?;
    (plain(skill) && file.split('/').all(plain)).then_some(skill)
}

/// Read a JSON file of the landing, where it exists.
fn read<T: for<'de> Deserialize<'de>>(path: &Path) -> Result<Option<T>, Error> {
    let shown = path.display();
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(source) if source.kind() == ErrorKind::NotFound => return Ok(None),
        Err(source) => return Err(io(format!("read {shown}"), source)),
    };
    let broken = |e: serde_json::Error| Error::Landing(format!("{shown} does not parse: {e}"));
    let SchemaOnly { schema } = serde_json::from_str(&text).map_err(broken)?;
    if schema != SCHEMA {
        return Err(Error::Landing(format!(
            "{shown} has schema {schema}, and exobrain {VERSION} reads schema {SCHEMA}"
        )));
    }
    serde_json::from_str(&text).map(Some).map_err(broken)
}

/// The version of the host landing, where it is older than the running CLI.
///
/// It reads the record alone. A record that cannot be read is no answer
/// here, because an inspection and the next run report it.
#[must_use]
pub fn older_host_landing() -> Option<semver::Version> {
    let target = Target::of(Scope::Host).ok()?;
    let record: Record = read(&target.record_path()).ok()??;
    let running = semver::Version::parse(VERSION).ok()?;
    (record.version < running).then_some(record.version)
}

/// What the record and the pending file say about one target.
#[derive(Debug, Default)]
struct Known {
    record: Option<Record>,
    pending: Option<Pending>,
    /// Each attributed path, with every digest that is the CLI's own.
    files: BTreeMap<String, BTreeSet<String>>,
}

impl Known {
    fn load(target: &Target) -> Result<Self, Error> {
        let record: Option<Record> = read(&target.record_path())?;
        let pending: Option<Pending> = read(&target.pending_path())?;
        let foreign = |file: PathBuf, path: &str| {
            Error::Landing(format!(
                "{} lists {path:?}, which is no file of a landed skill",
                file.display()
            ))
        };
        let mut files: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for (skill, listed) in record.iter().flat_map(|record| &record.skills) {
            for (path, digest) in listed {
                if owner(path) != Some(skill) {
                    return Err(foreign(target.record_path(), path));
                }
                files
                    .entry(path.clone())
                    .or_default()
                    .insert(digest.clone());
            }
        }
        for (path, digests) in pending.iter().flat_map(|pending| &pending.files) {
            if owner(path).is_none() {
                return Err(foreign(target.pending_path(), path));
            }
            files
                .entry(path.clone())
                .or_default()
                .extend(digests.iter().cloned());
        }
        Ok(Self {
            record,
            pending,
            files,
        })
    }

    /// Whether the target holds no landing, finished or not.
    const fn is_empty(&self) -> bool {
        self.record.is_none() && self.pending.is_none()
    }

    /// The digest that the record holds for `path`.
    fn recorded(&self, path: &str) -> Option<&String> {
        self.record
            .as_ref()?
            .skills
            .get(owner(path)?)
            .and_then(|files| files.get(path))
    }

    /// Whether a file of `skill` is attributed.
    fn holds(&self, skill: &str) -> bool {
        self.files.keys().any(|path| owner(path) == Some(skill))
    }
}

/// What the disk holds at the path of one file.
#[derive(Debug, PartialEq, Eq)]
enum OnDisk {
    Missing,
    File(String),
    /// A folder, a link, or a file that a link in the skill folder reaches.
    Other,
}

/// Read what `destination` is, and follow no link below its skill root.
fn on_disk(target: &Target, destination: &str) -> Result<OnDisk, Error> {
    let Some((root, below)) = ROOTS.iter().find_map(|root| {
        let below = destination.strip_prefix(root)?.strip_prefix('/')?;
        Some((root, below))
    }) else {
        return Ok(OnDisk::Other);
    };
    let mut current = target.root.join(root);
    let mut parts = below.split('/').peekable();
    while let Some(part) = parts.next() {
        current.push(part);
        let failed = |source| io(format!("read {}", current.display()), source);
        let meta = match fs::symlink_metadata(&current) {
            Ok(meta) => meta,
            Err(source) if source.kind() == ErrorKind::NotFound => return Ok(OnDisk::Missing),
            Err(source) => return Err(failed(source)),
        };
        if parts.peek().is_some() {
            if !meta.is_dir() {
                return Ok(OnDisk::Other);
            }
        } else if meta.is_file() {
            return Ok(OnDisk::File(digest(&fs::read(&current).map_err(failed)?)));
        }
    }
    Ok(OnDisk::Other)
}

pub(crate) fn digest(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .fold(String::new(), |mut hex, byte| {
            let _ = write!(hex, "{byte:02x}");
            hex
        })
}

/// How one file of a landing compares with the running CLI.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileStatus {
    /// The bytes are the ones that the running CLI carries.
    Current,
    /// The bytes are the CLI's own, from another version.
    Behind,
    /// The CLI carries the file, and the disk does not hold it.
    Missing,
    /// The bytes are not the CLI's own: somebody changed the file.
    Edited,
    /// The bytes are the CLI's own, and the running CLI carries no such file.
    Retired,
}

/// One file of a landing.
#[derive(Debug, Clone)]
pub struct SkillFile {
    /// The path below the target, with `/` between its parts.
    pub destination: String,
    /// How the file compares with the running CLI.
    pub status: FileStatus,
    /// The bytes that the running CLI carries for the path.
    shipped: Option<&'static str>,
}

impl SkillFile {
    /// The name of the skill that the file belongs to.
    #[must_use]
    pub fn skill(&self) -> &str {
        owner(&self.destination).unwrap_or_default()
    }
}

/// A landing beside the embedded skills.
#[derive(Debug, Clone)]
pub struct Inspection {
    /// The version that the record names. `None` is a first landing that
    /// stopped before it wrote its record.
    pub version: Option<semver::Version>,
    /// Whether a run stopped before it finished.
    pub interrupted: bool,
    /// Each file that the landing holds or lacks.
    pub files: Vec<SkillFile>,
    /// Each path in a skill folder that no record lists, below the target.
    pub unlisted: Vec<String>,
}

/// Compare the landing of `target` with the embedded skills.
///
/// It changes nothing. `None` is a target with no landing. A landing at the
/// host scope is compared with every embedded skill, and one at the project
/// scope with the skills that it holds.
///
/// # Errors
///
/// A record that does not parse, a skill folder that leads out of the
/// target, or a file that cannot be read.
pub fn inspect(target: &Target) -> Result<Option<Inspection>, Error> {
    let known = Known::load(target)?;
    if known.is_empty() {
        return Ok(None);
    }
    target.guard()?;
    let (files, unlisted) = compare(target, &known, &wanted(target.scope, &known, &[]))?;
    Ok(Some(Inspection {
        version: known.record.map(|record| record.version),
        interrupted: known.pending.is_some(),
        files,
        unlisted,
    }))
}

/// The skills that a landing holds after a run: every embedded skill at the
/// host scope, and the named and the landed ones at the project scope.
fn wanted(scope: Scope, known: &Known, named: &[&'static Skill]) -> Vec<&'static Skill> {
    SKILLS
        .iter()
        .filter(|skill| {
            scope == Scope::Host
                || named.iter().any(|named| named.name == skill.name)
                || known.holds(skill.name)
        })
        .collect()
}

/// The status of each file, and each unlisted path in a wanted skill folder.
fn compare(
    target: &Target,
    known: &Known,
    wanted: &[&'static Skill],
) -> Result<(Vec<SkillFile>, Vec<String>), Error> {
    let mut shipped: BTreeMap<String, &'static str> = BTreeMap::new();
    let mut unlisted = Vec::new();
    for root in ROOTS {
        for skill in wanted {
            let folder = format!("{root}/{}", skill.name);
            find_unlisted(target, known, folder.clone(), &mut unlisted)?;
            for (path, text) in skill.files {
                shipped.insert(format!("{folder}/{path}"), text);
            }
        }
    }
    let paths: BTreeSet<&String> = shipped.keys().chain(known.files.keys()).collect();
    let mut files = Vec::new();
    for path in paths {
        let text = shipped.get(path).copied();
        let ours = |found: &String| {
            known
                .files
                .get(path)
                .is_some_and(|digests| digests.contains(found))
        };
        let status = match (on_disk(target, path)?, text) {
            (OnDisk::Missing, None) => continue,
            (OnDisk::Missing, Some(_)) => FileStatus::Missing,
            (OnDisk::File(found), Some(text)) if found == digest(text.as_bytes()) => {
                FileStatus::Current
            }
            (OnDisk::File(found), Some(_)) if ours(&found) => FileStatus::Behind,
            (OnDisk::File(found), None) if ours(&found) => FileStatus::Retired,
            (OnDisk::File(_) | OnDisk::Other, _) => FileStatus::Edited,
        };
        files.push(SkillFile {
            destination: path.clone(),
            status,
            shipped: text,
        });
    }
    Ok((files, unlisted))
}

/// Collect each path at or below `folder` that is no folder and that no
/// record lists. An empty folder holds nothing to lose, so it passes.
fn find_unlisted(
    target: &Target,
    known: &Known,
    folder: String,
    unlisted: &mut Vec<String>,
) -> Result<(), Error> {
    let mut stack = vec![folder];
    while let Some(next) = stack.pop() {
        let path = target.root.join(&next);
        let failed = |source| io(format!("read {}", path.display()), source);
        match fs::symlink_metadata(&path) {
            Err(source) if source.kind() == ErrorKind::NotFound => {}
            Err(source) => return Err(failed(source)),
            Ok(meta) if meta.is_dir() => {
                for entry in fs::read_dir(&path).map_err(failed)? {
                    let name = entry.map_err(failed)?.file_name();
                    stack.push(format!("{next}/{}", name.to_string_lossy()));
                }
            }
            Ok(_) if known.files.contains_key(&next) => {}
            Ok(_) => unlisted.push(next),
        }
    }
    unlisted.sort();
    Ok(())
}

/// A target under its lock. The kernel drops the lock with the process, so
/// a run that dies leaves none behind.
#[derive(Debug)]
pub struct Session {
    target: Target,
    known: Known,
    _lock: fs::File,
}

/// What a run changes, and what it leaves alone.
#[derive(Debug)]
pub struct Plan {
    /// The skills that the landing holds after an install.
    pub skills: Vec<&'static str>,
    /// Each file that the run writes.
    pub writes: Vec<SkillFile>,
    /// Each file that the run deletes.
    pub deletes: Vec<SkillFile>,
    /// Each edited file, which the run keeps.
    pub kept: Vec<String>,
    /// The record that the run ends with.
    record: Option<Record>,
}

impl Plan {
    /// Each file that the record names after the run, by its path below the
    /// target, with its digest.
    pub fn recorded(&self) -> impl Iterator<Item = (&String, &String)> {
        self.record
            .iter()
            .flat_map(|record| record.skills.values().flatten())
    }
}

impl Session {
    /// Take the lock of `target` and read its landing.
    ///
    /// # Errors
    ///
    /// Another live run, a record that does not parse, or a skill folder
    /// that leads out of the target.
    pub fn open(target: Target) -> Result<Self, Error> {
        let shown = target.root.display().to_string();
        let lock =
            fs::File::open(&target.root).map_err(|source| io(format!("open {shown}"), source))?;
        rustix::fs::flock(&lock, FlockOperation::NonBlockingLockExclusive).map_err(|e| {
            if e == rustix::io::Errno::WOULDBLOCK {
                Error::Landing(format!("another process holds the lock of {shown}"))
            } else {
                io(format!("lock {shown}"), e.into())
            }
        })?;
        target.guard()?;
        let known = Known::load(&target)?;
        Ok(Self {
            target,
            known,
            _lock: lock,
        })
    }

    /// Whether the target holds a landing, finished or not.
    #[must_use]
    pub const fn is_landed(&self) -> bool {
        !self.known.is_empty()
    }

    /// Plan the move of every landed skill, and of each one in `named`, to
    /// the running CLI. The plan writes nothing.
    ///
    /// # Errors
    ///
    /// A record that a newer CLI wrote, or a skill folder that holds a path
    /// that no record lists.
    pub fn plan_install(&self, named: &[&'static Skill]) -> Result<Plan, Error> {
        let running = semver::Version::parse(VERSION)
            .map_err(|e| Error::Landing(format!("the version {VERSION} does not parse: {e}")))?;
        if let Some(record) = &self.known.record
            && record.version > running
        {
            return Err(Error::Landing(format!(
                "exobrain {newer} wrote {}, and this is the older exobrain {VERSION}, so nothing \
                is written; run exobrain {newer}, or go back to {VERSION} with `exobrain skill \
                uninstall --scope {}` and then this command again",
                self.target.record_path().display(),
                self.target.scope.word(),
                newer = record.version
            )));
        }
        let wanted = wanted(self.target.scope, &self.known, named);
        let (files, unlisted) = compare(&self.target, &self.known, &wanted)?;
        if !unlisted.is_empty() {
            return Err(Error::Landing(format!(
                "nothing is written, because no landing record of exobrain lists {} in {}; \
                move each one away, and run the command again",
                unlisted.join(", "),
                self.target.root.display()
            )));
        }
        let mut plan = Plan {
            skills: wanted.iter().map(|skill| skill.name).collect(),
            writes: Vec::new(),
            deletes: Vec::new(),
            kept: Vec::new(),
            record: None,
        };
        let mut skills: BTreeMap<String, Files> = BTreeMap::new();
        for file in files {
            let path = file.destination.clone();
            let shipped = file.shipped.map(|text| digest(text.as_bytes()));
            let recorded = match file.status {
                FileStatus::Current => shipped,
                FileStatus::Behind | FileStatus::Missing => {
                    plan.writes.push(file);
                    shipped
                }
                FileStatus::Retired => {
                    plan.deletes.push(file);
                    None
                }
                // The record keeps the last digest of the CLI, so the file
                // stays attributed and every later run reports it.
                FileStatus::Edited => {
                    plan.kept.push(path.clone());
                    let any = || self.known.files.get(&path)?.first();
                    self.known.recorded(&path).or_else(any).cloned().or(shipped)
                }
            };
            if let (Some(digest), Some(skill)) = (recorded, owner(&path)) {
                skills
                    .entry(skill.to_owned())
                    .or_default()
                    .insert(path.clone(), digest);
            }
        }
        plan.record = Some(Record {
            schema: SCHEMA,
            version: running,
            skills,
        });
        Ok(plan)
    }

    /// Plan the removal of each file that the record lists and nobody
    /// edited. The plan writes nothing.
    ///
    /// # Errors
    ///
    /// A file that cannot be read.
    pub fn plan_uninstall(&self) -> Result<Plan, Error> {
        let mut plan = Plan {
            skills: Vec::new(),
            writes: Vec::new(),
            deletes: Vec::new(),
            kept: Vec::new(),
            record: None,
        };
        // With no wanted skill, each landed file is retired or edited.
        for file in compare(&self.target, &self.known, &[])?.0 {
            if file.status == FileStatus::Retired {
                plan.deletes.push(file);
            } else {
                plan.kept.push(file.destination);
            }
        }
        Ok(plan)
    }

    /// Carry out `plan`: the pending file, the deletions, the writes, the
    /// record, and the end of the pending file, in this order. `changed`
    /// receives the path of each skill file as soon as it changed, so a
    /// caller can name them when the run stops.
    ///
    /// # Errors
    ///
    /// The first change that fails. The next run repairs what is left.
    pub fn apply(self, plan: &Plan, changed: &mut Vec<String>) -> Result<(), Error> {
        if !plan.writes.is_empty() {
            let mut files = self
                .known
                .pending
                .as_ref()
                .map_or_else(BTreeMap::new, |p| p.files.clone());
            for file in &plan.writes {
                if let Some(text) = file.shipped {
                    files
                        .entry(file.destination.clone())
                        .or_default()
                        .insert(digest(text.as_bytes()));
                }
            }
            let pending = Pending {
                schema: SCHEMA,
                files,
            };
            self.write_json(&self.target.pending_path(), &pending)?;
        }
        for file in &plan.deletes {
            self.unchanged(file)?;
            remove(&self.target.root.join(&file.destination))?;
            changed.push(file.destination.clone());
            self.prune(&file.destination);
        }
        for file in &plan.writes {
            self.unchanged(file)?;
            self.write_file(file)?;
            changed.push(file.destination.clone());
        }
        match &plan.record {
            Some(record) if self.known.record.as_ref() == Some(record) => {}
            Some(record) => self.write_json(&self.target.record_path(), record)?,
            None => remove(&self.target.record_path())?,
        }
        remove(&self.target.pending_path())?;
        if plan.record.is_none() && self.target.scope == Scope::Project {
            // A folder that still holds something stays.
            let _ = fs::remove_dir(&self.target.folder);
        }
        Ok(())
    }

    /// Fail when `file` changed after the plan read it. A file that is
    /// already what the plan makes it passes: one skill root can be a link
    /// to the other, and each change then reaches both paths.
    fn unchanged(&self, file: &SkillFile) -> Result<(), Error> {
        let path = &file.destination;
        let same = match on_disk(&self.target, path)? {
            OnDisk::Missing => true,
            OnDisk::File(found) => {
                let shipped = file.shipped.map(|text| digest(text.as_bytes()));
                shipped.as_ref() == Some(&found)
                    || file.status != FileStatus::Missing
                        && self
                            .known
                            .files
                            .get(path)
                            .is_some_and(|digests| digests.contains(&found))
            }
            OnDisk::Other => false,
        };
        if same {
            return Ok(());
        }
        Err(Error::Landing(format!("{path} changed during the run")))
    }

    /// Write one skill file whole. The temporary file sits in the skill
    /// root, beside the packages and never inside one.
    fn write_file(&self, file: &SkillFile) -> Result<(), Error> {
        let Some((text, root)) = file.shipped.zip(
            ROOTS
                .iter()
                .find(|root| file.destination.starts_with(**root)),
        ) else {
            return Ok(());
        };
        write_whole(
            &self.target.root.join(&file.destination),
            &self.target.root.join(root).join(TEMPORARY),
            text,
            0o666,
        )
    }

    fn write_json<T: Serialize>(&self, path: &Path, value: &T) -> Result<(), Error> {
        let text = serde_json::to_string_pretty(value)
            .map_err(|e| Error::Landing(format!("render {}: {e}", path.display())))?;
        write_whole(
            path,
            &self.target.folder.join(TEMPORARY),
            &format!("{text}\n"),
            0o666,
        )
    }

    /// Remove each folder of the skill that a deletion left empty.
    fn prune(&self, destination: &str) {
        let mut path = destination;
        while let Some((parent, _)) = path.rsplit_once('/') {
            if ROOTS.contains(&parent) || fs::remove_dir(self.target.root.join(parent)).is_err() {
                return;
            }
            path = parent;
        }
    }
}

/// Write `text` at `path` through `temporary` and a rename, so a reader sees
/// the old file or the new one, and a link at either path is never followed.
pub(crate) fn write_whole(
    path: &Path,
    temporary: &Path,
    text: &str,
    mode: u32,
) -> Result<(), Error> {
    let failed = |source| io(format!("write {}", path.display()), source);
    for folder in [path.parent(), temporary.parent()].into_iter().flatten() {
        fs::create_dir_all(folder).map_err(failed)?;
    }
    remove(temporary)?;
    let written = fs::File::options()
        .write(true)
        .create_new(true)
        .mode(mode)
        .open(temporary)
        .and_then(|mut file| {
            file.write_all(text.as_bytes())
                .and_then(|()| file.sync_all())
        })
        .and_then(|()| fs::rename(temporary, path));
    if written.is_err() {
        let _ = fs::remove_file(temporary);
    }
    written.map_err(failed)
}

/// Remove the file at `path`, where it exists.
fn remove(path: &Path) -> Result<(), Error> {
    match fs::remove_file(path) {
        Err(source) if source.kind() != ErrorKind::NotFound => {
            Err(io(format!("remove {}", path.display()), source))
        }
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::{
        FileStatus, PENDING, ROOTS, SKILLS, Scope, Session, Target, VERSION, in_both_scopes,
        inspect, owner,
    };

    fn target(scope: Scope, dir: &Path) -> Target {
        let root = std::fs::canonicalize(dir).unwrap();
        let folder = root.join(".exobrain");
        Target {
            scope,
            root,
            folder,
        }
    }

    fn land(target: &Target) {
        let session = Session::open(target.clone()).unwrap();
        let plan = session.plan_install(&[&SKILLS[0]]).unwrap();
        session.apply(&plan, &mut Vec::new()).unwrap();
    }

    #[test]
    fn skill_landing_records_what_an_inspection_reads() {
        let dir = tempfile::tempdir().unwrap();
        let target = target(Scope::Project, dir.path());
        assert!(inspect(&target).unwrap().is_none(), "no landing");
        land(&target);
        let clean = inspect(&target).unwrap().unwrap();
        assert_eq!(clean.version.unwrap().to_string(), VERSION);
        assert!(!clean.interrupted);
        assert_eq!(clean.files.len(), ROOTS.len() * SKILLS[0].files.len());
        assert!(clean.files.iter().all(|f| f.status == FileStatus::Current));
        assert!(clean.unlisted.is_empty());

        let folder = format!("{}/{}", ROOTS[0], SKILLS[0].name);
        let entry = format!("{folder}/SKILL.md");
        let gone = &clean.files.last().unwrap().destination;
        std::fs::write(target.root.join(&entry), "an edit\n").unwrap();
        std::fs::remove_file(target.root.join(gone)).unwrap();
        std::fs::write(target.root.join(&folder).join("notes.md"), "mine\n").unwrap();
        std::fs::write(
            target.folder.join(PENDING),
            "{\"schema\": 1, \"files\": {}}",
        )
        .unwrap();
        let found = inspect(&target).unwrap().unwrap();
        assert!(found.interrupted);
        assert_eq!(found.unlisted, [format!("{folder}/notes.md")]);
        let changed: Vec<_> = found
            .files
            .iter()
            .filter(|f| f.status != FileStatus::Current)
            .map(|f| (f.destination.as_str(), f.status))
            .collect();
        assert_eq!(
            changed,
            [
                (gone.as_str(), FileStatus::Missing),
                (entry.as_str(), FileStatus::Edited),
            ]
            .into_iter()
            .collect::<std::collections::BTreeMap<_, _>>()
            .into_iter()
            .collect::<Vec<_>>()
        );
    }

    #[test]
    fn skill_landing_warns_about_the_other_scope_by_name() {
        let (one, other) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let project = target(Scope::Project, one.path());
        let host = target(Scope::Host, other.path());
        land(&project);
        assert!(in_both_scopes(&host, &project).is_empty());
        land(&host);
        assert_eq!(in_both_scopes(&host, &project), [SKILLS[0].name]);
    }

    #[test]
    fn a_path_of_a_record_stays_in_its_skill_folder() {
        assert_eq!(owner(".claude/skills/a/SKILL.md"), Some("a"));
        assert_eq!(owner(".agents/skills/a/references/x.md"), Some("a"));
        for path in [
            "",
            ".claude/skills/a",
            ".claude/skills/a/",
            ".claude/skills/../a/x",
            ".claude/skills/a/../../../x",
            ".claude/skills//x",
            ".claude/skillsets/a/x",
            "/etc/passwd",
            "../x/SKILL.md",
        ] {
            assert_eq!(owner(path), None, "{path}");
        }
    }
}
