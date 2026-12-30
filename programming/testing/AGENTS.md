---
digest-of: programming/testing
last-synced: 2026-12-30
token-estimate: 600
---

# AGENTS

## Scope

Testing principles, anti-pattern catalog, per-language tool matrix, and output templates for the `test-review` skill. The directory also classifies linters, formatters, type checkers, and security scans, beside the tests.

## Key Points

### Place, Cost, and Kind of a Check

- Before you design a test suite, or add a test, a linter, or a Git hook, read `check-classification.md`. It says where each check runs, what it costs, and how to classify it.

### Fault Trial

- To prove that a test fails without its fix, follow `fault-trial.md`. Commit the fix before you take the old code, keep the index clean, and accept only a failure of the assertion, never a build error.

### Non-Negotiable Principles

1. Best practices first (language-community idioms).
2. Test major public APIs and core interfaces.
3. Test behavior and contracts, not implementation details.
4. Do not test third-party libraries.
5. Deterministic and fast (no shared state, no real clock/network).
6. Meaningful coverage driven by risk, not line-count.
7. Clear names, minimal mocking, readable assertions.

### Place of an Integration Test

- An acceptance test proves a rule of a spec and stands in the file of its spec. Another test of a command stands in `cmd_<name>`. Every command has a test in one of the two, and no test stands in both.

### Output of a Program

- An acceptance test protects each output that a spec promises. A snapshot fits only a large output that must stay the same and that an acceptance test cannot check well.

### Test Shape Models

- **Pyramid** (CLI/library): wide unit base, narrowing integration, thin E2E apex.
- **Trophy** (I/O orchestration): integration-heavy on a static-analysis base.
- **Honeycomb** (microservices): equal unit + contract + E2E.

### Five Heuristics for "Testing the Third-Party Library"

- TR-001: Assertion subject is a non-project import.
- TR-002: Mock is the only subject (project code bypassed).
- TR-003: Doc-mirroring (test reads like library's README).
- TR-004: Mocking your own pure function.
- TR-005: Import-removal test (delete the import; test still passes).

### Anti-Pattern Catalog (by severity)

- **Critical** (TR-001-005): Third-party library testing.
- **High** (TR-010-019): Shared tempdir, global env mutation, mocking filesystem, sleep in tests (except to prove a time limit that a spec promises, at the push stage), implicit collaborator, brittle exact-match, snapshot abuse, untested `--help`, monolithic integration, no isolation primitive.
- **Info** (TR-020-024): Over-DRY scenarios, implementation-named tests, missing golden/error/edge classify, coverage-chasing, empty docstrings.
- **Wrapper-specific** (TR-030-032): Subprocess mock as only subject, missing signal/exit-code matrix, untested `--` sentinel.
- **LLM-era** (TR-040-042): Alphabetical-method order, mock-everything, coverage without mutation kill.

### Tool Matrix Defaults

| Language | Runner           | Snapshot        | Property         | Mutation        | HTTP fake       |
| -------- | ---------------- | --------------- | ---------------- | --------------- | --------------- |
| Rust     | `cargo nextest`  | `insta`         | `proptest`       | `cargo-mutants` | `wiremock`      |
| Python   | `pytest -n auto` | `syrupy`        | `hypothesis`     | `mutmut`        | `respx`/`vcrpy` |
| TS/JS    | `vitest`         | vitest-snapshot | `fast-check`     | `stryker`       | `msw`           |
| Go       | `go test -race`  | `goldie`        | `gopter`/`rapid` | `gremlins`      | `httpmock`      |
| Bash     | `bats-core`      | `assert_output` | table-driven     | n/a             | `bats-mock`     |

### Mock Defaults

- Filesystem: real sandboxed tempdir, never mock.
- Clock: inject `Clock` trait.
- Network HTTP: fake at adapter trait or recording library.
- Database: sqlite tempfile in-process.
- Environment: `env_clear` + curated env.

## Maintenance Notes

- Canonical principles source is `programming/cli-design/09-testing-and-quality/testing-strategy.md`; this directory carries the embedded fallback and skill-specific artifacts.
- Tool matrix should be refreshed when major versions of testing tools release.
