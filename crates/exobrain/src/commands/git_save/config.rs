//! The configuration of the automatic save: the built-in rules, the user
//! file, and what they say about a command and a project.
//!
//! `run`, `config`, `setup`, and `prune` read it through [`Config::load`].
//! The rest of this file starts no process and reads no other file.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};

use globset::{GlobBuilder, GlobMatcher};
use serde::{Deserialize, Serialize};
use toml::Spanned;

use crate::cli::git_save::Age;
use crate::error::{Failure, Kind};

/// The commands that get a save with no line of the user.
const BUILT_IN: [&str; 30] = [
    "reset",
    "restore",
    "checkout",
    "switch",
    "clean",
    "rebase",
    "rm",
    "branch -d",
    "branch --delete",
    "branch -D",
    "branch -M",
    "branch -C",
    "branch -f",
    "branch --force",
    "branch --delete-merged",
    "tag -d",
    "tag --delete",
    "tag -f",
    "tag --force",
    "stash drop",
    "stash clear",
    "stash pop",
    "worktree remove",
    "merge --abort",
    "cherry-pick --abort",
    "cherry-pick --skip",
    "revert --abort",
    "revert --skip",
    "am --abort",
    "am --skip",
];

/// The options of git itself whose value is the next argument.
const WITH_VALUE: [&str; 8] = [
    "-C",
    "-c",
    "--git-dir",
    "--work-tree",
    "--namespace",
    "--super-prefix",
    "--config-env",
    "--attr-source",
];

/// The user file. The comment of each field is its text in the example file.
#[derive(Default, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(default, deny_unknown_fields)]
struct UserFile {
    /// The folders with an automatic save. A line is a path that starts with
    /// `~/` or `/`, or a name with no slash, and it covers all below that
    /// folder. A path is the real path, because one through a link matches
    /// nothing.
    #[cfg_attr(test, schemars(with = "Vec<String>", example = ["~/Projects/"]))]
    folders: Vec<Spanned<String>>,
    /// The git commands that get a save first, besides the built-in ones. A
    /// line is a subcommand or an alias, with words or options after it.
    #[cfg_attr(test, schemars(with = "Vec<String>", example = ["commit --amend", "!switch"]))]
    commands: Vec<Spanned<String>>,
    /// Which saves `exobrain git-save prune` deletes: each one that is older
    /// than this and none of the newest ones that it keeps. With `gone`, `prune
    /// --all` deletes the saves of a project whose folder is gone too.
    prune: PruneTable,
    /// The commands of one project. The name of the table is the real path of
    /// its folder. It can hold a table `prune` too.
    #[cfg_attr(test, schemars(with = "BTreeMap<String, ProjectTable>"))]
    projects: BTreeMap<Spanned<String>, ProjectTable>,
}

/// The table of one project.
#[derive(Default, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(default, deny_unknown_fields)]
struct ProjectTable {
    #[cfg_attr(test, schemars(with = "Vec<String>", example = ["merge"]))]
    commands: Vec<Spanned<String>>,
    prune: PruneTable,
}

/// The values of `prune`, of the user or of one project.
#[derive(Default, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(default, deny_unknown_fields)]
struct PruneTable {
    #[cfg_attr(test, schemars(with = "String", example = "30d"))]
    older_than: Option<Spanned<Age>>,
    #[cfg_attr(test, schemars(with = "usize", example = 10))]
    keep: Option<Spanned<NonZeroUsize>>,
    #[cfg_attr(test, schemars(with = "bool", example = false))]
    gone: Option<Spanned<bool>>,
}

/// Which level a value comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub(super) enum Level {
    /// The program itself.
    Default,
    /// The user file.
    User,
    /// The table of a project in the user file.
    Project,
}

/// One value, such as a line of a list, and where it stands.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub(super) struct Entry<T = String> {
    /// The value as the user wrote it.
    pub value: T,
    /// Which level it comes from.
    pub level: Level,
    /// The user file, or nothing for a built-in rule.
    pub origin: Option<String>,
    /// The line number in that file.
    pub line: Option<usize>,
}

