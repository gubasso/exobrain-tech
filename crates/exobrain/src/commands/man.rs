//! `exobrain man`: one man page, from the definition of the command line.

use clap::{Command, CommandFactory as _};
use clap_mangen::Man;
use clap_mangen::roff::{Roff, bold, roman};

use crate::cli::Cli;
use crate::error::Error;
use crate::output;

/// Print the page.
///
/// # Errors
///
/// None in practice, because the page goes to memory first.
pub fn run() -> Result<(), Error> {
    let page = page().map_err(|source| Error::Io {
        what: "write the man page".to_owned(),
        source,
    })?;
    output::bytes(&page);
    Ok(())
}

fn page() -> std::io::Result<Vec<u8>> {
    let man = Man::new(Cli::command());
    let mut page = Vec::new();
    man.render_title(&mut page)?;
    man.render_name_section(&mut page)?;
    man.render_synopsis_section(&mut page)?;
    man.render_description_section(&mut page)?;
    man.render_options_section(&mut page)?;
    // The list of `clap_mangen` names only the first level, each as a page of
    // its own that does not exist.
    let mut list = Roff::new();
    list.control("SH", ["COMMANDS"]);
    list.text([roman(
        "The help of each command, such as exobrain doctor --help, holds its options.",
    )]);
    commands(&Cli::command(), "exobrain", &mut list);
    list.to_writer(&mut page)?;
    man.render_version_section(&mut page)?;
    Ok(page)
}

/// Add each command that runs, with its words and one line about it.
fn commands(command: &Command, words: &str, list: &mut Roff) {
    for sub in command.get_subcommands() {
        let words = format!("{words} {}", sub.get_name());
        if sub.has_subcommands() {
            commands(sub, &words, list);
            continue;
        }
        let about = sub.get_about().map(ToString::to_string);
        list.control("TP", []);
        list.text([bold(words)]);
        list.text([roman(about.unwrap_or_default())]);
    }
}
