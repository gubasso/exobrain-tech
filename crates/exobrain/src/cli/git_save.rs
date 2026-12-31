//! Arguments of `exobrain git-save`, and the example, the exit codes, and
//! the limits that each help page ends with.

use std::ffi::OsString;
use std::num::NonZeroUsize;
use std::path::PathBuf;
use std::str::FromStr;

use clap::{Args, Subcommand};
use serde::Deserialize;

/// The word that names the newest save in place of an id.
pub const LATEST: &str = "latest";

const HELP: &str = "\
Example:
    exobrain git-save create && git reset --hard
    exobrain git-save restore latest

Exit codes:
    0  Success
    1  `restore` left something out
    2  An error, a failed save included

Limits:
    The saves only grow until `exobrain git-save prune` deletes the old ones. To
    free all the space, delete the folder that `exobrain git-save path` prints.
    `exobrain uninstall --delete-saves` deletes the saves of every project, and
    no other command deletes a save.
    `exobrain git-save create --help` names what no save holds.";

const CREATE_HELP: &str = "\
Example:
    exobrain git-save create && git reset --hard

Exit codes:
    0  The save is complete, or the newest save already holds this state
    2  An error, and there is no new save

Limits:
    No save holds an ignored file.
    No save holds work inside a submodule or another nested repository.
    A staged version that differs from its file is in no save.
    An unchanged file of Git LFS or git-annex is saved as its pointer or link.
    A partial clone needs all its objects first, because a save uses no network.
    A bare repository gets saves only from one of its linked worktrees.
    A linked worktree whose folder is gone has no files to save.";

const LIST_HELP: &str = "\
Example:
    exobrain git-save list --limit 5

Exit codes:
    0  Success, also with no save
    2  An error

Limits:
    The list ends after `--limit` saves. Every older save still works by its id.";

const VIEW_HELP: &str = "\
Example:
    exobrain git-save view latest

Exit codes:
    0  Success
    2  An error, such as an id that names no save

Limits:
    It names the files that differ from the commit of `HEAD`, and not each file.";

const DIFF_HELP: &str = "\
Example:
    exobrain git-save diff latest src

Exit codes:
    0  Success, also where it finds a difference
    2  An error, such as an id that names no save

Limits:
    It compares the files of the current worktree, and no stash entry or branch.
    With `--json`, it lists the files and prints no patch.";

const RESTORE_HELP: &str = "\
Example:
    exobrain git-save restore latest README.md
    exobrain git-save restore latest --branch topic

Exit codes:
    0  Each named part has the state of the save
    1  The restore left something out, and names it
    2  An error, such as a part that the save does not hold

Limits:
    It writes only in the current worktree, follows no link, and deletes no file.
    It replaces no branch or tag that names another commit.
    It replaces no file that git ignores or that a nested repository holds.
    An unchanged file of Git LFS or git-annex comes back as its pointer or link.";

const PATH_HELP: &str = "\
Example:
    git -C \"$(exobrain git-save path)\" log --first-parent saves

Exit codes:
    0  Success, also before the first save
    2  An error

Limits:
    It makes no folder, so the folder can be absent before the first save.";

const RUN_HELP: &str = "\
Example:
    exobrain git-save run -- reset --hard
    exobrain git-save run --dry-run -- reset --hard

Exit codes:
    2  The save failed or the user file has an error, and git did not run
    Every other code is the one of git, which can be 2 too.

Limits:
    These ways lead past the automatic save:
    A program that uses a git library, brings its own git, or calls git by its
    full path.
    A command that git itself starts, because git puts its own folder first.
    Another `git` in front of the script on the PATH, such as one of a
    development shell.
    An alias with no line in `commands`.
    A command that only a line of the user file names, while that file has an
    error.
    A line in the user file with a path through a link. Only the real path of
    a folder matches.
    A command that is no git command, such as `rm -rf`.
    And one call hangs: with another wrapper named `git` behind the script that
    starts `git` by its name, or the script by its path, the two start each
    other without end.";

const CONFIG_HELP: &str = "\
Example:
    exobrain git-save config

Exit codes:
    0  Success
    2  An error, such as a wrong line in the user file

Limits:
    It shows the current project. To see another one, run it there.";

const SETUP_HELP: &str = "\
Example:
    exobrain git-save setup --folder ~/Projects
    exobrain git-save setup --remove

Exit codes:
    0  The user file switches the automatic save on for the folder
    1  It does not, and the output names the line to add
    2  An error
    An edited uninstall script that stays gives 1 too.
    If a change failed, the ones before it stay. A second run makes the others.

Limits:
    It changes no user file that exists, and no profile of a shell.
    `--remove` deletes no save.
    It moves an edited script to the state folder, and names the new path.";

const PRUNE_HELP: &str = "\
Example:
    exobrain git-save prune --dry-run
    exobrain git-save prune --all --yes

Exit codes:
    0  Success, also where no save is old
    2  An error. With --all, the other projects are done

