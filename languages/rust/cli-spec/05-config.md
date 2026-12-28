# 05 — Config (Rust)

> Prerequisites: [General principles — Config Precedence](../../../programming/cli-design/03-config-precedence.md) for the `CLI > env > project > user > defaults` rule and the XDG paths, and [Config inspection](../../../programming/cli-design/14-config-inspection.md) for the commands that show the configuration. This chapter is the Rust implementation of both.

## Crate stack

| Concern                     | Crate                         |
| --------------------------- | ----------------------------- |
| Layered config loader       | `figment` (`toml`)            |
| Serialization               | `serde` (`derive`)            |
| Position of a key in a file | `toml`                        |
| List of the settings        | `schemars` (`preserve_order`) |
| XDG path resolution         | `directories`                 |
| JSON output                 | `serde_json`                  |

## Rust-specific rules

The general chapter owns the precedence chain, the provenance contract, and the XDG semantics.

- One `Config` struct holds the resolved configuration. It is immutable after construction.
- `figment` does the merge. It records the source of each value.
- `directories` finds the XDG paths. Never hand-roll `$XDG_CONFIG_HOME` logic.
- Every command reads the same `Sources` value: the commands that do the work, and the commands that show the configuration.

The files below are one complete program. It builds with these dependencies:

```sh
cargo add directories thiserror toml
cargo add clap --features derive
cargo add figment@0.10 --features toml
cargo add serde --features derive
cargo add serde_json --features preserve_order
cargo add --dev schemars --features preserve_order
```

## `src/config/mod.rs`

