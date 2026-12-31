//! `exobrain uninstall`: remove what the CLI created outside its package.
//!
//! It calls the two parts that own these files, `git-save setup --remove` and
//! `skill uninstall --scope host`, and removes no file itself. The script
//! `git` goes first, because it stops each git call once exobrain is gone.

use std::fmt::Write as _;

use super::{git_save, skill};
use crate::cli::uninstall::UninstallArgs;
use crate::error::{Error, USAGE};
use crate::output;

/// The exit code that tells the uninstall script to keep the program.
const PROGRAM_MUST_STAY: u8 = 3;

/// Run `exobrain uninstall`.
///
/// # Errors
///
/// No yes, or a plan that cannot be made.
pub fn run(args: &UninstallArgs) -> Result<u8, Error> {
    if !args.yes {
        let has_script = match git_save::uninstall(true) {
            Err(error) if git_save::has_script() => {
                return Ok(keep_the_program(&error.into()));
            }
            Err(error) => return Err(error.into()),
            Ok(has_script) => has_script,
        };
        let has_skills = skill::uninstall_from_host(true)?;
        if has_script || has_skills {
            let question = "Remove these files? The saves stay. [y/N] ";
            let answer = git_save::ask(question).unwrap_or_default();
            if !matches!(answer.as_str(), "y" | "Y" | "yes") {
                return Err(Error::Landing(
                    "nothing is removed, because no yes came; --yes removes the files with no \
                    question"
                        .to_owned(),
                ));
            }
        }
    }
    let git_save = git_save::uninstall(false).map_err(Error::from);
    if let Err(error) = &git_save
        && git_save::has_script()
    {
        return Ok(keep_the_program(error));
    }
    let failed = [git_save, skill::uninstall_from_host(false)]
        .into_iter()
        .filter_map(Result::err)
        .inspect(output::error)
        .count();
    let mut text = git_save::what_stays()?;
    if !args.yes {
        let script = crate::created::data_folder()?.join("uninstall.sh");
        if script.is_file() {
            let _ = writeln!(text, "to remove exobrain too, run {}", script.display());
        }
    }
    output::result(&text);
    Ok(if failed == 0 { 0 } else { USAGE })
}

/// Say why the program must stay. Nothing is removed at this point.
fn keep_the_program(error: &Error) -> u8 {
    output::error(error);
    output::note(
        "exobrain: nothing is removed, and exobrain must stay, because the file git can still call it",
    );
    PROGRAM_MUST_STAY
}
