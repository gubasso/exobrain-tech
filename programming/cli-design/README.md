# CLI Design — General Principles

Language-agnostic principles for designing command-line programs: architecture, logging, errors, config, coding style, agent-aware design, and wrapper patterns. Use this tree as the source of truth when bootstrapping a new CLI, and the language-specific `cli-spec/` directories for implementation details.

## How to use this tree

1. Read [00 — Architecture](./00-architecture.md) first. It defines the vocabulary the other chapters assume (parse-shape vs runtime-shape, `cli/` vs `commands/` vs `domain/`, etc.).
2. When a design question comes up, search the chapter that owns it.
3. Cross-link to the appropriate language-specific spec for code-level patterns.

## Index

| #  | Chapter                                                              | One-line hook                                                                                                                                 |
| -- | -------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------- |
| 0  | [Architecture](./00-architecture.md)                                 | Directory roles, parse-shape vs runtime-shape, one `AppContext` built once.                                                                   |
| 1  | [Logging & output](./01-logging-and-output.md)                       | Category-aware human-UX, machine-output, and log-messages (XDG state file, LLM-friendly).                                                     |
| 2  | [Error messages](./02-error-messages.md)                             | Expressive errors with stable `err.kind` keys, BSD sysexits, AI- and human-friendly.                                                          |
| 3  | [Config precedence](./03-config-precedence.md)                       | `CLI > env > project file > user file > defaults`. Source-tracking loaders.                                                                   |
| 4  | [Coding style (Rust/Zig flavor)](./04-coding-style-rust-zig.md)      | Explicit errors, parse-don't-validate, newtypes, composition over inheritance.                                                                |
| 5  | [Designing for LLM coding agents](./05-designing-for-llm-agents.md)  | The agent-facing delta: help as the source of truth, machine-readable output, output as a prompt, and when a protocol server earns its cost.  |
| 6  | [Preflight & health checks](./06-preflight-and-health-checks.md)     | Per-subcommand fail-fast preflight guards + a first-class `doctor` that aggregates every environment check; one probe set, three call sites.  |
| 7  | [CLI wrapper design](07-cli-wrapper-design/)                         | Wrapping/orchestrating _other_ CLI binaries: typed builders + POSIX process model.                                                            |
| 8  | [Naming & documentation](./08-naming-and-docs.md)                    | Visibility defaults, doc-comment strategy, "comment why, not what".                                                                           |
| 9  | [Testing & quality](09-testing-and-quality/)                         | Testing pyramid, per-language tooling, regression safeguards, code quality gates. Strategy, tools, AI-agent verification, complexity metrics. |
| 10 | [Reference projects](./10-reference-projects.md)                     | Organizational patterns from well-studied CLIs (language-agnostic takeaways).                                                                 |
| 11 | [XDG scaffolding & `init`](./11-xdg-scaffolding.md)                  | Scaffold a project and prepare dirs without ever writing to `$XDG_CONFIG_HOME`; `init` reuses the `doctor` probes.                            |
| 12 | [Config generation from types](./12-config-generation-from-types.md) | Generate annotated config examples + JSON Schema from the config types; freshness via pre-commit `--check`; copy-don't-scaffold.              |
| 13 | [Terminal output toolbox](./13-terminal-output-toolbox.md)           | What draws a chart, a board, or a graph in a terminal, what it costs, and where a shell needs no help.                                        |
| 14 | [Configuration inspection](./14-config-inspection.md)                | The commands that show each value in use, the level that set it, and the accepted values; when a small CLI needs one command or none.         |
| 15 | [Install, update, and uninstall](./15-install-update-uninstall.md)   | One list of created files, one uninstall script that also removes the program, and a path unit that restarts a service after an update.       |
| 99 | [Checklist](./99-checklist.md)                                       | One-page sanity check before shipping a CLI.                                                                                                  |

## Language-specific implementation

These chapters apply the general principles in a specific language. They assume you've read the matching general chapter.

- [`tech/languages/rust/cli-spec/`](../../languages/rust/cli-spec/) — clap, thiserror + anyhow, tracing, figment, assert_cmd + insta.
- [`tech/languages/python/cli-spec/`](../../languages/python/cli-spec/) — Typer, Pydantic, structlog/rich.
- [`tech/languages/bash/cli-spec/`](../../languages/bash/cli-spec/) — strict mode, lib/ + bin/ layout, shellcheck, bats.

## TL;DR (the irreducible defaults)

- **Declare the facing category and message types.** Use [human-facing or machine-facing](./00-architecture.md#facing-category--message-types); keep human-UX, machine-output, and log-messages distinct.
- **Default-log to `$XDG_STATE_HOME/<app>/<app>.log`** in structured `key=value` (or JSON), no ANSI. Terminal mirror is opt-in.
- **`CLI > env > project file > user file > defaults`** for every knob.
- **Typed errors with stable `err.kind` per variant.** BSD sysexits exit codes. Unit-test the matrix.
- **Parse, don't validate.** At every boundary (CLI, file, network), strings → precise types once.
- **One `AppContext`, built in `main`, passed by reference.** No globals.
- **`pub`/`pub(crate)`/private discipline.** Default to the least visibility that works.
- **`--help` is documentation.** Treat `--help` and `man` pages as part of the API.
- **`--json` for everything machine-readable.** LLM agents, CI scripts, and pipes will thank you.
- **Copy-don't-scaffold config.** Never write the user's config; generate an annotated example + JSON Schema from the config types and let the user copy it, with a pre-commit `--check` for drift.
- **Guard prerequisites up front, aggregate them in `doctor`.** One probe set, three call sites: `doctor` runs the whole catalog, each subcommand fail-fast-guards the subset it needs (refuse before any mutation), and setup verbs reuse the same checks. See [06](./06-preflight-and-health-checks.md).