```rust
//! Config loading. Figment merges defaults < user < project < env < CLI.

use std::path::{Path, PathBuf};

use figment::providers::{Format, Serialized, Toml};
use figment::value::{Dict, Map};
use figment::{Figment, Metadata, Profile, Provider, error::Kind};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use toml::de::{DeTable, DeValue};

// The doc comment of each field is its text in `config options`. Only the test
// build derives the schema, so `schemars` stays out of the binary. The type has
// no `Debug`, because that prints the secret.
#[derive(Clone, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    /// The program that opens a file for editing.
    pub editor: String,
    /// The number of seconds before a request fails.
    pub timeout_secs: u64,
    /// The token for the remote service.
    #[cfg_attr(test, schemars(extend("writeOnly" = true)))]
    pub api_token: Option<String>,
    pub log: Log,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(default, deny_unknown_fields)]
pub struct Log {
    /// The format of each log line.
    pub format: LogFormat,
}

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(rename_all = "lowercase")]
pub enum LogFormat {
    #[default]
    Text,
    Json,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            editor: "vi".into(),
            timeout_secs: 30,
            api_token: None,
            log: Log::default(),
        }
    }
}

/// Which project file applies.
pub enum Context {
    CurrentFolder,
    General,
    Project(PathBuf),
}

/// One problem, with no value in its text.
#[derive(Debug, Clone, Serialize, thiserror::Error)]
#[error("{}: {message}", place(origin, *line))]
pub struct Problem {
    pub origin: String,
    pub line: Option<usize>,
    pub message: String,
    pub next: String,
}

/// `file:line`, or the origin alone.
pub fn place(origin: &str, line: Option<usize>) -> String {
    match line {
        Some(line) => format!("{origin}:{line}"),
        None => origin.to_owned(),
    }
}

/// A provider that puts the name of its level into the figment metadata.
struct Level<P>(&'static str, P);

impl<P: Provider> Provider for Level<P> {
    fn metadata(&self) -> Metadata {
        let mut metadata = self.1.metadata();
        metadata.name = self.0.into();
        metadata
    }

    fn data(&self) -> figment::error::Result<Map<Profile, Dict>> {
        self.1.data()
    }
}

/// The merged configuration, and each level on its own, lowest first.
pub struct Sources {
    pub project: Option<PathBuf>,
    pub merged: Figment,
    pub levels: Vec<Figment>,
    pub problems: Vec<Problem>,
}

impl Sources {
    fn add(&mut self, level: &'static str, provider: impl Provider) {
        let level = Figment::from(Level(level, provider));
        self.merged = self.merged.clone().merge(&level);
        self.levels.push(level);
    }

    /// A file that does not parse becomes a problem, and the other levels stay.
    fn add_file(&mut self, level: &'static str, path: &Path) {
        if !path.is_file() {
            return;
        }
        match std::fs::read_to_string(path) {
            Err(e) => self.problems.push(Problem {
                origin: path.display().to_string(),
                line: None,
                message: e.to_string(),
                next: format!("Make {} readable.", path.display()),
            }),
            Ok(text) => match DeTable::parse(&text) {
                Err(e) => self.problems.push(Problem {
                    origin: path.display().to_string(),
                    line: e.span().map(|s| line_at(&text, s.start)),
                    message: e.message().to_owned(),
                    next: format!("Correct the TOML syntax of {}.", path.display()),
                }),
                Ok(_) => self.add(level, Toml::file(path)),
            },
        }
    }
}

pub fn sources(context: &Context, flags: &impl Serialize) -> Sources {
    let mut s = Sources {
        project: project_folder(context),
        merged: Figment::new(),
        levels: Vec::new(),
        problems: Vec::new(),
    };
    s.add("default", Serialized::defaults(Config::default()));
    if let Some(path) = user_file() {
        s.add_file("user", &path);
    }
    if let Some(folder) = s.project.clone() {
        if !folder.is_dir() {
            s.problems.push(Problem {
                origin: folder.display().to_string(),
                line: None,
                message: "the project folder does not exist".into(),
                next: "Give an existing folder to --project.".into(),
            });
        }
        s.add_file("project", &folder.join(PROJECT_FILE));
    }
    s.add("env", Serialized::defaults(variables()));
    s.add("flag", Serialized::defaults(flags));

    if let Err(errors) = s.merged.extract::<Config>() {
        s.problems.extend(errors.into_iter().map(describe));
    }
    s
}

/// `log.format` is `MYAPP_LOG__FORMAT`.
fn variable(key: &str) -> String {
    format!("MYAPP_{}", key.replace('.', "__").to_uppercase())
}

/// The settings that the environment sets. The `Env` provider of figment 0.10
/// parses each text, so `MYAPP_EDITOR=123` becomes a number. This keeps the
/// text of a string setting as it is, and it reads no unknown variable.
fn variables() -> Value {
    let mut root = json!({});
    for setting in crate::settings::all() {
        let Ok(text) = std::env::var(variable(&setting.key)) else {
            continue;
        };
        let mut slot = &mut root;
        for part in setting.key.split('.') {
            slot = &mut slot[part];
        }
        *slot = match setting.kind.as_str() {
            "string" => json!(text),
            _ => serde_json::from_str(&text).unwrap_or(json!(text)),
        };
    }
    root
}

/// The configuration of every other command, from the same sources.
pub fn load(sources: Sources) -> Result<Config, Problem> {
    if let Some(problem) = sources.problems.into_iter().next() {
        return Err(problem);
    }
    sources.merged.extract().map_err(describe)
}

/// Names the key and the origin, and never the value, which can be a secret.
fn describe(error: figment::Error) -> Problem {
    let mut key = error.path.join(".");
    let message = match &error.kind {
        Kind::InvalidType(_, expected) | Kind::InvalidValue(_, expected) => {
            format!("{key} must be {expected}")
        }
        Kind::UnknownVariant(_, accepted) => {
            format!("{key} must be one of {}", accepted.join(", "))
        }
        Kind::UnknownField(name, _) => {
            if !key.ends_with(name.as_str()) {
                key = [error.path.as_slice(), std::slice::from_ref(name)]
                    .concat()
                    .join(".");
            }
            format!("unknown key {key}")
        }
        _ => format!("{key} is not valid"),
    };
    let (origin, line) = match &error.metadata {
        Some(metadata) => origin(metadata, &key),
        None => (None, None),
    };
    let origin = origin.unwrap_or_else(|| "configuration".into());
    let next = match line {
        Some(line) => format!("In {origin}, line {line}, correct {key}."),
        None => format!("Correct {origin}, which sets {key}."),
    };
    Problem {
        origin,
        line,
        message,
        next,
    }
}

/// Where the level of `metadata` sets `key`: a file and its line, a variable,
/// or a flag. A default has no origin.
pub fn origin(metadata: &Metadata, key: &str) -> (Option<String>, Option<usize>) {
    if let Some(file) = metadata.source.as_ref().and_then(|s| s.file_path()) {
        return (Some(file.display().to_string()), line_of(file, key));
    }
    let name = match metadata.name.as_ref() {
        "env" => variable(key),
        "flag" => format!("--{}", key.replace(['.', '_'], "-")),
        _ => return (None, None),
    };
    (Some(name), None)
}

/// Figment gives the file of a value and not its line, so this reads the
/// position of the key from the file. It never reads the value.
fn line_of(file: &Path, key: &str) -> Option<usize> {
    let text = std::fs::read_to_string(file).ok()?;
    let document = DeTable::parse(&text).ok()?;
    let mut table = document.get_ref();
    let mut start = None;
    let mut parts = key.split('.').peekable();
    while let Some(part) = parts.next() {
        let (name, value) = table.get_key_value(part)?;
        start = Some(name.span().start);
        if parts.peek().is_some() {
            let DeValue::Table(inner) = value.get_ref() else {
                return None;
            };
            table = inner;
        }
    }
    start.map(|s| line_at(&text, s))
}

fn line_at(text: &str, offset: usize) -> usize {
    text[..offset].matches('\n').count() + 1
}

fn user_file() -> Option<PathBuf> {
    directories::ProjectDirs::from("com", "you", "myapp")
        .map(|d| d.config_dir().join("config.toml"))
}

const PROJECT_FILE: &str = ".myapp/config.toml";

/// The closest folder with a project file, from the current folder up.
fn project_folder(context: &Context) -> Option<PathBuf> {
    match context {
        Context::General => None,
        Context::Project(folder) => std::path::absolute(folder).ok(),
        Context::CurrentFolder => std::env::current_dir()
            .ok()?
            .ancestors()
            .find(|folder| folder.join(PROJECT_FILE).is_file())
            .map(Path::to_owned),
    }
}
```