impl Entry {
    /// Whether the line switches something on, and is no exception.
    pub(super) fn adds(&self) -> bool {
        !self.value.starts_with('!')
    }
}

impl<T> Entry<T> {
    const fn default(value: T) -> Self {
        Self {
            value,
            level: Level::Default,
            origin: None,
            line: None,
        }
    }

    /// The origin in one word: the file with the line, or `-`.
    pub(super) fn place(&self) -> String {
        match (&self.origin, self.line) {
            (Some(origin), Some(line)) => format!("{origin}:{line}"),
            _ => "-".to_owned(),
        }
    }
}

/// A line of `folders`.
pub(super) struct Folder {
    pub value: Entry,
    pattern: Pattern,
}

enum Pattern {
    /// The whole path of a folder.
    Path(GlobMatcher),
    /// The name of a folder at any level.
    Name(GlobMatcher),
}

/// A line of `commands`: a subcommand, the words after it, and its options.
pub(super) struct Rule {
    pub value: Entry,
    subcommand: String,
    words: Vec<String>,
    options: Vec<String>,
}

/// The policy of `prune`: the values that a level holds, or that count.
#[derive(Clone)]
pub(super) struct Prune {
    pub older_than: Entry<Age>,
    pub keep: Entry<NonZeroUsize>,
    pub gone: Entry<bool>,
}

/// The configuration in use.
pub(super) struct Config {
    /// The user file, where a home folder is known. It can be absent.
    pub file: Option<PathBuf>,
    /// The lines of `folders`.
    pub folders: Vec<Folder>,
    /// The built-in rules, and then those of the user.
    pub commands: Vec<Rule>,
    prune: Prune,
    projects: Vec<(PathBuf, Vec<Rule>, Prune)>,
}

/// The folder in a variable, where it holds one.
pub(super) fn folder_in(name: &str) -> Option<PathBuf> {
    let value = std::env::var_os(name).filter(|value| !value.is_empty())?;
    Some(PathBuf::from(value))
}

/// The real path of the home folder.
pub(super) fn home() -> Option<PathBuf> {
    let home = folder_in("HOME")?;
    Some(home.canonicalize().unwrap_or(home))
}

/// The folder in a variable, or its default below the home folder.
pub(super) fn folder_or(name: &str, default: &str) -> Option<PathBuf> {
    folder_in(name).or_else(|| Some(folder_in("HOME")?.join(default)))
}

/// The path of the user file, where a home folder is known.
pub(super) fn user_file() -> Option<PathBuf> {
    Some(folder_or("XDG_CONFIG_HOME", ".config")?.join("exobrain/git-save.toml"))
}

/// The built-in rules.
pub(super) fn built_in() -> Vec<Rule> {
    let value = |text: &&str| Entry::default((*text).to_owned());
    let rules = BUILT_IN.iter().map(|text| Rule::parse(value(text)));
    rules.filter_map(Result::ok).collect()
}

impl Config {
    /// The configuration with no line of the user file.
    pub(super) fn empty() -> Result<Self, Failure> {
        Self::parse(user_file(), "", Path::new(""))
    }

    /// Read the user file. Where none exists, only the built-in rules hold.
    pub(super) fn load() -> Result<Self, Failure> {
        let file = user_file();
        let text = match file.as_deref().map(std::fs::read_to_string) {
            None => String::new(),
            Some(Ok(text)) => text,
            Some(Err(e)) => {
                let path = file.clone().unwrap_or_default();
                if e.kind() != std::io::ErrorKind::NotFound || path.is_symlink() {
                    return Err(invalid(&path.display().to_string(), &e.to_string()));
                }
                String::new()
            }
        };
        let home = home().unwrap_or_default();
        Self::parse(file, &text, &home)
    }

