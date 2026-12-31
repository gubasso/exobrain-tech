# CLI Program Specification

## Purpose

These rules govern what every verb of the `exobrain` binary has in common, and the commands about the program itself. `SPEC-cli.md` owns the verbs, their exit codes, and the output of a success.

## Requirements

### `cli-program:an-error-with-json-is-one-object` — An error with --json is one object on stderr

When a call holds `--json` and ends with an error, the binary MUST print the error as one JSON object on stderr, print nothing on stdout, and exit 2.

This also covers a call that the argument parser refuses, and a command that has no `--json`. The binary finds `--json` in the raw arguments, before a `--`. Without `--json`, an error is text. An error of one project under `prune --all` is a part of the result, and `SPEC-save-prune.md` owns it.

The object holds these keys, and the last three are `null` where they are not known:

- `schema_version`, which is 1
- `kind`, the stable name of the cause
- `message`, which says what failed
- `where`, which names the place
- `why`, which gives the cause
- `next_step`, which says what the caller can do

A `kind` never changes its meaning. The kinds are these:

| Kind             | Meaning                                                      |
| ---------------- | ------------------------------------------------------------ |
| `BadUsage`       | The call has a wrong option or argument                      |
| `NotARepository` | The folder is in no worktree of a git repository             |
| `NoMainCheckout` | The main checkout cannot be found                            |
| `NoSuchSave`     | No save has the id                                           |
| `NotInSave`      | The save does not hold the named part                        |
| `StateFolder`    | The folder of the saves, or a file for the work, has a fault |
| `ConfigInvalid`  | The user file or a variable of `exobrain` has an error       |
| `GitFailed`      | A git command failed, or git did not run                     |
| `NixFailed`      | A nix command failed, or nix did not run                     |
| `IoFailed`       | Another file or folder cannot be read or written             |

#### Scenario: A script gives a wrong category to the doctor

- GIVEN a script that reads the errors of `exobrain` as JSON
- WHEN it runs `exobrain doctor nope --json`
- THEN stderr parses as one object with the kind `BadUsage`, stdout is empty, and the exit code is 2

Verify: `cargo nextest run -E 'test(cli_program_an_error_with_json_is_one_object)'`

### `cli-program:the-version-names-the-commit` — The version names the commit of the build

`exobrain --version` MUST print `exobrain <version> (<commit> <date>)` where the build knows its commit, and `exobrain <version>` where it does not.

`<commit>` is the first 7 digits of the commit, and `<date>` is the day of the commit in UTC, such as `2026-12-30`. So two builds of one commit print the same line. The version is always the second word, because other programs read it there.

The build takes both values from the first of these sources that has them:

1. git, only where the top folder of the repository is the folder of this project. A copy of the source inside another repository never names the commit of that one.
2. The variables `EXOBRAIN_BUILD_COMMIT` and `EXOBRAIN_BUILD_DATE`, for a build whose source has no `.git`, such as the Nix build.

A changed file that no commit holds does not show in the line. A Nix build of such a tree has no commit, so it prints only the version.

#### Scenario: A distribution builds from an unpacked archive

- GIVEN the source of exobrain in a folder of a packaging repository, with none of the two variables
- WHEN the build ends and a user runs `exobrain --version`
- THEN the line holds the version alone, and not the commit of the packaging repository

Verify: `cargo nextest run -E 'test(cli_program_the_version_names_the_commit)'`

### `cli-program:completion-and-man-follow-the-commands` — The completions and the man page follow the commands

`exobrain completion <bash|zsh|fish>` MUST print the completion script of that shell, and `exobrain man` MUST print one man page that names every command. Both come from the definition of the command line at run time, so they hold each command and each option of the binary that prints them.

The man page is roff text. It lists each command with its words, such as `exobrain git-save create`, and with one line about it. The help page of the command holds the rest. Both commands print their text as it stands, with no `--json`, and change nothing.

The Nix package installs the three scripts and the page. A release archive holds none of them, because the shell installer places only the program, and the two commands print the same text.

#### Scenario: A user of the release archive wants completions

- GIVEN an exobrain that the shell installer placed, and a bash with no completion for it
- WHEN the user runs `source <(exobrain completion bash)`
- THEN bash completes `exobrain git-save cr` to `create`

Verify: `cargo nextest run -E 'test(cli_program_completion_and_man_follow_the_commands)'` and `nix build .#checks.x86_64-linux.shells`

### `cli-program:each-help-page-has-an-example` — Each help page has an example

The page that `--help` prints for `exobrain`, for each group of commands, and for each command MUST hold a part `Example:` with at least one line to copy.

The binary accepts each call of `exobrain` in these lines, and the page of a command shows a call of that command. An example can change files, such as `exobrain skill install --scope host`, so the test gives each call to the parser of the command line and starts none.

#### Scenario: A change adds a command

- GIVEN a change that adds a command with no example
- WHEN the test suite reads the help page of every command
- THEN the test fails and names the command

Verify: `cargo nextest run -E 'test(cli_program_each_help_page_has_an_example)'`
