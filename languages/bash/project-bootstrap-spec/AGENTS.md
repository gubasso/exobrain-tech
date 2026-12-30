---
digest-of: languages/bash/project-bootstrap-spec
last-synced: 2026-12-30
token-estimate: 850
---

# AGENTS

## Scope

Bash binding of the general `programming/project-bootstrap/` shelf: the once-per-project Bash setup that takes an empty repo to a scaffolded, strict-mode, gated script project ready for feature work. It **overlays** the general spine (repo, license, governance, dev env, CI, security) and never restates it; it owns only the Bash ecosystem choices (script layout, strict mode, the shfmt/shellcheck/bats gates) and the CLI implementation-kind ordering. Distribution is out of scope.

## Key Points

- **No scaffolder:** unlike compiled languages there is no `cargo new`; a Bash project is a directory of scripts created by hand. Bootstrap owns the _ordering_ (get a runnable, lintable script first); `../cli-spec/` owns the detailed _how_.
- **Layout:** `bin/<name>` is a thin executable shim on `PATH` that sources the library and calls `main "$@"`; `lib/` holds the real logic split into sourced files (loader, core, one function per file); `tests/` holds `bats` files. A single-file utility can be just the shim, but still uses setup, helpers, `main()`, and final `main "$@"` unless it is a truly trivial one-liner.
- **Shebang:** prefer `#!/usr/bin/env bash` over `#!/bin/bash` so the script uses the `bash` on `PATH` (the Nix devShell's), not a stale system Bash (macOS ships 3.2).
- **Strict mode:** every script starts with `set -euo pipefail` plus guarded `shopt -s inherit_errexit`; do not set `IFS` globally. `-e` exits on unhandled non-zero, `-u` errors on unset vars, and `-o pipefail` fails if any pipeline stage fails.
- **ShellCheck-driven structure:** keep sourced files discoverable (`# shellcheck source=lib/core.sh` above dynamic `source` lines), prefer functions over top-level code; treating warnings as errors from the first commit shapes the layout.
- **Toolchain via Nix:** no compiler to pin, but pin the _tools_ — add `bash`, `shfmt`, `shellcheck`, `bats` to the per-project Nix devShell so local and CI share versions (`nix/02-per-project-devshell`). The devShell also holds the bats backend (GNU parallel or rush) when the suite runs with `--jobs`, and `rust-parallel` when a script calls it.
- **Quality gates:** `shfmt` formats (`shfmt -d -i 2 -ci -sr .`, `-d` diffs and exits non-zero); `shellcheck` lints, non-negotiable (`shellcheck -S style ...`), warnings as errors, silence only with inline `# shellcheck disable=SCxxxx` plus a why-comment. ShellCheck is _also_ the security gate (flags injection-prone patterns: unquoted expansion, `eval` on input, word-splitting). `bats-core` tests, each in the file of its spec or of its command, hermetic (no network, `mktemp` temp dirs).
- **Gate wiring:** wire `shfmt -d`, `shellcheck`, `bats` into pre-commit and expose the same three as task-runner recipes (`fmt`, `lint`, `test`) so CI and local run one command each.
- **CLI kind (bootstrap-time ordering):** layout (`bin/<name>` shim → `lib/loader.sh` → `lib/core.sh` → `main "$@"`, one function per file) → arg parsing via the `getopts` builtin (portable, no dependency; long options via a hand-rolled `case` loop) → subcommands (dispatch first non-flag arg via `case`, each with its own `getopts`) → `usage()` on `-h`/no-args/parse-errors (to stderr, non-zero) → config precedence (file + env + flag) using XDG paths.
- Place, cost, and kind of each test, linter, or other check: `../../../programming/testing/check-classification.md`.

## Maintenance Notes

- General spine: `../../../programming/project-bootstrap/`. Detailed Bash CLI structure: `../cli-spec/`.
- `library-project.md` (a sourced function library) is a declared followup kind; add it when it lands.
- Re-verify the default-tool flags (`shfmt`, `shellcheck -S style`, `bats-core`) against upstream on a cadence when regenerating.
- No conflicts among the current source files.