`deny_unknown_fields` makes a typo in a TOML file fail. A developer who writes `timeut_secs` gets an error that names the file and the line. An unknown `MYAPP_*` variable is ignored, because `variables` looks up only the names of the settings.

## Canonical-layer → Rust mapping

| Canonical layer (general chapter) | Rust source                                                  |
| --------------------------------- | ------------------------------------------------------------ |
| Defaults                          | `Config::default()`                                          |
| User file                         | `directories::ProjectDirs::config_dir().join("config.toml")` |
| Project file                      | `./.myapp/config.toml`, from the current folder up           |
| Env vars                          | `variables()`: `MYAPP_LOG__FORMAT` sets `log.format`         |
| CLI flags                         | `clap` `Flags`, serialized into `figment`                    |

## XDG path resolution

```rust
use directories::ProjectDirs;

let dirs = ProjectDirs::from("com", "you", "myapp")
    .ok_or_else(|| anyhow::anyhow!("no home directory"))?;

let config_dir = dirs.config_dir();   // $XDG_CONFIG_HOME/myapp
let state_dir  = dirs.state_dir().unwrap_or(dirs.data_dir());  // $XDG_STATE_HOME/myapp or fallback
let cache_dir  = dirs.cache_dir();    // $XDG_CACHE_HOME/myapp
let data_dir   = dirs.data_dir();     // $XDG_DATA_HOME/myapp
```

The `state_dir()` call returns `None` on platforms without a distinct state dir (Windows and macOS). Fall back to `data_dir()`.

