//! What `exobrain config` shows of the automatic save: each value that `run`
//! and `prune` use in the current project, and whether a save runs here.

use std::path::{Path, PathBuf};

use serde::Serialize;

use super::config::{Config, Entry, Level};
use super::git::{is_script, on_path};
use super::run::locate;
use crate::commands::config::Setting;
use crate::error::Failure;

/// The values of the user file, and the state of the automatic save.
pub(in crate::commands) struct InUse {
    pub project: Option<PathBuf>,
    pub settings: Vec<Setting>,
    pub automatic_save: AutomaticSave,
    pub git: Git,
}

/// Whether the automatic save is on, and the line of `folders` that decides.
#[derive(Serialize)]
pub(in crate::commands) struct AutomaticSave {
    pub on: bool,
    pub value: Option<String>,
    pub origin: Option<String>,
    pub line: Option<usize>,
}

/// The `git` that the `PATH` finds first, and whether it is the script.
#[derive(Serialize)]
pub(in crate::commands) struct Git {
    pub script: bool,
    pub path: Option<PathBuf>,
}

fn setting<T>(key: &'static str, entry: &Entry<T>, value: impl Serialize) -> Setting {
    Setting {
        key,
        value: serde_json::to_value(value).ok(),
        secret: false,
        level: match entry.level {
            Level::Default => "default",
            Level::User => "user",
            Level::Project => "project",
        },
        origin: entry.origin.clone(),
        line: entry.line,
    }
}

/// Read the configuration as `run` and `prune` do.
pub(in crate::commands) fn in_use() -> Result<InUse, Failure> {
    let config = Config::load()?;
    let project = locate(&[]).map(|at| at.folder);
    let own = project
        .as_deref()
        .map_or(&[][..], |at| config.of_project(at));
    let commands = config.commands.iter().chain(own);
    let prune = config.prune(project.as_deref().unwrap_or_else(|| Path::new("")));
    let mut settings: Vec<Setting> = config
        .folders
        .iter()
        .map(|line| setting("folders", &line.value, &line.value.value))
        .collect();
    if settings.is_empty() {
        settings.push(Setting {
            key: "folders",
            value: None,
            secret: false,
            level: "default",
            origin: None,
            line: None,
        });
    }
    let age = &prune.older_than;
    settings.push(setting("prune.older_than", age, &age.value.text));
    settings.push(setting("prune.keep", &prune.keep, prune.keep.value));
    settings.push(setting("prune.gone", &prune.gone, prune.gone.value));
    settings.extend(commands.map(|rule| setting("commands", &rule.value, &rule.value.value)));

    let decides = project.as_deref().and_then(|at| config.folder(at));
    let automatic_save = AutomaticSave {
        on: decides.is_some_and(Entry::adds),
        value: decides.map(|line| line.value.clone()),
        origin: decides.and_then(|line| line.origin.clone()),
        line: decides.and_then(|line| line.line),
    };
    let path = on_path("git");
    let git = Git {
        script: path.as_deref().is_some_and(is_script),
        path,
    };
    Ok(InUse {
        project,
        settings,
        automatic_save,
        git,
    })
}
