# 01 — Quality gates

The Rust concretion of the general [quality gates](../../../programming/project-bootstrap/04-quality-gates.md) and [security baseline](../../../programming/project-bootstrap/06-security-baseline.md) chapters.

Before you add a test, a linter, or another check, [give it a place, a cost, and a kind](../../../programming/testing/check-classification.md).

## Formatter — `rustfmt`

`rustfmt` is the non-negotiable formatter. Add a `rustfmt.toml` only if you deviate from defaults; enforce it at pre-commit, which CI repeats, with:

```bash
cargo fmt --check
```

## Linter — `clippy`

Run `clippy` with warnings denied so lint failures block the build:

```bash
cargo clippy --all-targets --all-features -- -D warnings
```

Add crate-level `#![deny(...)]` or a `[lints]` table in `Cargo.toml` for the lints you always want enforced.

## Security — `cargo-deny` / `cargo-audit`

These are the Rust tools behind the general security baseline:

- `cargo audit` — fails on dependencies with known RUSTSEC advisories.
- `cargo deny check` — advisories plus license and source-ban policy.

`cargo deny check` reads the same advisory database as `cargo audit`, so the [`rust` reference set](../../../programming/project-bootstrap/hook-sets/rust.yaml) runs only `cargo deny check`. It runs at each push, which CI repeats, so a vulnerable or disallowed dependency cannot merge. It also runs when no Cargo file changed, because a new advisory can appear at any time.

## Tests: `cargo nextest`

The `rust` reference set splits the tests into two hooks:

- `cargo-nextest-unit` runs the unit tests of the library and the binaries at each commit.
- `cargo-nextest` runs every other test at each push.

```bash
cargo nextest run --all-features --no-tests=pass -E 'kind(lib) + kind(bin)'
cargo nextest run --all-features --no-tests=pass -E 'not (kind(lib) + kind(bin))'
```

Each command also passes in a crate that has no matching test. A project without the split drops the first hook and the `-E` filter of the second one.

## Pre-commit wiring

Wire `cargo fmt --check`, `cargo clippy`, and the unit tests into the pre-commit hooks from the general [04 — Quality gates](../../../programming/project-bootstrap/04-quality-gates.md) so failures surface locally in seconds.

## Publish-readiness (later phase)

Publish-grade checks (`cargo publish --dry-run`, metadata completeness) belong to the publishing phase, not bootstrap. Bootstrap only guarantees the crate builds, formats, lints, and audits clean.
