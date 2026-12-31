# CLI Configuration Specification

## Purpose

These rules govern how the `exobrain` binary shows its own configuration to a person or an agent. They cover the settings of the binary itself. The input files of a verb, such as `host-requirements.toml` and `.pre-commit-config.yaml`, describe a project and are no configuration of the binary. `SPEC-cli.md` owns the verbs of the binary and their output, and `SPEC-doctor.md` owns what `exobrain doctor` reports.

## Requirements

### `cli-configuration:commands-follow-the-library` — Configuration commands follow the library

When the `exobrain` binary gains its first configuration file, or its first setting that two levels above the built-in default can set, the author MUST add in the same change the commands that [Configuration inspection](../../programming/cli-design/14-config-inspection.md) names for a configuration of that size.

The levels above the built-in default are the user file, the project file, the environment, and the flags. A setting with a default and one variable has one such level.

#### Scenario: A variable gains a flag

- GIVEN the variable `EXOBRAIN_TARGET_LIMIT`, which overrides a built-in default
- WHEN a change adds a flag that sets the same limit
- THEN two levels above the default set it, and the same change adds the configuration commands

Verify: reviewer confirms that a change which adds a configuration file, or a second level above the default to a setting, also adds the commands

### `cli-configuration:config-shows-what-is-in-use` — config shows what is in use

`exobrain config` MUST print each value that `run` and `prune` of `exobrain git-save` use in the current project, with its level and its origin, from the loader of `run`. It MUST print the value of each variable below in the same way, from the reader that the program itself calls.

Each value is one line with tabs between the level, the origin, and `key=value`, by [Configuration inspection](../../programming/cli-design/14-config-inspection.md). The variables come first, in the order of this table:

| Variable                | Value                                                 | Default       |
| ----------------------- | ----------------------------------------------------- | ------------- |
| `EXOBRAIN_TECH`         | The checkout of exobrain-tech that `doctor` checks    | `<unset>`     |
| `EXOBRAIN_STORE_GUARD`  | `false` where the variable is `0`, else `true`        | `true`        |
| `EXOBRAIN_TARGET_LIMIT` | The size in bytes above which a build folder is large | `10000000000` |
| `EXOBRAIN_STORE_DIR`    | The folder of the Nix store                           | `/nix/store`  |
| `EXOBRAIN_NIX_BIN`      | The `nix` program                                     | `nix`         |

The level of a variable is `env`, with its name as the origin, or `default`. An empty variable counts as not set. The values of the user file `git-save.toml` follow, with the level `default`, `user`, or `project`. Their order is the order in which they apply. Of a value of `prune`, such as `prune.keep=10`, `config` prints only the one that counts. The last two lines are these:

- `automatic-save`, then `on` or `off`, then the line of `folders` that decides, or `-`
- `git`, then `script` or `direct`, then the path of the `git` that the `PATH` finds first

`--json` prints `schema_version`, `context`, `settings`, `automatic_save` with `on`, `value`, `origin`, and `line`, and `git` with `script` and `path`. `config` changes nothing. Outside a repository, it prints the values with no project. If the user file or `EXOBRAIN_TARGET_LIMIT` has an error, `config` prints no value and exits 2. The error names the line or the variable, and the next step.

#### Scenario: Another git stands in front

- GIVEN a project below a folder of `folders`, and a `PATH` with another `git` in front of the script
- WHEN a user runs `exobrain config`
- THEN the output says that the automatic save is on, and that `git` does not lead to the script

#### Scenario: A variable replaces a default

- GIVEN `EXOBRAIN_TARGET_LIMIT` with the value `100K`
- WHEN a user runs `exobrain config`
- THEN the output holds the level `env`, the origin `EXOBRAIN_TARGET_LIMIT`, and the value `100000`, and the daily guard uses that limit

Verify: `cargo nextest run -E 'test(cli_configuration_config_shows_what_is_in_use)'`

## Unenforced

No command decides this rule. A reviewer confirms it.

| Rule                                            | Reviewer confirms                                                                                                          |
| ----------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------- |
| `cli-configuration:commands-follow-the-library` | A change that adds a configuration file, or a second level above the default to a setting, adds the configuration commands |
