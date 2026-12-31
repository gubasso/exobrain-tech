//! `host-requirements.toml`: where it is, and its typed parse.
//!
//! The parse is the validation of the format. It rejects an unknown key,
//! an unknown `schema`, a tool name that is not a plain command name, a
//! `version` comparator with no operator, and a requirement that Cargo's
//! grammar does not accept. It collects every problem before it fails, so
//! one run names them all.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use semver::VersionReq;
use toml::{Table, Value};

/// The name of the file.
pub const FILE_NAME: &str = "host-requirements.toml";

/// The one schema this binary reads.
pub const SCHEMA: i64 = 1;

/// The argument that prints a version when a tool names none.
pub const DEFAULT_VERSION_CMD: &str = "--version";

/// The operators a comparator must start with.
const OPERATORS: [&str; 7] = [">=", "<=", ">", "<", "=", "~", "^"];

/// What the file requires of one tool's version.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Requirement {
    /// No `version`: only presence counts.
    Presence,
    /// `version = "*"`: the tool owns its version, and only presence counts.
    OwnedByTool,
    /// A requirement the checker matches.
    Matches {
        /// The text as the file writes it, for messages.
        text: String,
        /// The parsed requirement.
        req: VersionReq,
    },
}

/// One tool of the file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tool {
    /// The command name, looked up on `PATH`.
    pub name: String,
    /// What the version must match.
    pub requirement: Requirement,
    /// The argument that prints the version.
    pub version_cmd: String,
}

/// The parsed file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Manifest {
    /// Where the file is.
    pub path: PathBuf,
    /// Every tool, sorted by name.
    pub tools: BTreeMap<String, Tool>,
}

/// The first `host-requirements.toml` in `start` or in one of its parent
/// folders.
#[must_use]
pub fn find(start: &Path) -> Option<PathBuf> {
    start
        .ancestors()
        .map(|dir| dir.join(FILE_NAME))
        .find(|candidate| candidate.is_file())
}

/// Parse the text of the file at `path`.
///
/// The TOML syntax comes first, because a syntax error leaves nothing to
/// read. Then every root key, the schema, and each field of each tool is
/// judged on its own, so one run names every problem.
///
/// # Errors
///
/// Every problem of the file, one line each, each naming the file, the
/// tool where there is one, and the reason.
pub fn parse(path: &Path, text: &str) -> Result<Manifest, Vec<String>> {
    let shown = path.display();
    let root: Table =
        toml::from_str(text).map_err(|e| vec![format!("{shown}: {}", one_line(&e, text))])?;
    let mut problems = Vec::new();
    for key in root
        .keys()
        .filter(|k| !matches!(k.as_str(), "schema" | "tools"))
    {
        problems.push(format!(
            "{shown}: unknown key {}; expected `schema` or `tools`",
            quoted(key)
        ));
    }
    match root.get("schema") {
        None => problems.push(format!("{shown}: missing key `schema`")),
        Some(Value::Integer(SCHEMA)) => {}
        Some(Value::Integer(other)) => problems.push(format!(
            "{shown}: unknown schema {other}; this exobrain reads schema {SCHEMA}"
        )),
        Some(other) => problems.push(format!(
            "{shown}: `schema` is a {}, not an integer",
            other.type_str()
        )),
    }
    let mut tools = BTreeMap::new();
    match root.get("tools") {
        None => {}
        Some(Value::Table(table)) => {
            for (name, value) in table {
                match tool(name, value) {
                    Ok(tool) => {
                        tools.insert(name.clone(), tool);
                    }
                    Err(reasons) => problems.extend(
                        reasons
                            .into_iter()
                            .map(|reason| format!("{shown}: tool {}: {reason}", shown_name(name))),
                    ),
                }
            }
        }
        Some(other) => problems.push(format!(
            "{shown}: `tools` is a {}, not a table",
            other.type_str()
        )),
    }
    if problems.is_empty() {
        Ok(Manifest {
            path: path.to_path_buf(),
            tools,
        })
    } else {
        Err(problems)
    }
}

/// A value of the file in double quotes, with every control character
/// escaped, so it cannot break a line.
fn quoted(value: &str) -> String {
    format!("{value:?}")
}

