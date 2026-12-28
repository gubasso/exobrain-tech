# 01 — Quality gates

The Go concretion of the general [quality gates](../../../programming/project-bootstrap/04-quality-gates.md) and [security baseline](../../../programming/project-bootstrap/06-security-baseline.md) chapters.

Before you add a test, a linter, or another check, [give it a place, a cost, and a kind](../../../programming/testing/check-classification.md).

## Formatter — `gofmt` / `goimports`

`gofmt` is the canonical, non-configurable formatter; `goimports` is the superset that also fixes the import block. Enforce at pre-commit, which CI repeats, that no file needs reformatting:

```bash
gofmt -l .          # lists files that are not gofmt-clean; non-empty output = fail
goimports -l .      # same, plus import grouping/removal
```

## Linter — `go vet` + `golangci-lint`

`go vet` ships with the toolchain and catches correctness issues the compiler does not. `golangci-lint` is the standard meta-linter that aggregates many linters behind one config (`.golangci.yml`):

```bash
go vet ./...
golangci-lint run ./...
```

Run both at pre-commit, which CI repeats, so lint failures block the commit and the build.

## Tests — `go test` + race detector

Run the full suite with the race detector enabled so data races surface in CI:

```bash
go test -race ./...
```

## Security — `govulncheck`

`govulncheck` is the official vulnerability scanner; it reports only advisories that actually reach the code paths your module calls, keeping the security baseline low-noise:

```bash
govulncheck ./...
```

Run it at pre-push, which CI repeats, so a vulnerable dependency cannot merge.

## Pre-commit wiring

Wire `gofmt`/`goimports`, `go vet`, and `golangci-lint` into the commit stage of the git hooks from the general [04 — Quality gates](../../../programming/project-bootstrap/04-quality-gates.md#git-hooks) so failures surface locally in seconds. Run the heavier `go test -race` and `govulncheck` at pre-push, and let CI repeat both stages.