## Why `figment` over `config-rs` or `confy`

- `figment` records the source of each value: the name of the provider, and the file of a file provider. It does not record the line. `line_of` in `src/config/mod.rs` adds the line.
- `config-rs` works, but its error messages are vaguer.
- `confy` cannot layer multiple files. It fits only a tiny CLI.

## `config list`, `config get`, `config options`, and `doctor config`

[Config inspection](../../../programming/cli-design/14-config-inspection.md) defines these commands and their output. This section gives the Rust code.

### `src/settings.rs`

The list of the settings comes from the `Config` type, through a JSON Schema that the binary embeds. The doc comment of a field is its description. `writeOnly` is the JSON Schema keyword that marks a secret.

```rust
//! The settings that exist, read from the schema of the configuration types.

use serde::Serialize;
use serde_json::Value;

/// The test below generates this file from `Config`.
const SCHEMA: &str = include_str!("../config.schema.json");

#[derive(Debug, Serialize)]
pub struct Setting {
    pub key: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub accepted: Vec<Value>,
    pub default: Value,
    pub description: String,
    pub secret: bool,
}

pub fn all() -> Vec<Setting> {
    let schema: Value = serde_json::from_str(SCHEMA).expect("the embedded schema is JSON");
    let mut settings = Vec::new();
    collect("", &schema, &mut settings);
    settings
}

fn collect(prefix: &str, schema: &Value, settings: &mut Vec<Setting>) {
    let Some(properties) = schema["properties"].as_object() else {
        return;
    };
    for (name, field) in properties {
        let key = format!("{prefix}{name}");
        if field["properties"].is_object() {
            collect(&format!("{key}."), field, settings);
            continue;
        }
        settings.push(Setting {
            kind: match &field["type"] {
                Value::Array(kinds) => kinds[0].as_str().unwrap_or("any").to_owned(),
                kind => kind.as_str().unwrap_or("any").to_owned(),
            },
            accepted: field["enum"].as_array().cloned().unwrap_or_default(),
            default: field["default"].clone(),
            description: field["description"].as_str().unwrap_or_default().to_owned(),
            secret: field["writeOnly"] == true,
            key,
        });
    }
}

#[cfg(test)]
mod tests {
    use schemars::generate::SchemaSettings;

    /// `UPDATE_SCHEMA=1 cargo test` writes the file. Without it, the test fails
    /// when the file differs from the types.
    #[test]
    fn schema_is_current() {
        let schema = SchemaSettings::draft2020_12()
            .with(|s| s.inline_subschemas = true)
            .into_generator()
            .into_root_schema_for::<crate::config::Config>();
        let text = serde_json::to_string_pretty(&schema).unwrap() + "\n";
        if std::env::var_os("UPDATE_SCHEMA").is_some() {
            std::fs::write("config.schema.json", &text).unwrap();
        } else {
            assert_eq!(text, super::SCHEMA, "run `UPDATE_SCHEMA=1 cargo test`");
        }
    }
}
```

The test in this file writes the schema, so `schemars` is only a development dependency. Create the file once, before the first build:

```sh
echo '{}' > config.schema.json
UPDATE_SCHEMA=1 cargo test
```

Commit `config.schema.json`. After that, `cargo test` fails when the file differs from the types.

### `src/commands/mod.rs`

```rust
pub mod config;
```

### `src/commands/config.rs`

