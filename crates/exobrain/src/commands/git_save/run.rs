//! `run`: save before a git command that a rule names, and become git.
//!
//! For a command that no rule of any level names, it reads the arguments and
//! the user file, and starts nothing but git.

use std::ffi::OsString;
use std::fmt::Write as _;
use std::os::unix::process::CommandExt as _;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde::Serialize;

use super::config::{Call, Config, Entry, built_in, deciding, home, line_for, quoted};
use super::create::{Created, create};
use super::git::{REAL, path};
use super::of_option;
use super::project::{Project, checkout};
use super::store::{Store, short};
use crate::cli::git_save::RunArgs;
use crate::error::{Failure, Kind};
use crate::output::{self, json};

/// The project that git uses for a call.
pub(super) struct Located {
    /// The real path of the main checkout, or of the git folder where no
    /// main checkout is known.
    pub folder: PathBuf,
    /// The project, or the reason why no save of it is possible.
    project: Result<Project, Failure>,
}

/// Ask git which project a call with these options is in. Outside a
/// repository, there is none.
pub(super) fn locate(options: &[OsString]) -> Option<Located> {
    let found = Command::new(REAL.program.as_deref()?)
        .args(options)
        .args(["rev-parse", "--path-format=absolute"])
        .args(["--git-common-dir", "--show-toplevel"])
        .output()
        .ok()?;
    // In a bare repository, git prints the first line and then fails.
    let mut lines = found.stdout.split(|byte| *byte == b'\n').map(path);
    let common = lines.next().filter(|line| line.is_absolute())?;
    let top = lines.next().filter(|line| line.is_absolute());
    let real = |folder: &Path| {
        folder
            .canonicalize()
            .unwrap_or_else(|_| folder.to_path_buf())
    };
    let project = Project::at(top.as_deref().unwrap_or(&common)).and_then(|project| {
        if real(&project.current.common) == real(&common) {
            return Ok(project);
        }
        let why = format!("git uses {} for this call", common.display());
        Err(
            Failure::new(Kind::NoMainCheckout, "cannot find the main checkout")
                .at(&project.current.top.display())
                .because(&why)
                .next("run the command in a worktree of that repository"),
        )
    });
    let folder = project.as_ref().map_or(&common, |project| &project.folder);
    let folder = real(folder);
    Some(Located { folder, project })
}

/// Run `exobrain git-save run`. Without `--dry-run`, it returns only where
/// git did not start.
pub(super) fn run(args: &RunArgs) -> Result<u8, Failure> {
    let call = Call::parse(&args.args);
    if args.dry_run {
        return dry_run(args, call.as_ref());
    }
    if let Some(call) = call {
        save_first(&call)?;
    }
    let Some(git) = &REAL.program else {
        let message = "there is no git behind the script on the PATH";
        return Err(Failure::new(Kind::GitFailed, message));
    };
    let error = Command::new(git).args(&args.args).exec();
    Err(Failure::new(Kind::GitFailed, "git did not run")
        .at(&git.display())
        .because(&error))
}

/// What the rules say about a call.
struct Decision<'a> {
    rule: Option<&'a Entry>,
    folder: Option<&'a Entry>,
}

impl Decision<'_> {
    fn saves(&self) -> bool {
        self.rule.is_some_and(Entry::adds) && self.folder.is_some_and(Entry::adds)
    }
}

fn decide<'a>(config: &'a Config, call: &Call, at: Option<&Located>) -> Decision<'a> {
    let folder = at.map(|at| at.folder.as_path());
    Decision {
        rule: config.rule(call, folder),
        folder: folder.and_then(|folder| config.folder(folder)),
    }
}

fn save_first(call: &Call) -> Result<(), Failure> {
    let git = format!("git {}", call.subcommand);
    let config = match Config::load() {
        Ok(config) => config,
        Err(mut failure) => {
            if deciding(&built_in(), call).is_none() {
                return Ok(());
            }
            let _ = write!(failure.message, ", so {git} did not run");
            return Err(failure);
        }
    };
    if !config.can_save(call) {
        return Ok(());
    }
    let Some(at) = locate(call.options) else {
        return Ok(());
    };
    if !decide(&config, call, Some(&at)).saves() {
        return Ok(());
    }
    let made = at.project.and_then(|project| {
        let store = Store::of(&project.folder, project.bare)?;
        let created = create(&project, &store).map_err(|failure| {
            let place = store.path.display();
            if failure.place.is_some() {
                failure
            } else {
                failure.at(&place)
            }
        })?;
        Ok((project, store, created))
    });
    match made {
        Ok((project, store, created)) => {
            output::note(&line(&git, &project, &store, &created));
            Ok(())
        }
        Err(failure) => Err(refused(&git, failure, &at.folder, config.file.as_deref())),
    }
}