    fn parse(file: Option<PathBuf>, text: &str, home: &Path) -> Result<Self, Failure> {
        let origin = file
            .as_ref()
            .map_or_else(String::new, |file| file.display().to_string());
        let line_at = |at: usize| text.bytes().take(at).filter(|b| *b == b'\n').count() + 1;
        let error = |at: usize, why: &str| {
            let line = line_at(at);
            let source = text.lines().nth(line - 1).unwrap_or_default().trim();
            invalid(&format!("{origin}:{line}"), &format!("{why}, in: {source}"))
        };
        let read: UserFile = toml::from_str(text).map_err(|e| {
            let why = e.message().lines().next().unwrap_or_default();
            error(e.span().map_or(0, |span| span.start), why)
        })?;
        let place = |at: usize| (Some(origin.clone()), Some(line_at(at)));
        let value = |found: &Spanned<String>, level| found_at(found, level, &place);
        let rules = |lines: &[Spanned<String>], level| {
            let rule = |found: &Spanned<String>| {
                Rule::parse(value(found, level)).map_err(|why| error(found.span().start, why))
            };
            lines.iter().map(rule).collect::<Result<Vec<_>, _>>()
        };
        let folder = |found: &Spanned<String>| {
            Folder::parse(value(found, Level::User), home)
                .map_err(|why| error(found.span().start, &why))
        };
        let folders = read.folders.iter().map(folder).collect::<Result<_, _>>()?;
        let mut commands = built_in();
        commands.extend(rules(&read.commands, Level::User)?);
        let prune = Prune::built_in().with(&read.prune, Level::User, &place);
        let mut projects = Vec::new();
        for (name, table) in &read.projects {
            let path = whole_path(name.get_ref(), home).ok_or_else(|| {
                let why = "the name of a project is a path that starts with `~/` or `/`";
                error(name.span().start, why)
            })?;
            let own = prune.clone().with(&table.prune, Level::Project, &place);
            projects.push((path, rules(&table.commands, Level::Project)?, own));
        }
        Ok(Self {
            file,
            folders,
            commands,
            prune,
            projects,
        })
    }

    /// The rules of the project at `folder` alone.
    pub(super) fn of_project(&self, folder: &Path) -> &[Rule] {
        let own = self.projects.iter().find(|(path, ..)| path == folder);
        own.map_or(&[], |(_, rules, _)| rules)
    }

    /// The policy that counts for the project at `folder`.
    pub(super) fn prune(&self, folder: &Path) -> &Prune {
        let own = self.projects.iter().find(|(path, ..)| path == folder);
        own.map_or(&self.prune, |(_, _, prune)| prune)
    }

    /// Whether a rule of any level can save before `call`.
    pub(super) fn can_save(&self, call: &Call) -> bool {
        let of_projects = self.projects.iter().flat_map(|(_, rules, _)| rules);
        let mut rules = self.commands.iter().chain(of_projects);
        rules.any(|rule| rule.value.adds() && rule.names(call))
    }

    /// The rule that decides about `call` in the project at `folder`.
    pub(super) fn rule(&self, call: &Call, folder: Option<&Path>) -> Option<&Entry> {
        let own = folder.map_or(&[][..], |folder| self.of_project(folder));
        deciding(own, call).or_else(|| deciding(&self.commands, call))
    }

    /// The line of `folders` that decides about the project at `folder`.
    pub(super) fn folder(&self, folder: &Path) -> Option<&Entry> {
        let mut lines = self.folders.iter().rev();
        lines
            .find(|line| line.covers(folder))
            .map(|line| &line.value)
    }
}

/// The file and the line of a place in the text.
type Place<'a> = &'a dyn Fn(usize) -> (Option<String>, Option<usize>);

fn found_at<T: Clone>(found: &Spanned<T>, level: Level, place: Place) -> Entry<T> {
    let (origin, line) = place(found.span().start);
    let value = found.get_ref().clone();
    Entry {
        value,
        level,
        origin,
        line,
    }
}

