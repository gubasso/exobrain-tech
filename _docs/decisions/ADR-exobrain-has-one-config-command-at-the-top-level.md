# exobrain has one config command at the top level

## Context and Problem Statement

`exobrain` has one configuration file, `git-save.toml`, and five variables of its own. `exobrain git-save config` shows only the file, and no command shows all the variables. A person who asks which value is in use needs one answer for the whole program.

This record replaces [ADR-git-save-has-one-user-file-and-one-config-command](./ADR-git-save-has-one-user-file-and-one-config-command.md) and keeps its decision on the user file.

## Considered Options

- `one bare exobrain config for the whole program` — chosen.
- `exobrain config beside exobrain git-save config` — rejected: two commands print the same values.
- `the old command as a hidden alias` — rejected: it keeps a second name for one command.
- `the full set of config commands` — deferred: revisit if a second configuration file comes.
- `a config category of doctor` — rejected: `config` already names each error with its next step.

## Decision Outcome

Chosen option: `one bare exobrain config for the whole program` — the library asks for one bare command where a program has one file and few settings.

- `exobrain git-save config` goes away. This is a breaking change.
- The program and `config` share each reader, so they cannot disagree.
- The key of a variable is its name, so a line with a default still shows what to set.
- One user file, `git-save.toml`, holds the rules of the automatic save and of the prune. `setup` writes it only where none exists, after a yes. The user or another program owns it from then on. No file inside a repository changes a rule.

Enforced by `cli-configuration:config-shows-what-is-in-use`, `cli-configuration:commands-follow-the-library`, and `automatic-save:one-user-file-holds-the-configuration`.

## Consequences

- Good: one command shows every setting of the program, and whether a save will run here.
- Bad: a script that calls the old command fails with exit code 2 until it changes the call.
- Bad: an error in one setting hides the values of the others.

## Status

Accepted