```rust
//! `config list`, `config get`, `config options`, and `doctor config`.

use figment::Figment;
use serde::Serialize;
use serde_json::{Value, json};

use crate::config::{self, Problem, Sources, place};
use crate::settings::{self, Setting};

/// A refusal, with a `sysexits` code.
#[derive(Debug, thiserror::Error)]
pub enum Refusal {
    #[error("{0} is not a setting. Run `myapp config options`.")]
    UnknownKey(String),
    #[error("{0}\nRun `myapp doctor config` to see every problem.")]
    BadConfig(Problem),
}

impl Refusal {
    pub fn exit_code(&self) -> u8 {
        match self {
            Self::UnknownKey(_) => 64,
            Self::BadConfig(_) => 78,
        }
    }
}

type Result<T> = std::result::Result<T, Refusal>;

/// The version of the JSON output.
const SCHEMA_VERSION: u8 = 1;

/// The value of one setting at one level.
#[derive(Serialize)]
struct Reading {
    key: String,
    value: Value,
    secret: bool,
    level: String,
    origin: Option<String>,
    line: Option<usize>,
    #[serde(skip)]
    shown: String,
}

/// Reads one setting from the merged figment, or from the figment of a level.
fn read(figment: &Figment, setting: &Setting) -> Option<Reading> {
    let found = figment.find_value(&setting.key).ok()?;
    let metadata = figment.get_metadata(found.tag())?;
    let (origin, line) = config::origin(metadata, &setting.key);
    let value = serde_json::to_value(&found).ok()?;
    let shown = match toml::Value::try_from(&found) {
        _ if value.is_null() => "<unset>".into(),
        _ if setting.secret => "<set>".into(),
        Ok(value) => value.to_string(),
        Err(_) => value.to_string(),
    };
    Some(Reading {
        key: setting.key.clone(),
        value: if setting.secret { Value::Null } else { value },
        secret: setting.secret,
        level: metadata.name.to_string(),
        origin,
        line,
        shown,
    })
}

fn read_all(sources: &Sources) -> Vec<Reading> {
    let settings = settings::all();
    settings
        .iter()
        .filter_map(|s| read(&sources.merged, s))
        .collect()
}

fn as_json(sources: &Sources, readings: &[Reading]) -> Value {
    json!({
        "schema_version": SCHEMA_VERSION,
        "context": { "project": sources.project },
        "settings": readings,
    })
}

fn print(sources: &Sources, readings: &[Reading], json: bool) {
    if json {
        println!("{:#}", as_json(sources, readings));
        return;
    }
    for r in readings {
        let origin = place(r.origin.as_deref().unwrap_or("-"), r.line);
        println!("{}\t{origin}\t{}={}", r.level, r.key, r.shown);
    }
}

/// A command that shows values stops when the program itself cannot start.
fn require_valid(sources: &Sources) -> Result<()> {
    match sources.problems.first() {
        Some(problem) => Err(Refusal::BadConfig(problem.clone())),
        None => Ok(()),
    }
}

fn find(key: &str) -> Result<Setting> {
    let found = settings::all().into_iter().find(|s| s.key == key);
    found.ok_or_else(|| Refusal::UnknownKey(key.to_owned()))
}

pub fn list(sources: &Sources, json: bool) -> Result<()> {
    require_valid(sources)?;
    print(sources, &read_all(sources), json);
    Ok(())
}

pub fn get(sources: &Sources, key: &str, all_levels: bool, json: bool) -> Result<()> {
    let setting = find(key)?;
    require_valid(sources)?;
    let readings: Vec<Reading> = if all_levels {
        let highest_first = sources.levels.iter().rev();
        highest_first
            .filter_map(|level| read(level, &setting))
            .collect()
    } else {
        read(&sources.merged, &setting).into_iter().collect()
    };
    print(sources, &readings, json);
    Ok(())
}

pub fn options(key: Option<&str>, json: bool) -> Result<()> {
    let settings = match key {
        Some(key) => vec![find(key)?],
        None => settings::all(),
    };
    if json {
        println!(
            "{:#}",
            json!({ "schema_version": SCHEMA_VERSION, "options": settings })
        );
        return Ok(());
    }
    for s in settings {
        let accepted: Vec<String> = s.accepted.iter().map(Value::to_string).collect();
        let accepted = if accepted.is_empty() {
            "-".into()
        } else {
            accepted.join("|")
        };
        let default = if s.default.is_null() {
            "-".into()
        } else {
            s.default.to_string()
        };
        println!(
            "{}\t{}\t{accepted}\t{default}\t{}",
            s.key, s.kind, s.description
        );
    }
    Ok(())
}

/// Shows the context, the values that load, and each problem with its next step.
pub fn doctor(sources: &Sources, json: bool) -> u8 {
    let readings = read_all(sources);
    let problems = &sources.problems;
    let code = if problems.is_empty() { 0 } else { 78 };
    if json {
        let mut report = as_json(sources, &readings);
        report["problems"] = json!(problems);
        println!("{report:#}");
        return code;
    }
    match &sources.project {
        Some(folder) => println!("context: project {}\n", folder.display()),
        None => println!("context: general\n"),
    }
    if !problems.is_empty() {
        println!("No command uses these values until each failure below is fixed:");
    }
    print(sources, &readings, false);
    println!();
    if problems.is_empty() {
        println!("config  OK  every value is valid");
        return code;
    }
    for problem in problems {
        println!("config  FAIL  {problem}");
    }
    println!("\nNext:");
    for problem in problems {
        println!("  {}", problem.next);
    }
    println!("  To list every key, run: myapp config options");
    code
}
```