/// A path with `~` in place of the home folder.
pub(super) fn tilde(path: &Path) -> String {
    let below = home().and_then(|home| Some(path.strip_prefix(home).ok()?.to_path_buf()));
    let text = below.map_or_else(
        || path.display().to_string(),
        |below| format!("~/{}", below.display()),
    );
    super::shown(&text)
}

/// The one line that tells of a save.
fn line(git: &str, project: &Project, store: &Store, created: &Created) -> String {
    let names = ["changed", "new", "deleted"];
    let counts = created.counts.iter().zip(names).filter(|(n, _)| **n > 0);
    let counts: Vec<String> = counts.map(|(n, name)| format!("{n} {name}")).collect();
    let what = if counts.is_empty() {
        "the branches, tags, and stashes".to_owned()
    } else {
        counts.join(", ")
    };
    let already = if created.is_new { "" } else { "already " };
    let id = short(&created.id);
    // `view` reads the project of the current folder.
    let here = checkout(Path::new("."));
    let of = if here.is_ok_and(|here| here.common == project.current.common) {
        String::new()
    } else {
        of_option(&project.folder)
    };
    format!(
        "exobrain git-save: {already}saved {what} before {git}, as {id} in {}. \
            See it: exobrain git-save view {id}{of}",
        tilde(&store.path)
    )
}

/// The error of a command that did not run, because its save failed.
fn refused(git: &str, cause: Failure, folder: &Path, file: Option<&Path>) -> Failure {
    let mut steps = Vec::new();
    if cause.kind == Kind::NotARepository {
        let step = "in a bare repository, run `git -C <worktree> <command>` for one of its \
                    linked worktrees";
        steps.push(step.to_owned());
    } else if let Some(step) = cause.next_step {
        steps.push(step);
    }
    if let (Some(line), Some(file)) = (line_for(folder, home().as_deref()), file) {
        let line = quoted(&format!("!{line}"));
        let file = tilde(file);
        steps.push(format!(
            "to exclude this project, add {line} to folders in {file}"
        ));
    }
    Failure {
        kind: cause.kind,
        message: format!("saved nothing, so {git} did not run"),
        place: cause.place,
        why: cause.why.or(Some(cause.message)),
        next_step: Some(steps.join("\n")).filter(|steps| !steps.is_empty()),
    }
}

fn dry_run(args: &RunArgs, call: Option<&Call>) -> Result<u8, Failure> {
    #[derive(Serialize)]
    struct Object<'a> {
        command: Option<&'a str>,
        saves: bool,
        rule: Option<&'a Entry>,
        folder: Option<&'a Entry>,
    }
    let config = Config::load()?;
    let decision = call.map(|call| {
        let at = locate(call.options);
        decide(&config, call, at.as_ref())
    });
    let object = Object {
        command: call.map(|call| call.subcommand.as_str()),
        saves: decision.as_ref().is_some_and(Decision::saves),
        rule: decision.as_ref().and_then(|decision| decision.rule),
        folder: decision.as_ref().and_then(|decision| decision.folder),
    };
    if args.json {
        output::result(&json(object));
        return Ok(0);
    }
    let command = object.command.unwrap_or("with no command");
    let what = if object.saves {
        "saves"
    } else {
        "does not save"
    };
    let mut text = format!("{what} before git {command}\n");
    for (name, value) in [("rule", object.rule), ("folder", object.folder)] {
        let said = value.map_or_else(
            || "no line names it".to_owned(),
            |value| match value.line {
                Some(_) => format!("{}, {}", value.value, value.place()),
                None => format!("{}, built in", value.value),
            },
        );
        let _ = writeln!(text, "{name}: {said}");
    }
    output::result(&text);
    Ok(0)
}