impl Prune {
    fn built_in() -> Self {
        let age = Age {
            text: "30d".to_owned(),
            seconds: 30 * 86_400,
        };
        Self {
            older_than: Entry::default(age),
            keep: Entry::default(NonZeroUsize::MIN.saturating_add(9)),
            gone: Entry::default(false),
        }
    }

    /// The same policy, with each value that `table` holds in its place.
    fn with(mut self, table: &PruneTable, level: Level, place: Place) -> Self {
        if let Some(found) = &table.older_than {
            self.older_than = found_at(found, level, place);
        }
        if let Some(found) = &table.keep {
            self.keep = found_at(found, level, place);
        }
        if let Some(found) = &table.gone {
            self.gone = found_at(found, level, place);
        }
        self
    }
}

/// The last rule that names `call`.
pub(super) fn deciding<'a>(rules: &'a [Rule], call: &Call) -> Option<&'a Entry> {
    let mut rules = rules.iter().rev();
    rules.find(|rule| rule.names(call)).map(|rule| &rule.value)
}

fn invalid(place: &str, why: &str) -> Failure {
    Failure::new(Kind::ConfigInvalid, "the configuration has an error")
        .at(&place)
        .because(&why)
        .next("correct that line. `exobrain git-save config` reads the file again")
}

/// The path that `~/` or `/` starts, with no slash at its end.
fn whole_path(text: &str, home: &Path) -> Option<PathBuf> {
    let below = text.strip_prefix("~/").map(|below| home.join(below));
    let path = below.or_else(|| text.starts_with('/').then(|| PathBuf::from(text)))?;
    // The components leave out a slash at the end.
    Some(path.components().collect())
}

impl Folder {
    fn parse(value: Entry, home: &Path) -> Result<Self, String> {
        let text = value.value.strip_prefix('!').unwrap_or(&value.value);
        let below = text.strip_prefix("~/");
        let is_path = below.is_some() || text.starts_with('/');
        // `~/` alone and `/` alone leave no text here.
        let text = below.unwrap_or(text).trim_end_matches('/');
        let whole = match below {
            Some(_) => {
                let home = home.to_str().ok_or("the home folder has no UTF-8 name")?;
                format!("{}/{text}", escaped(home).trim_end_matches('/'))
            }
            None if is_path => format!("/{}", text.trim_start_matches('/')),
            None => text.to_owned(),
        };
        let whole = match whole.trim_end_matches('/') {
            "" if is_path => "/",
            whole => whole,
        };
        if whole.is_empty() || (!is_path && whole.contains('/')) {
            return Err(
                "a line of `folders` is a path that starts with `~/` or `/`, or a name with no slash"
                    .to_owned(),
            );
        }
        let glob = GlobBuilder::new(&with_plain_braces(whole))
            .literal_separator(true)
            .backslash_escape(true)
            .build()
            .map_err(|e| format!("a line of `folders` is no pattern: {}", e.kind()))?
            .compile_matcher();
        let pattern = if is_path {
            Pattern::Path(glob)
        } else {
            Pattern::Name(glob)
        };
        Ok(Self { value, pattern })
    }

    /// Whether the line names `folder` or one above it.
    pub(super) fn covers(&self, folder: &Path) -> bool {
        folder.ancestors().any(|above| match &self.pattern {
            Pattern::Path(glob) => glob.is_match(above),
            Pattern::Name(glob) => above.file_name().is_some_and(|name| glob.is_match(name)),
        })
    }
}

/// The pattern with each brace escaped. git reads a brace as it is, and
/// `globset` reads a choice.
fn with_plain_braces(pattern: &str) -> String {
    let mut text = String::new();
    let mut escape = false;
    for c in pattern.chars() {
        if !escape && matches!(c, '{' | '}') {
            text.push('\\');
        }
        escape = !escape && c == '\\';
        text.push(c);
    }
    text
}