/// A tool name as a message shows it: bare when it is a plain command
/// name, else quoted.
fn shown_name(name: &str) -> String {
    if plain_name(name) {
        name.to_string()
    } else {
        quoted(name)
    }
}

/// A plain command name: not empty, with no whitespace, no control
/// character, and no `/`.
fn plain_name(name: &str) -> bool {
    !name.is_empty()
        && !name
            .chars()
            .any(|c| c.is_whitespace() || c.is_control() || c == '/')
}

/// A TOML error on one line: its message, folded, then its line.
fn one_line(error: &toml::de::Error, text: &str) -> String {
    let message = error
        .message()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    let message = message.trim_end_matches('.');
    error.span().map_or_else(
        || message.to_string(),
        |span| {
            let line = text
                .get(..span.start)
                .map_or(0, |before| before.matches('\n').count())
                + 1;
            format!("line {line}: {message}")
        },
    )
}

/// A string field of a tool, or the reason it is not one.
fn string_field<'v>(table: &'v Table, key: &str) -> Result<Option<&'v str>, String> {
    match table.get(key) {
        None => Ok(None),
        Some(Value::String(text)) => Ok(Some(text)),
        Some(other) => Err(format!("`{key}` is a {}, not a string", other.type_str())),
    }
}

fn tool(name: &str, value: &Value) -> Result<Tool, Vec<String>> {
    let mut reasons = Vec::new();
    if !plain_name(name) {
        reasons.push(
            "the name is not a plain command name (no whitespace, control character, or /)"
                .to_string(),
        );
    }
    let Value::Table(table) = value else {
        reasons.push(format!("is a {}, not a table", value.type_str()));
        return Err(reasons);
    };
    for key in table
        .keys()
        .filter(|k| !matches!(k.as_str(), "version" | "version_cmd"))
    {
        reasons.push(format!(
            "unknown key {}; expected `version` or `version_cmd`",
            quoted(key)
        ));
    }
    let version_cmd = match string_field(table, "version_cmd") {
        Ok(Some("")) => {
            reasons.push("version_cmd is empty".to_string());
            String::new()
        }
        Ok(Some(cmd)) if cmd.chars().any(char::is_control) => {
            reasons.push(format!(
                "version_cmd {} holds a control character",
                quoted(cmd)
            ));
            String::new()
        }
        Ok(cmd) => cmd.unwrap_or(DEFAULT_VERSION_CMD).to_string(),
        Err(reason) => {
            reasons.push(reason);
            String::new()
        }
    };
    let requirement = match string_field(table, "version") {
        Ok(None) => Requirement::Presence,
        Ok(Some(text)) => requirement(text).unwrap_or_else(|reason| {
            reasons.push(reason);
            Requirement::Presence
        }),
        Err(reason) => {
            reasons.push(reason);
            Requirement::Presence
        }
    };
    if reasons.is_empty() {
        Ok(Tool {
            name: name.to_string(),
            requirement,
            version_cmd,
        })
    } else {
        Err(reasons)
    }
}

