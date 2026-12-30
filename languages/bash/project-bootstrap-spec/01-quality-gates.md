# 01 — Quality gates

The Bash concretion of the general [quality gates](../../../programming/project-bootstrap/04-quality-gates.md) and [security baseline](../../../programming/project-bootstrap/06-security-baseline.md) chapters.

Before you add a test, a linter, or another check, [give it a place, a cost, and a kind](../../../programming/testing/check-classification.md).

## Formatter — `shfmt`

`shfmt` is the standard Bash formatter. Pick indentation and enforce it at pre-commit, which CI repeats, with the check flag (`-d` prints a diff and exits non-zero when reformatting is needed):

```bash
shfmt -d -i 2 -ci -sr .
```

- `-i 2` — two-space indent (choose your width once).
- `-ci` — indent switch-case bodies.
- `-sr` — space after redirect operators.

## Linter — `shellcheck`

`shellcheck` is the non-negotiable linter. Run it over every script and treat warnings as errors so lint failures block the build:

```bash
shellcheck -S style bin/* lib/**/*.sh tests/*.bats
```

- `-S style` — surface style-level findings, not just errors and warnings.
- Silence a specific finding only with an inline `# shellcheck disable=SCxxxx` plus a comment saying why — never blanket-disable.

Bash has no built-in security scanner, so ShellCheck is also the security gate: it flags the injection-prone patterns (unquoted expansion, `eval` on input, word-splitting) that the general [security baseline](../../../programming/project-bootstrap/06-security-baseline.md) calls for.

## Tests — `bats-core`

Use `bats-core` (Bash Automated Testing System) for tests. [The file of a test](../../../programming/cli-design/09-testing-and-quality/testing-strategy.md#integration-tests) is the one of its spec or of its command:

```bash
bats tests/
```

Keep tests hermetic (no network, temp dirs via `mktemp`) so they run in CI and pre-commit.

To run the suite in parallel, pass `bats --jobs N` and declare its backend, GNU parallel or rush, in the devShell. [Run the suite in parallel](../cli-spec/bash-cli-project-specs.md#run-the-suite-in-parallel) gives the backend rules and the isolation steps.

## Pre-commit wiring

Wire `shfmt -d`, `shellcheck`, and `bats` into the pre-commit hooks from the general [04 — Quality gates](../../../programming/project-bootstrap/04-quality-gates.md) so failures surface locally in seconds. Expose the same three as task-runner recipes (`fmt`, `lint`, `test`) so CI and local use one command each.

## Distribution-readiness (later phase)

Shipping the scripts (an `install.sh`, AUR/OBS packaging, changelog) belongs to the distribution phase, not bootstrap. Bootstrap only guarantees the scripts format, lint, and test clean.
