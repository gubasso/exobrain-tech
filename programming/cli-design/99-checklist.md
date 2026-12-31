# 99 — Checklist

One-page sanity check before declaring a CLI shippable. If a box is unchecked, fix it or explicitly waive it in an ADR. Don't ship with silent gaps.

## Architecture

- [ ] Facing category declared at design time: `human-facing` or `machine-facing`.
- [ ] `main` is ≤ 120 LOC: parses args, inits logging, builds `AppContext`, dispatches, maps errors to exit codes. Nothing else.
- [ ] Parse-shape (CLI structs) and runtime-shape (domain requests) are different types. Projection happens at the top of every handler.
- [ ] One `AppContext`, built once, passed by reference. No globals, no thread-locals.
- [ ] Every subcommand is its own file on both sides (`cli/<name>` + `commands/<name>`).
- [ ] The human-UX `ui/` boundary or machine-output boundary is real: no print statements outside it. A ready lint enforces it.
- [ ] `domain/` has zero I/O imports. `adapters/` is the only place that talks to the outside world.
- [ ] If a `lib.rs` (or public package surface) exists, it has a real second consumer. Otherwise, delete it.

→ Detail: [00 — Architecture](./00-architecture.md)

## Logging & output

- [ ] Human-facing tools default to human-UX: stdout is command results, the findings of a check included; stderr carries prompts, progress, warnings, and terse error messages.
- [ ] Human-facing tools default to polished, colorful terminal output; a general CLI offers `--color {auto,always,never}` unless a recorded product constraint forbids that spelling.
- [ ] Color is resolved once and follows the linked ladder, including active `FORCE_COLOR` winning over active `NO_COLOR` and empty values remaining inert.
- [ ] JSON, log, and non-terminal output contains no ANSI, cursor control, decorative glyphs, progress, prompts, or table layout.
- [ ] Human-UX progress/prompts auto-hide when stderr is not a TTY.
- [ ] Human-UX non-interactive mode: `--yes` for confirmations; auto-fail-vs-prompt when stdin is not a TTY.
- [ ] Machine-facing tools default to structured machine-output on stdout (JSON or best format).
- [ ] Human-facing tools expose machine-output via `--json` for commands whose output might be piped or scripted.
- [ ] `--json` is declared per command, not as a global `--format`/`-o`, so each command's output schema stays independent.
- [ ] Every JSON output is one object with an integer `schema_version`, errors on stderr included.
- [ ] Machine-output does not paginate by default; any too-large output documents `--limit`/`--page`/`--cursor`/`--offset` rules in `--help`.
- [ ] Machine-output is token-friendly where possible without compromising machine readability.
- [ ] Log-messages go to `$XDG_STATE_HOME/<app>/<app>.log` by default. File rotation configured.
- [ ] Terminal mirror of log-messages is opt-in (`--log-stderr` or documented verbosity policy).
- [ ] Log records are single-line, structured (`key=value` or JSON), no ANSI.
- [ ] Log levels include at least `info`, `warn`, `error`, and `debug`.
- [ ] Log schema has stable field names (`ts`, `level`, `target`, `op`, `status`, `dur_ms`, `err.kind`).

→ Detail: [01 — Logging & Output](./01-logging-and-output.md)

## Error messages

- [ ] Each error has a stable `err.kind` identifier.
- [ ] Every variant maps to a specific BSD sysexits exit code. No catch-all `1`.
- [ ] The exit-code matrix is unit-tested.
- [ ] User-facing errors include `what`, `where`, `why`, and a `hint` (when one is known).
- [ ] Error chains are printed at terse depth by default, full depth at `-v` and in log-messages.
- [ ] Lower-layer errors don't leak into higher-layer types as opaque "unknown" wrappers. Wrap with cause links.
- [ ] No `panic`/`unwrap`/`expect`/bare exceptions outside `main`, tests, build scripts, and once-init blocks.

→ Detail: [02 — Error Messages](./02-error-messages.md)

## Configuration

- [ ] Precedence is `CLI > env > project file > user file > defaults`. The same rule applies to every key.
- [ ] User config lives under `$XDG_CONFIG_HOME/<app>/`.
- [ ] Loader tracks per-key source provenance, so errors say which file and line.
- [ ] Unknown keys at the file layer fail loudly (or a documented `--config-strict` toggle controls this).
- [ ] Env vars use `<APP>_*` prefix; nested keys use `__` separator.
- [ ] Log level reuses the ecosystem env var (`RUST_LOG` / `PYTHONLOGLEVEL`), not an app-specific one.
- [ ] `config list` and `config get` show each value in use with its level and origin, or a small CLI carries the shorter form that fits it.
- [ ] `config options` lists the settings, and `doctor config` checks them.
- [ ] No command prints a secret.

