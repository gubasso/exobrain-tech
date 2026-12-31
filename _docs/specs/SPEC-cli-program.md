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
| `ConfigInvalid`  | The user file has an error                                   |
| `GitFailed`      | A git command failed, or git did not run                     |
| `NixFailed`      | A nix command failed, or nix did not run                     |
| `IoFailed`       | Another file or folder cannot be read or written             |

#### Scenario: A script gives a wrong category to the doctor

- GIVEN a script that reads the errors of `exobrain` as JSON
- WHEN it runs `exobrain doctor nope --json`
- THEN stderr parses as one object with the kind `BadUsage`, stdout is empty, and the exit code is 2

Verify: `cargo nextest run -E 'test(cli_program_an_error_with_json_is_one_object)'`
