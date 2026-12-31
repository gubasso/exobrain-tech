# The exobrain CLI leaves out what its size does not need

## Context and Problem Statement

`programming/cli-design/99-checklist.md` lets a program leave a point open only with a written reason. `exobrain` leaves several open, besides those of [ADR-the-exobrain-cli-has-three-exit-codes-and-no-log-or-color-option](./ADR-the-exobrain-cli-has-three-exit-codes-and-no-log-or-color-option.md).

## Considered Options

- `leave these points open, each with its reason` — chosen.
- `build every point of the checklist` — rejected: it adds code and checks that no user of `exobrain` asks for.

## Decision Outcome

Chosen option: `leave these points open, each with its reason` — the program stays small, and its checks stay simple.

- `init`: `exobrain` works with no setup. The two parts that need one have `skill install` and `git-save setup`.
- The layers `domain` and `adapters`: most commands are one check that reads git, Nix, or files. Two more layers split each check over three files.
- `lib.rs`, which only the tests use: two test files call its modules directly. The project publishes the program and no library.
- Gates for the mutation score, the cognitive complexity, the binary size, and unused dependencies: checks stay simple and do not stand in the way of the work. Clippy already limits the lines and the arguments of a function.
- `--json` for `deny-scan`, `hooks check`, and `skill list`: each result is one line of text, and the exit code says whether a check found something.
- `-v` for the full chain of an error: each error already prints its whole cause.
- Full case folding in `deny-scan`: it compares lowercase forms, so the entry `Straße` does not match `STRASSE`. Full folding can need a new dependency. A list can hold both spellings.

A point opens again if a user or a program needs it.

## Consequences

- Good: a reader of the checklist finds each open point and its reason.
- Bad: no check finds a test that proves nothing, or a dependency that nothing uses.
- Bad: a deny list misses a spelling that only full case folding finds.

## Status

Accepted
