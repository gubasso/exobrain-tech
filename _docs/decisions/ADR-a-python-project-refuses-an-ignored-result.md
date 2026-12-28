# A Python project refuses an ignored Result

## Context and Problem Statement

A fallible function returns `Result`, and no check reported a call that ignores one, so the failure disappears.

In a trial on 2026-12-28 with Python 3.15.2 and returns 0.31.0, a program ignores two results, one a `Failure`, and exits 0. mypy 2.5.0 strict, ruff 0.17.8 `ALL`, and pyright 1.1.415 strict report nothing. pyright `reportUnusedCallResult` reports both calls.

## Considered Options

- `reportUnusedCallResult in Result projects` — chosen.
- `correct the pages only` — rejected: the gap stays open.
- `the rule in every project` — rejected: in two projects without `Result`, 275 reports hid no failure.
- `a filter for reports of a Result` — deferred: revisit if authors write `_ =` before a `Result` from habit.
- `exceptions throughout` — rejected: mypy cannot prove that a caller handles one.

Libraries, on 2026-12-28. The rule works with the first three:

- `returns 0.31.0` — chosen: 4399 stars, 1.3 million monthly downloads, several contributors. Type checkers report a `match` without `outcome()`.
- `Expression 7.0.0` — deferred: revisit after stable months. No helper, but two breaking versions since 2026-11-12.
- `an own union` — rejected: the project owns every helper.
- `safe-result` — rejected: no release since 2025-04-07.
- `rustedpy/result` — rejected: archived.

## Decision Outcome

Chosen option: `reportUnusedCallResult in Result projects` — in 2972 lines it cost 17 edits and found the one ignored `Result`.

Still binding from the superseded record:

- mypy strict with the extra codes, both plugins, and ruff `ALL`.
- pydantic at the boundary, frozen dataclasses inside, `NewType` units, `StrEnum` sets.
- `@safe` only in an adapter, and a `match` through `outcome()`.
- `main` as the one exit boundary, with sysexits codes.
- mypy from the project venv when its plugins need the `uv.lock` versions.

## Consequences

- Good: a bare call that ignores a `Result` fails.
- Bad: no check refuses `_ = push()`.
- Bad: a library can raise an error that no type shows. An adapter turns it into a `Result`, and no check proves that every call has one.

## Status

Accepted