### `src/main.rs`

```rust
use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Args, Parser, Subcommand};
use serde::Serialize;

use crate::commands::config::Refusal;

mod commands;
mod config;
mod settings;

#[derive(Parser)]
struct Cli {
    #[command(flatten)]
    context: ContextArgs,
    /// Print JSON.
    #[arg(long, global = true)]
    json: bool,
    #[command(subcommand)]
    command: Command,
}

#[derive(Args)]
struct ContextArgs {
    /// Apply no project.
    #[arg(long, global = true, conflicts_with = "project")]
    general: bool,
    /// Apply the project in this folder.
    #[arg(long, global = true, value_name = "FOLDER")]
    project: Option<PathBuf>,
}

/// The flags of a command that set a configuration value. A flag that the user
/// did not pass is absent from the flag level.
#[derive(Args, Default, Serialize)]
struct Flags {
    #[arg(long)]
    #[serde(skip_serializing_if = "Option::is_none")]
    timeout_secs: Option<u64>,
}

#[derive(Subcommand)]
enum Command {
    /// Do the work of the program.
    Sync(Flags),
    /// Show the configuration.
    #[command(subcommand)]
    Config(ConfigCommand),
    /// Find problems.
    #[command(subcommand)]
    Doctor(DoctorCommand),
}

#[derive(Subcommand)]
enum ConfigCommand {
    /// Show each value in use and its source.
    List,
    /// Show one value and its source.
    Get {
        key: String,
        /// Show each level that sets the key, highest first.
        #[arg(long)]
        all_levels: bool,
    },
    /// Show the settings that exist.
    Options { key: Option<String> },
}

#[derive(Subcommand)]
enum DoctorCommand {
    /// Examine the configuration.
    Config,
}

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(code) => code.into(),
        Err(refusal) => {
            eprintln!("Error: {refusal}");
            refusal.exit_code().into()
        }
    }
}

fn run(cli: Cli) -> Result<u8, Refusal> {
    let context = match (cli.context.general, cli.context.project) {
        (true, _) => config::Context::General,
        (false, Some(folder)) => config::Context::Project(folder),
        (false, None) => config::Context::CurrentFolder,
    };
    let flags = match &cli.command {
        Command::Sync(flags) => flags,
        _ => &Flags::default(),
    };
    let sources = config::sources(&context, flags);
    match cli.command {
        Command::Sync(_) => {
            let config = config::load(sources).map_err(Refusal::BadConfig)?;
            println!("sync with a timeout of {} seconds", config.timeout_secs);
        }
        Command::Config(ConfigCommand::List) => commands::config::list(&sources, cli.json)?,
        Command::Config(ConfigCommand::Get { key, all_levels }) => {
            commands::config::get(&sources, &key, all_levels, cli.json)?;
        }
        Command::Config(ConfigCommand::Options { key }) => {
            commands::config::options(key.as_deref(), cli.json)?;
        }
        Command::Doctor(DoctorCommand::Config) => {
            return Ok(commands::config::doctor(&sources, cli.json));
        }
    }
    Ok(0)
}
```

