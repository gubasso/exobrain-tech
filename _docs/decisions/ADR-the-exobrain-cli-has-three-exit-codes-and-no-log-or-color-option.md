# The exobrain CLI has three exit codes and no log or color option

## Context and Problem Statement

The library asks a command-line program for the exit codes of `sysexits`, a log file, and a `--color` option. It also asks a release archive for completions and a man page. `exobrain` has none of these, and the library requires a written reason.

## Considered Options

- `the exit codes 0, 1, and 2` — chosen.
- `the exit codes of sysexits` — rejected: no caller acts on them, and scripts already read 1 and 2.
- `no log file` — chosen.
- `a log file with rotation and levels` — deferred: revisit if a part of `exobrain` runs as a service.
- `no color option` — chosen.
- `--color with its environment variables` — deferred: revisit if a command colors its own output.
- `completions and man page in the release archive` — rejected: the shell installer places only the program.

## Decision Outcome

Chosen option: `three exit codes, no log file, and no color option` — the callers of `exobrain` need no more.

- Exit codes: 0 is a success, 1 a finding or a part left undone, and 2 an error. Only `hooks sync` exits 1 on each error. The callers are git hooks, `.envrc`, and shell lines. With `--json`, the `kind` of an error names the cause.
- Log file: each run is short, and stderr holds its errors. A log adds a file with private paths to rotate and delete.
- Color: the results and the errors of the commands are plain text. Only the argument parser styles its help and errors, on a terminal, and `NO_COLOR` turns that off.
- Release archive: `exobrain completion` and `exobrain man` print the same text that the Nix package installs.

Enforced by `git-save:exit-codes`, `cli:store-guard-exit-codes`, `cli:host-check-exit-codes`, `cli-program:an-error-with-json-is-one-object`, and `cli-program:completion-and-man-follow-the-commands`.

## Consequences

- Good: a caller learns three numbers, and no log stays on the host.
- Bad: a script needs `--json` to tell two errors apart.
- Bad: nobody can read later what an earlier run printed.

## Status

Accepted
