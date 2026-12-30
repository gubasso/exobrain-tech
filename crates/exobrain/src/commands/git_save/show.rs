//! `config`: each value that `run` uses in the current project.

use std::fmt::Write as _;
use std::path::PathBuf;

use serde::Serialize;

use super::config::{Config, Entry, Level, quoted};
use super::git::{is_script, on_path};
use super::run::locate;
use crate::cli::git_save::ConfigArgs;
use crate::error::Failure;
use crate::output::{self, json};

#[derive(Serialize)]
struct Object<'a> {
    context: Context,
    settings: Vec<Setting<'a>>,
    automatic_save: AutomaticSave<'a>,
    git: Git,
}

#[derive(Serialize)]
struct Context {
    project: Option<PathBuf>,
}

#[derive(Serialize)]
struct Setting<'a> {
    key: &'static str,
    value: Option<&'a str>,
    secret: bool,
    level: Level,
    origin: Option<&'a str>,
    line: Option<usize>,
}

#[derive(Serialize)]
struct AutomaticSave<'a> {
    on: bool,
    value: Option<&'a str>,
    origin: Option<&'a str>,
    line: Option<usize>,
}

#[derive(Serialize)]
struct Git {
    script: bool,
    path: Option<PathBuf>,
}

/// Run `exobrain git-save config`.
pub(super) fn config(args: &ConfigArgs) -> Result<u8, Failure> {
    let config = Config::load()?;
    let project = locate(&[]).map(|at| at.folder);
    let own = project
        .as_deref()
        .map_or(&[][..], |at| config.of_project(at));
    let folders = config.folders.iter().map(|line| ("folders", &line.value));
    let commands = config.commands.iter().chain(own);
    let values: Vec<(&str, &Entry)> = folders
        .chain(commands.map(|rule| ("commands", &rule.value)))
        .collect();
    let decides = project.as_deref().and_then(|at| config.folder(at));
    let git = on_path("git");
    let on = decides.is_some_and(Entry::adds);
    let script = git.as_deref().is_some_and(is_script);

    if !args.json {
        let mut text = String::new();
        if config.folders.is_empty() {
            text.push_str("default\t-\tfolders=<unset>\n");
        }
        for (key, value) in values {
            let level = match value.level {
                Level::Default => "default",
                Level::User => "user",
                Level::Project => "project",
            };
            let (place, value) = (value.place(), quoted(&value.value));
            let _ = writeln!(text, "{level}\t{place}\t{key}={value}");
        }
        let place = decides.map_or_else(|| "-".to_owned(), Entry::place);
        let on = if on { "on" } else { "off" };
        let _ = writeln!(text, "automatic-save\t{on}\t{place}");
        let leads = if script { "script" } else { "direct" };
        let path = git.map_or_else(|| "-".to_owned(), |git| git.display().to_string());
        let _ = writeln!(text, "git\t{leads}\t{path}");
        output::result(&text);
        return Ok(0);
    }
    let unset = config.folders.is_empty().then_some(Setting {
        key: "folders",
        value: None,
        secret: false,
        level: Level::Default,
        origin: None,
        line: None,
    });
    let settings = values.into_iter().map(|(key, value)| Setting {
        key,
        value: Some(&value.value),
        secret: false,
        level: value.level,
        origin: value.origin.as_deref(),
        line: value.line,
    });
    output::result(&json(Object {
        context: Context { project },
        settings: unset.into_iter().chain(settings).collect(),
        automatic_save: AutomaticSave {
            on,
            value: decides.map(|value| value.value.as_str()),
            origin: decides.and_then(|value| value.origin.as_deref()),
            line: decides.and_then(|value| value.line),
        },
        git: Git { script, path: git },
    }));
    Ok(0)
}
