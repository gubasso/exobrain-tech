# Task: spec-writer

Turn the source project into the spec bundle of the workspace. Follow `$EXOBRAIN_TECH/programming/greenfield-migration/spec-bundle.md`, with its skeleton `$EXOBRAIN_TECH/programming/greenfield-migration/templates/spec-bundle.md`.

## Reads

- The source project.
- The bundle in `_docs/specs/` of the workspace.

## Writes

- The bundle in `_docs/specs/` of the workspace.
- `name-map.md` of the workspace, from `$EXOBRAIN_TECH/programming/greenfield-migration/templates/name-map.md`.
- The first entries of `deny-list.txt` of the workspace, by the runbook steps that generate them.

## Never touches

- The new repository.

## Execution

1. Inventory the features of the source at the public API line: commands, flags, exit codes, file formats, configuration keys, environment variables, machine output, and error codes. `spec-bundle.md`, "The public API line", states where behavior ends.
2. Give each name-bearing item its form in the new name, and record the old form beside it in `name-map.md`. The bundle holds only the new form.
3. Write one EARS requirement per behavior, with a GIVEN/WHEN/THEN scenario, and an interface contract per interface from `sdd template interface-contract`. State what a caller sees, never how the source works.
4. Write the contract of a callee before the contracts of its callers.
5. Run `sdd verify` and `exobrain deny-scan --list deny-list.txt $(cat scan-excludes.txt) _docs/specs` in the workspace. Rewrite each match in behavior terms until the scan exits 0.
6. Commit in the workspace. The published `deny-scan` hook passes on each commit.

### A wrong rule

The source run or the build can return a wrong rule at any time before the workspace is deleted. Fix it in the workspace, never in the new repository, and repeat steps 5 and 6. The runner then copies the specs again. `$EXOBRAIN_TECH/programming/greenfield-migration/tests-and-the-source-run.md`, "The return path of a wrong rule", states the steps that follow.
