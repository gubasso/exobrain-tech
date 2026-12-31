# The exobrain CLI has three exit codes and no log or color option

## Context and Problem Statement

The library asks a human-facing program for the exit codes of `sysexits`, a log file, and a `--color` option. It also asks a release archive for completions and a man page. `exobrain` has none of these, and each gap needs a written reason.

## Considered Options

- `the exit codes 0, 1, and 2` — chosen.
- `the exit codes of sysexits` — rejected: no caller acts on them.
- `no log file` — chosen.
- `a log file with rotation and levels` — deferred: revisit if a part of `exobrain` runs as a service.
- `no color option` — chosen.
- `--color with its environment variables` — deferred: revisit if a command colors its own output.
- `completions and man page in the release archive` — rejected: the shell installer places only the program.

## Decision Outcome

Chosen option: `three exit codes, no log file, and no color option` — its callers need no more.

- Exit codes: 0 is a success, 1 a finding or a part left undone, and 2 an error. There are three exceptions. A `hooks sync` that fails exits 1. `git-save run` exits with the code of git once git starts, and with 2 on its own error. `uninstall` exits 3 if the program must stay, for its uninstall script. With `--json`, the `kind` of an error names the cause.
- Log file: each run is short, and stderr holds its errors. A log adds private paths to rotate and delete.
- Color: the commands print plain text. Only the argument parser styles its help and errors, on a terminal, and `NO_COLOR` turns that off.
- Release archive: `exobrain completion` and `exobrain man` print the same text that the Nix package installs.

Enforced by `git-save:exit-codes`, `cli:store-guard-exit-codes`, `cli:host-check-exit-codes`, `cli-program:an-error-with-json-is-one-object`, `uninstall:the-script-git-goes-first`, and `cli-program:completion-and-man-follow-the-commands`.

## Consequences

- Good: outside the three exceptions, a caller learns three numbers.
- Bad: a script needs `--json` to tell two errors apart.
- Bad: nobody can read what an earlier run printed.

## Status

Accepted