→ Detail: [03 — Config Precedence](./03-config-precedence.md) and [14 — Configuration inspection](./14-config-inspection.md)

## Coding style

- [ ] Parse, don't validate: strings → precise types at every boundary.
- [ ] Newtypes for every domain primitive (IDs, paths, names, durations, byte sizes).
- [ ] Composition over inheritance. Static dispatch by default; dynamic only with justification.
- [ ] Constructor placement: pure assembly belongs on the produced type, not as a free function in `services/`.
- [ ] Files ≤ ~400 LOC without the unit tests. A larger file is a signal to look at it, and no check blocks on it.
- [ ] Comments say why, not what. Link to ADRs / issues by stable identifier.
- [ ] Module headers state purpose and non-purpose ("what it is, what it isn't").
- [ ] Strict lints enabled at the project level; per-line `allow` only with a justifying comment.

→ Detail: [04 — Coding Style](./04-coding-style-rust-zig.md)

## Designing for LLM coding agents

- [ ] `--help` is documentation. Every flag and subcommand has descriptive help text.
- [ ] `help` / usage output lets an agent discover commands, flags, defaults, and examples.
- [ ] Machine-output is default for machine-facing tools; human-facing tools expose a per-command `--json`.
- [ ] Output is deterministic for the same input. No timestamps in default output (unless that's the point).
- [ ] A `doctor` subcommand (or equivalent) exists and emits a structured health report.
- [ ] An `init` subcommand (or equivalent) handles setup/scaffold/bootstrap and reuses `doctor` checks as the source of truth.
- [ ] Bash completion is shipped.
- [ ] Man pages are shipped and available through a subcommand.
- [ ] Error messages include a stable `err.kind` an agent can pattern-match on.
- [ ] The log-message format is documented in the README so an agent can reason about it.

→ Detail: [05 — Designing for LLM Agents](./05-designing-for-llm-agents.md)

The skill, its distribution, and the evals over it are checked in [agent-integration](../agent-integration/README.md): the package and its frontmatter in [Skills](../agent-integration/skills.md), the install roots in [Skill distribution](../agent-integration/skill-distribution.md), the eval suite in [Evaluations](../agent-integration/evaluations.md), and what the project's instruction file carries in [Instruction files](../agent-integration/instruction-files.md).

## Preflight & health checks

- [ ] `doctor` aggregates all environment prerequisites (not one path); `doctor <category>` runs one category; every form supports `--json`.
- [ ] Every check has a stable ID and is classified hard (blocks) or soft (warn + fallback).
- [ ] Each subcommand runs its hard-prerequisite subset at entry and fails fast before any side effect.
- [ ] The diagnostic commands (`status`, `version`, `help`, `doctor`) do not gate.
- [ ] A command that reads a landed target, a list or view command included, takes its gate class from [A version gate on every command](../agent-integration/a-version-gate-on-every-command.md#every-invocation-carries-one-class).
- [ ] Guards, `doctor`, and `init` share one probe set; refusals carry a stable exit code + remediation.

→ Detail: [06 — Preflight & Health Checks](./06-preflight-and-health-checks.md)

## Naming & docs

- [ ] Visibility defaults to the least public modifier that works. No blanket `pub mod` across the codebase.
- [ ] Verb/noun naming follows the table in [08](./08-naming-and-docs.md): `<Verb>Args`, `<Verb>Request`, `<Layer>Error`.
- [ ] Every subcommand and flag discriminates: no namespace verb with a single child, no global flag on verbs that never read it.
- [ ] Read-only subcommands are named for the question they answer: `view` renders content, `status` reports live state, `list` enumerates. No `show`, which straddles the first two. Split only where a caller would want one part without the others.
- [ ] Every public and crate-public item has a doc comment.
- [ ] Doc comments on CLI flag fields are written for the user; they become `--help` text.
- [ ] Crate root has a module map linking to the architecture spec.
- [ ] No `Manager` / `Helper` / `Utils` / `Handler` / `Wrapper` suffix soup.

→ Detail: [08 — Naming & Documentation](./08-naming-and-docs.md)

## Testing

- [ ] Every command has a test: an acceptance test in the file of its spec, or another test in `cmd_<name>`. No test stands in both.
- [ ] Every test runs in an isolated tempdir with a cleared environment (`env_clear` + curated env).
- [ ] Newtype constructors and parse-shape → runtime-shape projections are unit-tested.
- [ ] Exit-code matrix is locked down by tests.
- [ ] An acceptance test proves each output that a spec promises.
- [ ] A snapshot covers only a large output that must stay the same and that an acceptance test cannot check well.
- [ ] No tests share state, no tests share temp dirs, no tests modify global env or cwd.
- [ ] Test runner is the parallel-default option for the language (`nextest` / `pytest -n auto` / `go test -parallel`).
- [ ] Unit tests run in pre-commit (parallel, fast).
- [ ] Integration tests run in pre-push (parallel, single-digit seconds total).
- [ ] E2E tests run at pre-push, or in CI only as a listed exception that needs what only CI has.
- [ ] Coverage is judged by risk and impact, not by chasing a line-count number.
- [ ] Property-based tests cover parsers, codecs, and state machines (`proptest` / `hypothesis` / `fast-check`).
- [ ] Mutation score (≥ 60% on critical modules) tracked nightly, even if not gated (`cargo-mutants` / `mutmut` / `stryker`).
- [ ] LLM-generated tests reviewed against the third-party-API heuristics in [09 § Detecting "testing the third-party library"](09-testing-and-quality/testing-strategy.md#detecting-testing-the-third-party-library).
- [ ] Every test survives the "import-removal test": deleting a third-party import would break the test (proving it tests the boundary, not the library).

→ Detail: [09 — Testing Strategy](09-testing-and-quality/testing-strategy.md) → Tooling: [09a — Testing Tools](09-testing-and-quality/testing-tools.md)

## Regression safeguards

- [ ] Property-based tests cover parsers, codecs, newtypes, and state machines (`proptest` / `hypothesis` / `fast-check`).
- [ ] Mutation score (>= 60%) tracked on critical modules; nightly CI (`cargo-mutants` / `mutmut` / `stryker`).
- [ ] Complexity thresholds enforced at pre-push: cognitive complexity <= 25, function length <= 100 LOC, NARGS <= 7.
- [ ] Restriction lints enabled: `todo`, `dbg_macro`, `unwrap_used`, `panic`, `unimplemented`.
- [ ] Unused dependency detection at each push (`cargo-machete`) or in pre-commit (`deptry` / `depcheck`).
- [ ] Binary size baseline tracked; a pre-push check flags growth > 5%.
- [ ] Snapshot updates require explicit review; never auto-updated in CI.
- [ ] Architectural boundary rules enforced via grep-based lints (domain must not import adapters).
- [ ] TDD-for-agents workflow documented in CLAUDE.md / AGENTS.md: write tests first, agent implements, human reviews.
- [ ] Where an agent skill does harm when it fails and daily use does not show it, an eval harness exists (10+ samples per prompt, tracked over time).

→ Detail: [Regression safeguards](09-testing-and-quality/regression-safeguards.md) → Tooling: [Code quality tools](09-testing-and-quality/code-quality-tools.md)

## CI / shipping

- [ ] Format-check, lint, test all gate the PR.
- [ ] Toolchain version is pinned (`rust-toolchain.toml`, `.python-version`, `go.mod`).
- [ ] Dependency lock file committed for binaries.
- [ ] Dependencies are added/updated only via the package manager's resolve-and-lock command (`cargo add` / `uv add` / `go get`), never by hand-editing pinned versions.
- [ ] Reproducible builds in CI (cached, deterministic).
- [ ] Smoke test on every supported OS.
- [ ] Release artifacts include shell completions and a man page (if applicable).
- [ ] `--version` includes the git SHA and build date.

## Install, update, and uninstall (if the program creates files outside its package)

- [ ] One list in `$XDG_STATE_HOME/<name>/created-files` names every created file with its checksum, and no file that the user is meant to write in.
- [ ] `<name> uninstall --yes` stops the services and deletes the created files.
- [ ] The uninstall script comes from the template, and only its `name=` line differs. `just uninstall` calls it.
- [ ] A service restarts after an update through a path unit and a oneshot unit, never through polling. The path unit has no start limit of its own, and `<name> service restart` runs `reset-failed` for all three units first.

→ Detail: [15 — Install, update, and uninstall](./15-install-update-uninstall.md)

## CLI wrapper specifics (if applicable)

If the CLI wraps another binary (orchestrates a subprocess), additionally:

- [ ] Typed command builder; no stringly-typed args ever.
- [ ] Args are unit-testable as snapshots before any subprocess runs.
- [ ] Signal forwarding (SIGINT, SIGTERM) to the child.
- [ ] Exit-code passthrough where the wrapper has nothing to add.
- [ ] `--` sentinel handled correctly: passes-through verbatim to the child.

→ Detail: [07 — CLI Wrapper Design](07-cli-wrapper-design/)

## See also

- [README](./README.md): index of every chapter.
- Language-specific specs: [rust](../../languages/rust/cli-spec/) · [python](../../languages/python/cli-spec/) · [bash](../../languages/bash/cli-spec/).