Policy:
    An option wins over the user file, and there the table of a project over the
    table [prune]. `exobrain git-save config` shows the values and the file.

Limits:
    A deleted save does not come back.
    Only a schedule of your own runs it again. The second example is its call.
    The folder of a project can be gone because it moved, or because its disk is
    not connected. So its saves stay without --gone. With `gone = true` in the
    table [prune], `gone = false` in the table of a project still protects it.
    The option --gone wins over both.
    The age of a save is its date, so after a wrong clock it can be wrong too.";

/// Save the whole work of a git repository outside it, and give it back.
///
/// A save holds each file that git would track, in every worktree, and the
/// stash entries, the branches, and the tags.
#[derive(Debug, Args)]
#[command(after_long_help = HELP)]
pub struct GitSaveArgs {
    /// Which git-save command to run.
    #[command(subcommand)]
    pub command: GitSaveCommand,
}

/// Every command of `exobrain git-save`.
#[derive(Debug, Subcommand)]
pub enum GitSaveCommand {
    /// Save the repository, and print the id of the save.
    #[command(after_long_help = CREATE_HELP)]
    Create(CreateArgs),
    /// List the saves of the repository, the newest first.
    #[command(after_long_help = LIST_HELP)]
    List(ListArgs),
    /// Show what a save holds.
    #[command(after_long_help = VIEW_HELP)]
    View(ViewArgs),
    /// Show what differs between a save and the files now.
    #[command(after_long_help = DIFF_HELP)]
    Diff(DiffArgs),
    /// Give back files, a stash entry, a branch, or a tag of a save.
    ///
    /// It saves the present work first. With no path and no option, it gives
    /// back every file of the current worktree.
    #[command(after_long_help = RESTORE_HELP)]
    Restore(RestoreArgs),
    /// Print the folder of the bare git repository that holds the saves.
    #[command(after_long_help = PATH_HELP)]
    Path(PathArgs),
    /// Save first where a rule names the git command, and then run git.
    ///
    /// The script that `setup` writes calls it for each git command.
    #[command(after_long_help = RUN_HELP)]
    Run(RunArgs),
    /// Delete old saves, and free their space.
    ///
    /// A save goes if it is old and none of the newest ones. Each save that
    /// stays keeps its id.
    #[command(after_long_help = PRUNE_HELP)]
    Prune(PruneArgs),
    /// Show the rules of the automatic save in this project, and their origin.
    #[command(after_long_help = CONFIG_HELP)]
    Config(ConfigArgs),
    /// Switch the automatic save on, or take it back.
    #[command(after_long_help = SETUP_HELP)]
    Setup(SetupArgs),
}

/// Arguments of `exobrain git-save run`.
#[derive(Debug, Args)]
pub struct RunArgs {
    /// Say whether the command saves, and why. Save nothing and run nothing.
    #[arg(long)]
    pub dry_run: bool,
    /// Print one JSON object.
    #[arg(long, requires = "dry_run")]
    pub json: bool,
    /// The arguments of git.
    #[arg(last = true, value_name = "GIT ARGUMENTS")]
    pub args: Vec<OsString>,
}

/// Arguments of `exobrain git-save prune`.
#[derive(Debug, Args)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "each one is an option of the call"
)]
pub struct PruneArgs {
    /// Work on each project that has saves, and not only on the current one.
    #[arg(long)]
    pub all: bool,
    /// Delete only saves of at least this age, in days or weeks [default: 30d].
    #[arg(long, value_name = "TIME")]
    pub older_than: Option<Age>,
    /// Keep this many of the newest saves of each project [default: 10].
    #[arg(long, value_name = "N")]
    pub keep: Option<NonZeroUsize>,
    /// Also delete all saves of a project whose folder is gone, if the newest
    /// one is old.
    #[arg(long, requires = "all")]
    pub gone: bool,
    /// Keep the saves of each project whose folder is gone.
    #[arg(long, requires = "all", conflicts_with = "gone")]
    pub no_gone: bool,
    /// Delete the saves with no question.
    #[arg(long)]
    pub yes: bool,
    /// Show what goes, and delete nothing.
    #[arg(long, conflicts_with = "yes")]
    pub dry_run: bool,
    /// Print one JSON object.
    #[arg(long)]
    pub json: bool,
}

/// An age in whole days or weeks, such as `30d` or `4w`.
#[derive(Debug, Clone, Deserialize)]
#[serde(try_from = "String")]
pub struct Age {
    /// The text that says it.
    pub text: String,
    /// The age in seconds.
    pub seconds: i64,
}

impl FromStr for Age {
    type Err = &'static str;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let day = 86_400;
        let parts = [("d", day), ("w", 7 * day)]
            .into_iter()
            .find_map(|(unit, seconds)| Some((text.strip_suffix(unit)?, seconds)));
        let age = parts.and_then(|(number, seconds)| {
            let number: u32 = number.parse().ok()?;
            Some(i64::from(number) * seconds)
        });
        Ok(Self {
            seconds: age.ok_or("an age is a whole number of days or weeks, such as 30d or 4w")?,
            text: text.to_owned(),
        })
    }
}