/// A path as a pattern that names only this path.
fn escaped(path: &str) -> String {
    let mut text = String::new();
    for c in path.chars() {
        if matches!(c, '*' | '?' | '[' | '\\') {
            text.push('\\');
        }
        text.push(c);
    }
    text
}

/// The line of `folders` that names exactly `folder`, or nothing where TOML
/// cannot hold its name.
pub(super) fn line_for(folder: &Path, home: Option<&Path>) -> Option<String> {
    let below = home.and_then(|home| folder.strip_prefix(home).ok());
    let line = match below {
        Some(below) => format!("~/{}/", escaped(below.to_str()?)),
        None => format!("{}/", escaped(folder.to_str()?)),
    };
    // The home folder and the root end in one slash.
    Some(line.replace("//", "/"))
}

/// A text as TOML holds it.
pub(super) fn quoted(text: &str) -> String {
    // A string of JSON is a basic string of TOML too.
    serde_json::to_string(text).unwrap_or_default()
}

/// The arguments of a git command.
pub(super) struct Call<'a> {
    /// The options of git itself, before the subcommand.
    pub options: &'a [OsString],
    /// The subcommand or the alias.
    pub subcommand: String,
    arguments: Vec<String>,
}

impl<'a> Call<'a> {
    /// Find the subcommand, or nothing where the call has none.
    pub(super) fn parse(args: &'a [OsString]) -> Option<Self> {
        let mut at = 0;
        loop {
            let arg = args.get(at)?.to_string_lossy();
            if !arg.starts_with('-') {
                let arguments = args.iter().skip(at + 1);
                return Some(Self {
                    options: args.get(..at)?,
                    subcommand: arg.into_owned(),
                    arguments: arguments
                        .map(|a| a.to_string_lossy().into_owned())
                        .collect(),
                });
            }
            at += if WITH_VALUE.contains(&&*arg) { 2 } else { 1 };
        }
    }
}

impl Rule {
    fn parse(value: Entry) -> Result<Self, &'static str> {
        let text = value.value.strip_prefix('!').unwrap_or(&value.value);
        let mut parts = text.split_whitespace().map(str::to_owned);
        let subcommand = parts
            .next()
            .filter(|first| !first.starts_with('-'))
            .ok_or("a line of `commands` starts with a git subcommand or an alias")?;
        let (options, words) = parts.partition(|part| part.starts_with('-'));
        Ok(Self {
            value,
            subcommand,
            words,
            options,
        })
    }

    fn names(&self, call: &Call) -> bool {
        let arguments = call.arguments.as_slice();
        // What follows a `--` is no option.
        let end = arguments.iter().position(|arg| arg == "--");
        let given = arguments
            .get(..end.unwrap_or(arguments.len()))
            .unwrap_or_default();
        self.subcommand == call.subcommand
            && arguments.starts_with(&self.words)
            && self.options.iter().all(|option| {
                let mut given = given.iter();
                if self.value.adds() {
                    given.any(|arg| can_mean(arg, option))
                } else {
                    // An exception is exact, so a doubt saves.
                    given.any(|arg| arg == option)
                }
            })
    }
}

/// Whether git can read `option` in the argument `arg`: as it is, in a group
/// of short ones, shortened, or with a value.
fn can_mean(arg: &str, option: &str) -> bool {
    if arg == option {
        return true;
    }
    if option.starts_with("--") {
        let name = arg.split('=').next().unwrap_or_default();
        return name.len() > 2 && option.starts_with(name);
    }
    let group = arg
        .strip_prefix('-')
        .filter(|group| !group.starts_with('-'));
    group.is_some_and(|group| option.chars().skip(1).all(|c| group.contains(c)))
}

#[cfg(test)]
mod tests {
    use std::ffi::OsString;
    use std::path::{Path, PathBuf};

    use proptest::prelude::*;

    use super::{Call, Config, built_in, deciding, line_for, quoted};

    const EXAMPLE: &str = include_str!("../../../git-save.example.toml");

