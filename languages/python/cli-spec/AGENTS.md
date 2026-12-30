---
digest-of: languages/python/cli-spec
last-synced: 2026-12-30
token-estimate: 500
---

# AGENTS

## Scope

Python-specific CLI conventions using Typer/Click and Pydantic. Covers stack defaults, subcommand layout, typed CLI patterns, layered errors, file-first logging, layered config, and validation callbacks.

## Key Points

- **Stack**: Typer (parsing), Pydantic v2 (validation), pydantic-settings (layered config), structlog/loguru (file-first logging), rich and questionary for human-facing UX only, pytest + syrupy (testing), ruff (lint+format).
- **Logging**: `structlog` JSON records default to `${XDG_STATE_HOME:-$HOME/.local/state}/<app>/<app>.log`; `mirror_stderr` is explicit opt-in and defaults false for machine-facing CLIs.
- **Subcommands**: One parse-shape file under `cli/<name>.py`, one runtime handler under `commands/<name>.py`; Typer params project into Pydantic request models before services run.
- **Parse-shape to runtime-shape**: Typer parameters map to Pydantic request models. Validation in `__post_init__`/validators, not handler bodies.
- **Error handling**: A new project returns `Result[T, E]` from `returns` inside the program, with `@safe` only in an adapter, and `main` maps a `Failure` to its BSD sysexits code, the one exit. Typed `AppError` subclasses carry stable `kind` and context, map explicitly to BSD sysexits, and are caught once at the Typer boundary for structured stderr output.
- **Config precedence**: Two patterns: (1) manual 5-layer loader with `lru_cache`, `platformdirs`, provenance dict; (2) `pydantic-settings` with `settings_customise_sources` for larger configs.
- **Provenance**: Errors must name the source layer (`user-file:/path`, `env:MYAPP_X`, `cli-flag:--x`).
- **Typed CLI options**: Path validation at parse time (`exists=True`, `resolve_path=True`), Pydantic `RootModel` for custom types, `callback=` for email/tag validation.
- **Key=value parsing**: `extract_cli_server_details` pattern for complex multi-field CLI entries.
- **Testing**: `pytest -n auto`, `typer.testing.CliRunner`. Every command has a test: an acceptance test in the file of its spec, or another test in `tests/test_cmd_<name>.py`.
- **Symbol visibility**: enforce the leading-underscore module-private convention with a custom stdlib-`ast` pre-commit checker — public iff referenced by another `src/` module (dev `tests/` excluded; tests may import `_name` internals). Custom checker owns Direction A (public name, no external ref → must be `_`); Ruff `PLC2701` (preview, isolated hook) owns Direction B (cross-module `_name` import). Auto-exempt union families, entry points, pytest fixtures/hooks; `# visibility: public` for dynamic cases. Resolve relative + module-qualified imports; rename with token-aware tooling.

## Maintenance Notes

- The `.py` file contains runnable examples, not documentation prose.
- Regenerate when Typer or Pydantic major versions change.