impl TryFrom<String> for Age {
    type Error = &'static str;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        text.parse()
    }
}

/// Arguments of `exobrain git-save config`.
#[derive(Debug, Args)]
pub struct ConfigArgs {
    /// Print one JSON object.
    #[arg(long)]
    pub json: bool,
}

/// Arguments of `exobrain git-save setup`.
#[derive(Debug, Args)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "each one is an option of the call"
)]
pub struct SetupArgs {
    /// The folder of the projects that get the automatic save.
    #[arg(long, value_name = "PATH", conflicts_with_all = ["local", "remove"])]
    pub folder: Option<PathBuf>,
    /// The current project alone.
    #[arg(long)]
    pub local: bool,
    /// Take back what `setup` did.
    #[arg(long)]
    pub remove: bool,
    /// Make the changes with no question.
    #[arg(long)]
    pub yes: bool,
    /// Show the changes, and make none.
    #[arg(long, conflicts_with = "yes")]
    pub dry_run: bool,
    /// Print one JSON object.
    #[arg(long)]
    pub json: bool,
}

/// Arguments of `exobrain git-save create`.
#[derive(Debug, Args)]
pub struct CreateArgs {
    /// Print one JSON object.
    #[arg(long)]
    pub json: bool,
}

/// The repository whose saves a command reads.
#[derive(Debug, Args)]
pub struct SourceArgs {
    /// Read the saves of the repository whose main checkout was at this path,
    /// for example after a move. The path can be absent.
    #[arg(long, value_name = "PATH")]
    pub of: Option<PathBuf>,
    /// Print one JSON object.
    #[arg(long)]
    pub json: bool,
}

/// Arguments of `exobrain git-save list`.
#[derive(Debug, Args)]
pub struct ListArgs {
    /// The most saves to print.
    #[arg(long, value_name = "N", default_value_t = 50)]
    pub limit: usize,
    /// Whose saves to read.
    #[command(flatten)]
    pub source: SourceArgs,
}

/// Arguments of `exobrain git-save view`.
#[derive(Debug, Args)]
pub struct ViewArgs {
    /// The id of the save, the first digits of it, or `latest`.
    pub id: String,
    /// Whose saves to read.
    #[command(flatten)]
    pub source: SourceArgs,
}

/// Arguments of `exobrain git-save diff`.
#[derive(Debug, Args)]
pub struct DiffArgs {
    /// The id of the save, the first digits of it, or `latest`.
    pub id: String,
    /// The files and folders to compare. With none, the whole worktree.
    #[arg(value_name = "PATH")]
    pub paths: Vec<PathBuf>,
    /// Whose saves to read.
    #[command(flatten)]
    pub source: SourceArgs,
}

/// Arguments of `exobrain git-save restore`.
#[derive(Debug, Args)]
pub struct RestoreArgs {
    /// The id of the save, the first digits of it, or `latest`.
    pub id: String,
    /// The files and folders to give back. With none, the whole worktree.
    #[arg(value_name = "PATH", conflicts_with_all = ["stash", "branch", "tag"])]
    pub paths: Vec<PathBuf>,
    /// Give back the stash entry that `view` shows with this number.
    #[arg(long, value_name = "N", conflicts_with_all = ["branch", "tag"])]
    pub stash: Option<usize>,
    /// Give back this branch, at the commit of the save.
    #[arg(long, value_name = "NAME", conflicts_with = "tag")]
    pub branch: Option<String>,
    /// Give back this tag, at the object of the save.
    #[arg(long, value_name = "NAME")]
    pub tag: Option<String>,
    /// Show what the restore will write and leave out, and change nothing.
    #[arg(long)]
    pub dry_run: bool,
    /// Whose saves to read.
    #[command(flatten)]
    pub source: SourceArgs,
}

/// Arguments of `exobrain git-save path`.
#[derive(Debug, Args)]
pub struct PathArgs {
    /// Whose saves to read.
    #[command(flatten)]
    pub source: SourceArgs,
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::Age;

    proptest! {
        #[test]
        fn an_age_is_its_number_times_its_unit(
            number in any::<u32>(),
            (unit, days) in prop::sample::select(vec![("d", 1), ("w", 7)]),
        ) {
            let text = format!("{number}{unit}");
            let age: Age = text.parse().unwrap();
            prop_assert_eq!(age.seconds, i64::from(number) * days * 86_400);
            prop_assert_eq!(age.text, text);
        }

        #[test]
        fn no_text_makes_the_age_panic(text in ".*", end in "[0-9]{0,12}[dw]{0,2}") {
            let _ = text.parse::<Age>();
            let _ = (text + &end).parse::<Age>();
        }
    }
}
