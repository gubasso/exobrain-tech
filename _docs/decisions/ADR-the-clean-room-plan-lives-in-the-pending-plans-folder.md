# The clean-room plan lives in the pending-plans folder for now

## Context and Problem Statement

The clean-room handbook builds a new project from a plan that is written from the specs. That plan needs a folder outside the new repository and outside the clean-room workspace. ADR-planning-lives-outside-the-repository lets no file here name where planning lives, so the runbook cannot tell its reader where to write the plan.

## Considered Options

- `<new-project>.ws/_pending-plans/, as one named exception` — chosen.
- `the new repository holds the plan` — rejected: the plan is deleted when its work is merged, but the history of the new project keeps it.
- `the clean-room workspace holds the plan` — rejected: the builder never opens the workspace beyond the stack sheet and the read log.
- `the reader picks a folder` — rejected: each role session needs the same path, and an open choice is an improvised step.
- `a proper place or tool for the plan` — deferred: revisit when one exists.

## Decision Outcome

Chosen option: `<new-project>.ws/_pending-plans/, as one named exception` — the operator ruled on 2026-12-27 that this repository takes the dependency for now.

ADR-planning-lives-outside-the-repository stays in force for everything else. The exception covers one folder name on one page, the clean-room runbook, which warns that the location is temporary. The tracking registry holds an entry for it, so that a review finds it.

The exception ends when a proper place or tool holds the plan of a new project. The runbook then names that place, and the exception leaves the spec and the registry.

Enforced by `knowledge-base-boundary:no-method-is-named`.

## Consequences

- Good: every role session finds the plan at one path.
- Good: a later change of the location edits one page.
- Bad: a reader of the handbook inherits a folder convention that this repository does not explain.

## Status

Accepted
