# Tests, linters, and other checks: where each one runs and what it costs

A check is a command that passes or fails on the code: a test, a linter, a formatter, a type checker, or a security scan. Define each check once, as a command or a task. Then give it a place, a cost, and a kind. Do this when you design a test suite, add a linter, or add a Git hook.

| Label | Question            | Values                                                                   |
| ----- | ------------------- | ------------------------------------------------------------------------ |
| Place | Where does it run?  | local, ci, or both                                                       |
| Cost  | What does it cost?  | cheap or expensive, exactly one                                          |
| Kind  | What does it check? | unit, integration, e2e, lint, format, type-check, security, at least one |

## How to classify a check

1. Name the kind. Where no value of the table fits, use another explicit name.
2. Judge the cost against the time budget of the project. A cheap check is fast enough to run at every commit. An expensive check is slow, needs heavy computation, or depends on the network.
3. Take the place from the cost. A cheap check runs in the pre-commit stage, and an expensive check runs in the pre-push stage. CI repeats both stages, so the default place is both.
4. If one runtime cannot run the check, declare the exception as a hook scope: `local-only` or `ci-only`. A long runtime is no reason for `ci-only`.

The kind does not set the cost. A small unit test is cheap, and a huge unit suite is expensive. A linter that reads one file is cheap, and an analysis of the whole program can be expensive.

[Git hooks](../project-bootstrap/04-quality-gates.md#git-hooks) owns the rule of the two stages, and [Hook scopes](../project-bootstrap/04-quality-gates.md#hook-scopes) owns the two exceptions. [CI-only checks](../project-bootstrap/05-ci.md#ci-only-checks) states which reasons count, and why a report-only job is not a check.

## Example classification

| Check                                                 | Place                           | Cost      | Kind        |
| ----------------------------------------------------- | ------------------------------- | --------- | ----------- |
| Format check                                          | local at pre-commit, and ci     | cheap     | format      |
| Linter                                                | local at pre-commit, and ci     | cheap     | lint        |
| Fast unit tests                                       | local at pre-commit, and ci     | cheap     | unit        |
| Integration tests                                     | local at pre-push, and ci       | expensive | integration |
| End-to-end suite                                      | local at pre-push, and ci       | expensive | e2e         |
| Vulnerability database scan                           | local at pre-push, and ci       | expensive | security    |
| Link check that an outside site blocks on a CI runner | local at pre-push, `local-only` | expensive | lint        |
| Integration test that needs a secret of the forge     | ci, `ci-only`                   | expensive | integration |

## Where to write the labels

The stage of a hook already states its cost, and its scope states an exception of place. Many projects need no more than that and a clear hook ID. CI runs the checks in a pinned environment, and it stays the trusted enforcement point for a protected branch. An untrusted candidate cannot change the mandatory policy that authorizes it.

### Option: prek groups as labels

A project that wants to select its checks by cost or by kind can write those labels as prek `groups`. They sit beside `local-only` and `ci-only` in the same list. The labels are an offer, and a project with few hooks can leave them out.

```yaml
# owner: devshell (project-environment) the tests run the build of the project.
- id: integration-tests
  name: integration tests
  entry: just test-integration
  language: system
  pass_filenames: false
  stages: [pre-push]
  groups: [integration, expensive]
```

This command runs only the integration tests of the pre-push stage:

```bash
prek run --all-files --stage pre-push --group integration
```

```text
integration tests........................................................Passed
```

Another pre-push hook with `groups: [lint, cheap]` does not run there. Name the stage in each selection, because a group filter with no `--stage` also runs the `manual` hooks. A run with no group filter ignores the labels, so they change nothing in the hook stages or in CI.

## Sources

- [prek](https://prek.j178.dev/)
- [pre-commit](https://pre-commit.com/)
