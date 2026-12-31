# git-save has one user file and one config command

## Context and Problem Statement

The automatic save of `exobrain git-save` needs a choice of folders and commands. That gives `exobrain` its first configuration file, which is the condition that [ADR-the-exobrain-cli-has-no-configuration-commands](./ADR-the-exobrain-cli-has-no-configuration-commands.md) set. A reader must see which rules are in use and where each one comes from.

## Considered Options

- `one user file, and one bare config command under git-save` — chosen.
- `settings in the git configuration` — rejected: a repository can hold its own, so a clone can switch a save off.
- `the full set of config commands` — rejected: the file has two lists, and one command shows both.
- `exobrain config for the whole program` — deferred: revisit if a second verb gets a configuration file.

## Decision Outcome

Chosen option: `one user file, and one bare config command under git-save` — the library asks for exactly this where a program has one file and few settings.

- Both lists follow the form of a `.gitignore`, so the file has one rule to learn.
- `config` and `run` share one loader, so they cannot disagree.
- `setup` writes the file only where none exists, after a yes. The user or another program owns it from then on.

The other settings of `exobrain` stay variables, and `exobrain doctor` still reports `EXOBRAIN_TECH`.

Enforced by `automatic-save:one-user-file-holds-the-configuration`, `automatic-save:config-shows-what-is-in-use`, and `cli-configuration:commands-follow-the-library`.

## Consequences

- Good: one command answers whether a save will run here, and why.
- Good: a program that deploys a host can write the file, because `exobrain` only reads it.
- Bad: a project cannot carry its own rules for each person who clones it.

## Status

Superseded by [ADR-exobrain-has-one-config-command-at-the-top-level](./ADR-exobrain-has-one-config-command-at-the-top-level.md).
