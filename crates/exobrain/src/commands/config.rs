//! `exobrain config`: each value that the program uses here, with its level
//! and its origin.
//!
//! `variables` reads the variables, and `git_save` reads the user file.

use std::fmt::Write as _;
use std::path::PathBuf;

use serde::Serialize;
use serde_json::Value;

use crate::cli::config::ConfigArgs;
use crate::commands::git_save::{self, AutomaticSave, Git};
use crate::error::{Error, Failure, Kind};
use crate::output::{self, json};
use crate::variables::{self, Variable};

#[derive(Serialize)]
struct Object {
    context: Context,
    settings: Vec<Setting>,
    automatic_save: AutomaticSave,
    git: Git,
}

#[derive(Serialize)]
struct Context {
    project: Option<PathBuf>,
}

/// One value in use, and where it comes from.
#[derive(Serialize)]
pub(super) struct Setting {
    pub key: &'static str,
    /// The value, or nothing where none is set and none is built in.
    pub value: Option<Value>,
    pub secret: bool,
    pub level: &'static str,
    pub origin: Option<String>,
    pub line: Option<usize>,
}

impl<T> Variable<T> {
    /// The setting of the variable, with its value as `form` writes it.
    fn setting(self, form: impl Fn(T) -> Option<Value>) -> Setting {
        Setting {
            key: self.name,
            value: form(self.value),
            secret: false,
            level: if self.set { "env" } else { "default" },
            origin: self.set.then(|| self.name.to_owned()),
            line: None,
        }
    }
}

fn of_the_variables() -> Result<[Setting; 5], Failure> {
    let path = |path: PathBuf| Some(path.to_string_lossy().into());
    let limit = variables::target_limit().map_err(|why| {
        let name = variables::TARGET_LIMIT;
        Failure::new(Kind::ConfigInvalid, "the configuration has an error")
            .at(&name)
            .because(&why)
            .next(format!("set {name} to a size such as 10G, or unset it"))
    })?;
    Ok([
        variables::checkout().setting(|folder| folder.and_then(path)),
        variables::store_guard().setting(|on| Some(on.into())),
        limit.setting(|bytes| Some(bytes.into())),
        variables::store_dir().setting(path),
        variables::nix_bin().setting(path),
    ])
}

/// The origin in one word, such as the file with the line, or `-`.
fn place(origin: Option<&str>, line: Option<usize>) -> String {
    match (origin, line) {
        (Some(origin), Some(line)) => format!("{origin}:{line}"),
        (origin, _) => origin.unwrap_or("-").to_owned(),
    }
}

/// Run `exobrain config`.
///
/// # Errors
///
/// A wrong value in the user file or in a variable.
pub fn run(args: &ConfigArgs) -> Result<u8, Error> {
    let variables = of_the_variables().map_err(Error::Config)?;
    let shown = git_save::in_use().map_err(Error::Config)?;
    let object = Object {
        context: Context {
            project: shown.project,
        },
        settings: variables.into_iter().chain(shown.settings).collect(),
        automatic_save: shown.automatic_save,
        git: shown.git,
    };
    output::result(&if args.json {
        json(object)
    } else {
        plain(&object)
    });
    Ok(0)
}

fn plain(object: &Object) -> String {
    let mut text = String::new();
    for setting in &object.settings {
        let (level, key) = (setting.level, setting.key);
        let place = place(setting.origin.as_deref(), setting.line);
        // A value of JSON is a value of TOML too.
        let value = setting.value.as_ref();
        let value = value.map_or_else(|| "<unset>".to_owned(), Value::to_string);
        let _ = writeln!(text, "{level}\t{place}\t{key}={value}");
    }
    let save = &object.automatic_save;
    let on = if save.on { "on" } else { "off" };
    let place = place(save.origin.as_deref(), save.line);
    let _ = writeln!(text, "automatic-save\t{on}\t{place}");
    let leads = if object.git.script {
        "script"
    } else {
        "direct"
    };
    let git = object.git.path.as_ref();
    let git = git.map_or_else(|| "-".to_owned(), |git| git.display().to_string());
    let _ = writeln!(text, "git\t{leads}\t{git}");
    text
}
