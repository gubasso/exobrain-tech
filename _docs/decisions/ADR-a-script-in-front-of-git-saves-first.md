# A script in front of git saves first

## Context and Problem Statement

`exobrain git-save create` protects work only where the caller runs it. A person or a program that forgets it loses the work. In a trial with git 2.56.1, git ran no hook before `reset --hard`, `restore`, or `checkout` changed the files, and none at all for `clean`.

## Considered Options

- `a script with the name git, first on the PATH, for chosen folders` — chosen.
- `git hooks` — rejected: git runs none before the commands that lose the most.
- `git aliases` — rejected: an alias cannot replace a built-in command.
- `the same script for the whole host` — rejected: tools clone into their caches, and each such repository gets a second copy that nothing deletes.

## Decision Outcome

Chosen option: `a script with the name git, first on the PATH, for chosen folders` — it reaches each caller that starts `git` by name, and needs no knowledge of the caller.

- `run` replaces itself with git, so the terminal, the signals, and the exit code need no code.
- A failed save stops the command, because a command that runs without its save loses the work.

Enforced by `automatic-save:run-saves-first`, `automatic-save:run-becomes-git`, and `automatic-save:a-failed-save-stops-the-command`.

## Consequences

- Good: nobody has to remember a save.
- Bad: each git command starts one more program.
- Bad: a git library, a full path, or another `git` in front passes around the script.
- Bad: each project below a chosen folder gets a second copy of its history.

## Status

Accepted
