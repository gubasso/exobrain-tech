# The skills of a tool follow its install scope

## Context and Problem Statement

A tool ships agent skills that describe its own version. An agent discovers a skill only in a folder that its runtime reads, in the project or in the home. A project can pin the tool, and a host can install it, so one fixed place for the skills describes the wrong version in one of the two cases.

## Considered Options

- `the skills follow the install scope of the tool` — chosen.
- `one scope for every tool: the project` — rejected: a tool that only the host installs has no pin in a project that could own its skills.
- `one scope for every tool: the home` — rejected: one copy serves projects that pin different versions, and no review of a project sees it change.
- `the tool detects its scope` — rejected: a binary does not show who installed it, and a wrong guess writes into a place that the caller did not name.

## Decision Outcome

Chosen option: `the skills follow the install scope of the tool` — each copy then describes the version that runs beside it.

- A dev dependency lands its skills in the project, at the version that the project pins. A host tool lands them at the host scope, at the version that the host runs.
- The caller names the scope.
- One skill name has one owner. When both scopes hold it, the tool reports the conflict.
- A record in the same scope attributes each file, so an update and a removal touch only what the tool wrote.

Enforced by `skill-landing:the-caller-names-the-scope` and `skill-landing:warns-about-the-other-scope`.

## Consequences

- Good: a skill and its tool move in one step, in a project and on a host.
- Good: an agent discovers a host tool's skills in every project.
- Bad: a tool that is installed in both scopes can land one name twice, and Claude Code then reads the copy of the home.
- Bad: each tool carries a landing and a record.

## Status

Accepted