    fn config(text: &str) -> Config {
        let file = PathBuf::from("/c.toml");
        Config::parse(Some(file), text, Path::new("/h/u")).unwrap()
    }

    fn args(text: &[&str]) -> Vec<OsString> {
        text.iter().map(OsString::from).collect()
    }

    /// Whether the last line that names the call adds a save.
    fn saves(config: &Config, call: &[OsString]) -> bool {
        let Some(call) = Call::parse(call) else {
            return false;
        };
        config.rule(&call, None).is_some_and(super::Entry::adds)
    }

    /// Wrap a text to 80 columns of comment.
    fn comment(text: &str) -> String {
        let mut lines = vec![String::from("#")];
        for word in text.split_whitespace() {
            let last = lines.last_mut().unwrap();
            if last.len() + 1 + word.len() > 79 {
                lines.push(format!("# {word}"));
            } else {
                last.push(' ');
                last.push_str(word);
            }
        }
        lines.join("\n") + "\n"
    }

    /// The example file, made from the types that read the user file.
    #[test]
    fn the_example_file_comes_from_the_types() {
        let schema = serde_json::to_value(schemars::schema_for!(super::UserFile)).unwrap();
        let list = |of: &serde_json::Value| {
            let example = of["examples"][0].as_array().unwrap();
            let example: Vec<String> = example.iter().map(ToString::to_string).collect();
            format!("commands = [{}]\n", example.join(", "))
        };
        let head = EXAMPLE.split("\n\n").next().unwrap();
        let mut text = format!("{head}\n");
        let order = ["folders", "commands", "prune", "projects"];
        let keys = schema["properties"].as_object().unwrap();
        assert_eq!(keys.len(), order.len());
        for key in order {
            let of = &keys[key];
            text.push('\n');
            text.push_str(&comment(of["description"].as_str().unwrap()));
            let value = match key {
                "folders" => list(of).replace("commands", key),
                "commands" => format!("# {}", list(of)),
                "prune" => {
                    let table = &schema["$defs"]["PruneTable"]["properties"];
                    let values = table.as_object().unwrap().iter();
                    let line = |(key, of): (_, &serde_json::Value)| {
                        format!("# {key} = {}\n", of["examples"][0])
                    };
                    values
                        .map(line)
                        .fold("# [prune]\n".to_owned(), |all, line| all + &line)
                }
                _ => {
                    let table = &schema["$defs"]["ProjectTable"]["properties"]["commands"];
                    format!("# [{key}.\"~/Projects/foo\"]\n# {}", list(table))
                }
            };
            text.push_str(&value);
        }
        assert_eq!(EXAMPLE, text);
        assert_eq!(config(EXAMPLE).folders.len(), 1);
    }

    #[test]
    fn an_error_names_its_line_and_shows_it() {
        let file = Some(PathBuf::from("/c.toml"));
        let text = "folders = []\ncommands = [\"a\",\n  \"-b\"]\n";
        let error = Config::parse(file, text, Path::new("/h/u")).err().unwrap();
        assert_eq!(error.place.as_deref(), Some("/c.toml:3"));
        assert!(error.why.unwrap().ends_with("in: \"-b\"]"));
    }

    #[test]
    fn a_brace_is_plain_with_a_backslash_and_without_one() {
        for line in ["/h/a{b,c}", r"/h/a\{b,c\}"] {
            let config = config(&format!("folders = ['{line}']"));
            assert!(config.folder(Path::new("/h/a{b,c}")).is_some(), "{line}");
            assert!(config.folder(Path::new("/h/ab")).is_none(), "{line}");
        }
    }

    #[test]
    fn the_home_and_the_root_can_be_a_line() {
        for (line, other) in [("~/", false), ("/", true), ("/h/", true), ("*", true)] {
            let config = config(&format!("folders = [{line:?}]"));
            assert!(config.folder(Path::new("/h/u/a")).is_some(), "{line}");
            let found = config.folder(Path::new("/h/v")).is_some();
            assert_eq!(found, other, "{line}");
        }
        let home = Path::new("/h/u");
        assert_eq!(line_for(home, Some(home)).unwrap(), "~/");
        assert_eq!(line_for(Path::new("/"), Some(home)).unwrap(), "/");
    }