`skip_serializing_if` keeps a `None` out of the flag level. Only a flag that the user passed can win. The flags belong to `sync`, so the `config` commands do not see them.

This program knows a project by its folder, so `--project` takes a folder. The folder must exist, and its project file is optional.

### The output

The user file sets three values:

```toml
editor = "nvim"
timeout_secs = 45

[log]
format = "json"
```

The project file replaces one of them:

```toml
# This project has slow requests.
timeout_secs = 60
```

In `/repo`, the program prints the level, the origin, and the value, with a tab between them:

```text
$ myapp config list
user	/home/you/.config/myapp/config.toml:1	editor="nvim"
project	/repo/.myapp/config.toml:2	timeout_secs=60
default	-	api_token=<unset>
user	/home/you/.config/myapp/config.toml:5	log.format="json"

$ myapp config get timeout_secs --all-levels
project	/repo/.myapp/config.toml:2	timeout_secs=60
user	/home/you/.config/myapp/config.toml:2	timeout_secs=45
default	-	timeout_secs=30
```

If the project file has the typo `timeut_secs`, `config list` and `sync` stop with the exit code 78. `doctor config` still runs, and it exits with 78 too:

```text
$ myapp doctor config
context: project /repo

No command uses these values until each failure below is fixed:
user	/home/you/.config/myapp/config.toml:1	editor="nvim"
user	/home/you/.config/myapp/config.toml:2	timeout_secs=45
default	-	api_token=<unset>
user	/home/you/.config/myapp/config.toml:5	log.format="json"

config  FAIL  /repo/.myapp/config.toml:2: unknown key timeut_secs

Next:
  In /repo/.myapp/config.toml, line 2, correct timeut_secs.
  To list every key, run: myapp config options
```

### Where each part comes from

- The level is `Metadata::name`. The `Level` provider sets it, because `figment` names a file provider only `TOML file`.
- The file is `Metadata::source`. `Figment::get_metadata` finds the metadata from the tag of the value that won, so the output cannot name a file that lost.
- The line comes from the `toml` crate. `line_of` takes the file from the metadata and reads the position of the key. It does not read the value, so it is not a second resolver.
- `--all-levels` reads the figment of each level. `merged` is the merge of those same figments.

### Limits

- `figment` stops at the first value that does not fit the type. After the user corrects it, `doctor config` shows the next one. A file with a syntax error does not hide the problems of the other levels.
- Do not print a `figment` error or a `toml` error with `Display`. The text can quote the wrong value or its source line, which can be a secret. `describe` builds the message from the key and the expected type.

## Anti-patterns specific to Rust

- Storing `Config` in a `static`. Build it in `main`, and pass `&Config` (or `Arc<Config>` on `AppContext`) everywhere.
- Mutating `Config` after construction. If you need a derived version, clone the value and build a new one.
- Using `dirs` instead of `directories`. `directories` gives the paths of one application.
- Bringing in `serde_yaml`. The crate is unmaintained. Prefer TOML, or use `serde_yaml_ng`.

## See also

- [General principle — Config Precedence](../../../programming/cli-design/03-config-precedence.md)
- [General principle — Config inspection](../../../programming/cli-design/14-config-inspection.md)
- [04 — Logging (Rust)](./04-logging.md) — log destination uses the same precedence
- [07 — Dependencies (Rust)](./07-dependencies.md) — figment + directories rationale

## References

- [`figment`](https://docs.rs/figment/) · [`directories`](https://docs.rs/directories/) · [`schemars`](https://docs.rs/schemars/) · [`toml`](https://docs.rs/toml/)
- [XDG Base Directory Specification](https://specifications.freedesktop.org/basedir/latest/index.html)
