# The exobrain CLI saves git work on request

## Context and Problem Statement

Some git commands destroy work that git cannot give back, such as `git restore .` on an uncommitted change. `git stash` covers no branch, and it goes with a deleted `.git`. A search on 2026-12-30 found no ready tool that saves files, stashes, branches, and each worktree outside the repository and restores them.

## Considered Options

- `a verb of the exobrain CLI that the caller runs` — chosen.
- `a program of its own` — rejected: it needs its own release and installation for one feature.
- `a ready tool` — rejected: each one that ran in the trial loses a stash entry, a branch, or the work of another worktree.
- `a program that reads each git command and decides when to save` — rejected: it must understand the text of every command, and a script or an alias passes it unseen.

## Decision Outcome

Chosen option: `a verb of the exobrain CLI that the caller runs` — the repository holds the conventions for safe git work, and `exobrain` is its public program with a release.

- The caller decides when to save. In a trial, a repeated save of 20,000 files took 34 to 49 ms, so a caller can save before each command that can lose work.
- A failed save is an error, so `exobrain git-save create && <command>` protects the work with no knowledge of the command.
- The code stands in a module of its own, so it can move to another program later.

Enforced by `git-save:create-saves-all-work`, `git-save:same-state-is-saved-once`, and `git-save:exit-codes`.

## Consequences

- Good: one command serves every git command, every script, and every person.
- Good: the feature shares the release and the output rules of the CLI.
- Bad: work is lost where the caller saves nothing first.
- Bad: each project needs a second copy of its history on the disk.

## Status

Accepted