    /// Words that stand in git commands and in rules, and any other text.
    fn word() -> impl Strategy<Value = String> {
        prop_oneof![
            prop::sample::select(vec![
                "reset",
                "branch",
                "stash",
                "drop",
                "-D",
                "-d",
                "-rd",
                "--delete",
                "--del",
                "--force",
                "--force=x",
                "-C",
                "-c",
                "--git-dir",
                "--",
                "-",
                "x",
            ])
            .prop_map(str::to_owned),
            ".{0,8}",
        ]
    }

    fn words() -> impl Strategy<Value = Vec<OsString>> {
        prop::collection::vec(word().prop_map(OsString::from), 0..6)
    }

    proptest! {
        #[test]
        fn no_text_makes_a_parser_panic(call in words(), folder in ".*", rule in ".*") {
            let text = format!("folders = [{}]\ncommands = [{}]", quoted(&folder), quoted(&rule));
            for text in [&text, &folder] {
                let read = Config::parse(None, text, Path::new("/h/u"));
                if let Ok(config) = read {
                    let _ = saves(&config, &call);
                    let _ = config.folder(Path::new("/h/u/a"));
                }
            }
        }

        #[test]
        fn an_option_of_git_itself_changes_no_decision(call in words(), value in ".{0,6}") {
            prop_assume!(call.first().is_some_and(|sub| !sub.to_string_lossy().starts_with('-')));
            let config = config("");
            let expected = saves(&config, &call);
            for before in [
                &["-C", &value][..],
                &["-c", &value, "--no-pager"],
                &["--git-dir", "reset"],
                &["--git-dir=x", "-p"],
            ] {
                let call = [args(before), call.clone()].concat();
                prop_assert_eq!(saves(&config, &call), expected);
            }
        }

        #[test]
        fn a_last_rule_only_adds_and_a_last_exception_only_takes(
            call in words(),
            rule in prop::collection::vec(word(), 1..4),
        ) {
            let rule = rule.join(" ");
            let read = |line: &str| {
                let text = format!("commands = [{}]", quoted(line));
                Config::parse(None, &text, Path::new("/h/u")).ok()
            };
            let before = saves(&config(""), &call);
            if let Some(config) = read(rule.trim_start_matches('!')) {
                prop_assert!(saves(&config, &call) || !before);
            }
            if let Some(config) = read(&format!("!{}", rule.trim_start_matches('!'))) {
                prop_assert!(!saves(&config, &call) || before);
            }
        }

        #[test]
        fn an_escaped_line_names_its_folder_and_no_neighbor(
            name in "[^/\\x00\\x7f]{1,12}",
            other in "[^/\\x00\\x7f]{1,12}",
            below_home in any::<bool>(),
        ) {
            prop_assume!(name != "." && name != ".." && other != "." && other != "..");
            let home = Path::new("/h/u");
            let above = if below_home { home } else { Path::new("/srv") };
            let line = line_for(&above.join(&name), Some(home)).unwrap();
            let config = config(&format!("folders = [{}]", quoted(&line)));
            prop_assert!(config.folder(&above.join(&name)).is_some());
            prop_assert!(config.folder(&above.join(&name).join("sub")).is_some());
            prop_assert_eq!(config.folder(&above.join(&other)).is_some(), name == other);
        }
    }

    #[test]
    fn each_built_in_rule_adds_a_save() {
        let rules = built_in();
        for rule in &rules {
            assert!(rule.value.adds());
            let call: Vec<OsString> = rule.value.value.split(' ').map(OsString::from).collect();
            assert!(deciding(&rules, &Call::parse(&call).unwrap()).is_some());
        }
    }
}