/// Parse a `version` value: `"*"` alone, or comparators that each start
/// with an explicit operator.
///
/// # Errors
///
/// The reason the value is not an accepted requirement.
pub fn requirement(text: &str) -> Result<Requirement, String> {
    if text.trim() == "*" {
        return Ok(Requirement::OwnedByTool);
    }
    for comparator in text.split(',').map(str::trim) {
        if comparator.is_empty() {
            return Err(format!("version {} has an empty comparator", quoted(text)));
        }
        if !OPERATORS.iter().any(|op| comparator.starts_with(op)) {
            return Err(format!(
                "version {}: comparator {} has no operator; {}",
                quoted(text),
                quoted(comparator),
                "write one of >=, >, <=, <, =, ~, ^, or the whole value \"*\""
            ));
        }
    }
    VersionReq::parse(text)
        .map(|req| Requirement::Matches {
            text: text.to_string(),
            req,
        })
        .map_err(|e| format!("version {} is not a Cargo requirement: {e}", quoted(text)))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, reason = "a test aborts on a broken fixture")]

    use std::path::Path;

    use proptest::prelude::*;

    use super::{OPERATORS, Requirement, parse, quoted, requirement};

    fn problems(text: &str) -> Vec<String> {
        parse(Path::new("host-requirements.toml"), text).unwrap_err()
    }

    #[test]
    fn validates_the_file_accepts_the_plan_example() {
        let text = "schema = 1\n[tools.git]\nversion = \">=2.36.0\"\n\
                    [tools.gh]\nversion = \">=2.57.0\"\n[tools.prek]\nversion = \"*\"\n";
        let manifest = parse(Path::new("host-requirements.toml"), text).unwrap();
        assert_eq!(manifest.tools.len(), 3);
        assert_eq!(manifest.tools["prek"].requirement, Requirement::OwnedByTool);
        assert_eq!(manifest.tools["git"].version_cmd, "--version");
    }

    #[test]
    fn validates_the_file_rejects_each_malformed_value() {
        assert!(requirement(">=0.5.7, <0.6").is_ok());
        assert!(requirement("~1.2").is_ok());
        assert!(requirement("2.57.0").unwrap_err().contains("no operator"));
        assert!(requirement("2.*").unwrap_err().contains("no operator"));
        assert!(requirement("2.x").unwrap_err().contains("no operator"));
        assert!(
            requirement(">=1.0, 2.0")
                .unwrap_err()
                .contains("\"2.0\" has no operator")
        );
        assert!(requirement(">=banana").unwrap_err().contains("not a Cargo"));
        assert!(requirement(">=1.0,").unwrap_err().contains("empty"));
    }

    #[test]
    fn validates_the_file_names_the_tool_and_collects_every_problem() {
        let got = problems(
            "schema = 2\n[tools.gh]\nversion = \"2.57.0\"\n[tools.git]\nflavor = \">=2\"\n",
        );
        assert_eq!(got.len(), 3, "{got:?}");
        assert!(got[0].contains("unknown schema 2"));
        assert!(got[1].contains("tool gh:") && got[1].contains("no operator"));
        assert!(got[2].contains("tool git:") && got[2].contains("flavor"));
    }

    #[test]
    fn validates_the_file_rejects_an_unknown_top_level_key() {
        let got = problems("schema = 1\nscope = \"global\"\n");
        assert!(got[0].contains("scope"), "{got:?}");
        assert!(problems("[tools.git]\n")[0].contains("schema"));
    }

    /// A comparator with an operator, and the version that it names.
    fn comparator() -> impl Strategy<Value = (String, semver::Version)> {
        let number = 0_u64..1_000;
        (
            prop::sample::select(OPERATORS.to_vec()),
            number.clone(),
            number.clone(),
            number,
        )
            .prop_map(|(operator, major, minor, patch)| {
                let version = semver::Version::new(major, minor, patch);
                (format!("{operator}{version}"), version)
            })
    }

    proptest! {
        #[test]
        fn each_problem_of_any_file_is_one_line(
            text in "(?s).*",
            name in ".{0,6}",
            value in ".{0,6}",
        ) {
            let (key, value) = (quoted(&name), quoted(&value));
            let tool = format!("schema = 1\n[tools.{key}]\nversion = {value}\n{key} = {value}\n");
            for text in [&text, &tool, &format!("{tool}{text}")] {
                let problems = parse(Path::new("h.toml"), text).err().unwrap_or_default();
                for problem in problems {
                    prop_assert!(!problem.contains(char::is_control), "{problem:?}");
                }
            }
        }

        #[test]
        fn a_requirement_matches_the_version_that_it_names(
            (text, version) in comparator(),
            spaces in " {0,2}",
        ) {
            let read = requirement(&format!("{spaces}{text}{spaces}")).unwrap();
            let Requirement::Matches { req, .. } = read else {
                return Err(TestCaseError::fail("no requirement"));
            };
            let excludes = text.starts_with(['>', '<']) && !text.contains('=');
            prop_assert_eq!(req.matches(&version), !excludes);
        }

        #[test]
        fn a_comparator_with_no_operator_fails(
            all in prop::collection::vec(comparator(), 0..3),
            bare in "[0-9]{1,3}(\\.[0-9*x]{1,3}){0,2}",
            at in any::<prop::sample::Index>(),
        ) {
            let mut all: Vec<String> = all.into_iter().map(|(text, _)| text).collect();
            all.insert(at.index(all.len() + 1), bare);
            prop_assert!(requirement(&all.join(", ")).unwrap_err().contains("no operator"));
        }
    }
}
