# The exobrain CLI has no configuration commands

## Context and Problem Statement

The library states the commands with which a CLI shows its configuration, and exobrain ships from the same repository. A reader then expects `exobrain config`. The binary has no configuration file. Its settings are these variables:

| Variable                | Sets                                            | Without it             |
| ----------------------- | ----------------------------------------------- | ---------------------- |
| `EXOBRAIN_TECH`         | The checkout of exobrain-tech that skills read  | The skills read GitHub |
| `EXOBRAIN_STORE_GUARD`  | `0` turns off the daily guard                   | The guard runs         |
| `EXOBRAIN_TARGET_LIMIT` | The size of a build folder that gives a warning | 10 GB                  |
| `EXOBRAIN_STORE_DIR`    | The folder of the Nix store                     | `/nix/store`           |
| `EXOBRAIN_NIX_BIN`      | The `nix` program                               | `nix` on the `PATH`    |

## Considered Options

- `no configuration command until a condition holds` — chosen.
- `the full set of commands now` — rejected: no setting has two levels above its default, so no command can answer which level won.
- `one bare config command now` — rejected: it only looks complete, and the project must then test it and keep it working.

## Decision Outcome

Chosen option: `no configuration command until a condition holds` — `exobrain doctor` already reports `EXOBRAIN_TECH`, the one variable that a person asks about. It does not report every variable.

The condition is the first configuration file, or the first setting that two levels above the built-in default can set. The design that applies then is `programming/cli-design/14-config-inspection.md`.

Enforced by `cli-configuration:commands-follow-the-library`.

`exobrain doctor <category>` replaces `exobrain doctor --scope <category>` now, so the form that a later `doctor config` takes already exists.

## Consequences

- Good: the binary carries no command that repeats `doctor`.
- Bad: a person reads the value of the other variables from the shell.
- Bad: only a review notices that the condition holds.

## Status

Superseded by [ADR-git-save-has-one-user-file-and-one-config-command](./ADR-git-save-has-one-user-file-and-one-config-command.md).
