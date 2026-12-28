# A single Python script raises typed errors, and returns no Result

## Context and Problem Statement

A Python project returns `Result` from a fallible function. No page said whether that rule binds a single script, one file with a PEP 723 block and no `pyproject.toml`. A script called a function that returned a `Failure`, ignored it, ran its next step, and exited 0.

A trial on 2026-12-28 repeats this. `push()` returns `Failure("rejected")`, and `main` calls `push()` and then `deploy()`. The script prints `deploy runs` and exits 0. mypy strict with `unused-awaitable` and `explicit-any` reports nothing, with and without the plugin of `returns`. ruff with `ALL`, less five style rules, reports nothing. The versions are returns 0.31.0, mypy 2.5.0, ruff 0.17.8, Python 3.15.2, and uv 0.14.0.

## Considered Options

- `typed errors, and a typed outcome for a normal case` — chosen.
- `Result in each script` — rejected: an ignored `Failure` passes silently, and each script takes a package for it.
- `Result only in a script that already has packages` — rejected: two error forms for one kind of file, and the same silent failure.

## Decision Outcome

Chosen option: `typed errors, and a typed outcome for a normal case` — a raised error that nobody handles stops the script, and an ignored `Failure` does not.

- The operator chose this form for a single script only.
- A failed command raises a typed error. `main` catches it once and maps it to an exit code.
- A failure that is a normal case can return a union of frozen dataclasses. pyright `reportUnusedCallResult` refuses a bare call that ignores it, and mypy `exhaustive-match` refuses a `match` that misses a case.

`languages/python/single-script.md` states the rules and what each check misses.

## Consequences

- Good: a forgotten failure stops the script, with no added package.
- Bad: a script that becomes a project changes its error form.
- Bad: no check refuses `_ = push()`. A semgrep rule for it also reported correct calls, such as `_ = shutil.copy(...)`.

## Status

Accepted
