# CLI Configuration Specification

## Purpose

This rule governs how the `exobrain` binary shows its own configuration to a person or an agent. It covers the settings of the binary itself. The input files of a verb, such as `host-requirements.toml` and `.pre-commit-config.yaml`, describe a project and are no configuration of the binary. `SPEC-cli.md` owns the verbs of the binary and their output, and `SPEC-doctor.md` owns what `exobrain doctor` reports.

## Requirements

### `cli-configuration:commands-follow-the-library` — Configuration commands follow the library

When the `exobrain` binary gains its first configuration file, or its first setting that two levels above the built-in default can set, the author MUST add in the same change the commands that [Configuration inspection](../../programming/cli-design/14-config-inspection.md) names for a configuration of that size.

The levels above the built-in default are the user file, the project file, the environment, and the flags. A setting with a default and one variable has one such level.

#### Scenario: A variable gains a flag

- GIVEN the variable `EXOBRAIN_TARGET_LIMIT`, which overrides a built-in default
- WHEN a change adds a flag that sets the same limit
- THEN two levels above the default set it, and the same change adds the configuration commands

Verify: reviewer confirms that a change which adds a configuration file, or a second level above the default to a setting, also adds the commands

## Unenforced

No command decides this rule. A reviewer confirms it.

| Rule                                            | Reviewer confirms                                                                                                          |
| ----------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------- |
| `cli-configuration:commands-follow-the-library` | A change that adds a configuration file, or a second level above the default to a setting, adds the configuration commands |
