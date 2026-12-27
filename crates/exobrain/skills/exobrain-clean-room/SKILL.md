---
name: exobrain-clean-room
description: Gives one role of a clean-room migration its instructions, for a project that moves to a new tech stack and grows from an empty repository as if the source never existed. The roles are spec writer, spec auditor, test writer, builder, and reviewer, each in its own fresh session. Use when a session is the spec writer, the spec auditor, the test writer, the builder, or the reviewer of a clean-room migration, or when asked to rewrite a project from a spec bundle, to audit a bundle against its source, to write acceptance tests from a bundle, to build a slice from a bundle, or to review a slice with exobrain deny-scan. Triggers include clean room, clean-room migration, greenfield migration, spec bundle, parity map, name map, deny list, deny-scan, source run, and read log.
license: MIT
compatibility: Needs git, sdd, and the exobrain CLI on the host. Reads the handbook of exobrain-tech at the tag that the host runs. Each role writes only the files that its reference names.
---

# exobrain-clean-room

Run one role of a clean-room migration, as the handbook `$EXOBRAIN_TECH/programming/greenfield-migration/README.md` states it. A session holds one role for its whole life. The brief of the session names the role, the workspace `<new-project>.ws/clean-room/`, and the new repository `<new-project>.ws/<new-project>/`. Where a file named here is not on disk, `exobrain skill show exobrain-clean-room --file <path>` prints it, for example `--file references/builder.md`.

## Sources

This skill names each chapter of exobrain-tech as `$EXOBRAIN_TECH/<path>`. Read a chapter at the tag that the host runs. Where `$EXOBRAIN_TECH` holds a checkout, run `git -C "$EXOBRAIN_TECH" show <tag>:<path>`. Otherwise run `gh api "repos/gubasso/exobrain-tech/contents/<path>?ref=<tag>" -H 'Accept: application/vnd.github.raw'`.

- `$EXOBRAIN_TECH/programming/greenfield-migration/clean-room-model.md`: the three spaces, the hard premises, and the six steps.
- `$EXOBRAIN_TECH/programming/greenfield-migration/roles.md`: what each role reads, writes, and never touches.
- `$EXOBRAIN_TECH/programming/greenfield-migration/runbook.md`: the order of the work, and the step of each role.

## Pre-flight

1. Read the role in the brief. A brief that names no role, or two roles, stops the run. Ask the operator for one role.
2. Make sure that the workspace exists: `git -C <new-project>.ws/clean-room rev-parse --show-toplevel`.
3. Make sure that the host has the tools: `command -v git sdd exobrain` names all three, and `exobrain deny-scan --help` succeeds.
4. Read `read-log.md` of the workspace. If an earlier line of this session names another role, stop: this session is not fresh.

## General rules

1. Read only what the reference of the role lets the role read. Each other path stays closed for the whole session, even when a tool or a person offers it.
2. Write only what the reference of the role lets the role write.
3. Add one line for this session to `read-log.md` of the workspace before the session ends: the date, the role, each path read, and each path written. `$EXOBRAIN_TECH/programming/greenfield-migration/contamination.md`, "The read log", gives the form.
4. State every feature and API as a plain feature of the new project, in the new name. Never mark an item as changed, redesigned, new, or kept.
5. Never copy the deny list, the parity map, the name map, or the read log into the new repository.
6. Commit with the workflow of the repository that the role writes, and never pass `--no-verify`.

## Gate

| The brief names | Task         |
| --------------- | ------------ |
| spec writer     | spec-writer  |
| spec auditor    | spec-auditor |
| test writer     | test-writer  |
| builder         | builder      |
| reviewer        | reviewer     |

Any other role stops the run.

## Tasks

Run the one task that the gate picks, and read its file into this context first.

- If the role is spec writer, read `references/spec-writer.md`.
- If the role is spec auditor, read `references/spec-auditor.md`.
- If the role is test writer, read `references/test-writer.md`.
- If the role is builder, read `references/builder.md`.
- If the role is reviewer, read `references/reviewer.md`.

## Post-flight

1. Run `git -C <new-project>.ws/clean-room status --short`, and commit the line of the read log.
2. Where the role wrote to the new repository, run its check command, and record the last line.

Fill this template from observation:

```text
Role: <role>
Result: <the verdict, or the last line of the check command>
Read: <each path read>
Wrote: <each path written>
Findings:
  - <finding>; <fixed in <commit> | returned to <role>>
Commits:
  - <repository> <hash> <header>
Next: <the next role of the runbook, or one action>
```

Print "Findings" only where the run has an entry for it.
