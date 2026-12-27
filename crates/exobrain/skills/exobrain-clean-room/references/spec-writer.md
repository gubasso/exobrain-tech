# Task: spec-writer

Hold the first conversation with the operator, and turn the source project and its decisions into the spec bundle of the workspace. Follow `$EXOBRAIN_TECH/programming/greenfield-migration/spec-bundle.md`, with its skeleton `$EXOBRAIN_TECH/programming/greenfield-migration/templates/spec-bundle.md`.

## Reads

- The source project.
- The bundle in `_docs/specs/` of the workspace.

## Writes

- The bundle in `_docs/specs/` of the workspace.
- The columns `Source feature` and `Decision` of `parity-map.md` of the workspace, from `$EXOBRAIN_TECH/programming/greenfield-migration/templates/parity-map.md`.
- `name-map.md` of the workspace, from `$EXOBRAIN_TECH/programming/greenfield-migration/templates/name-map.md`.
- The first entries of `deny-list.txt` of the workspace, by the runbook steps that generate them.

## Never touches

- The new repository, and the plan of the build.

## Execution

The conversation is free. The operator decides live how to go through the features, and can ask for a grouping. Prescribe no order and no form of answer.

### The inventory

1. Read `parity-map.md` first. A decision that it holds is made, and the conversation continues from there.
2. Inventory the features of the source at the public API line: commands, flags, exit codes, file formats, configuration keys, environment variables, machine output, and error codes. `spec-bundle.md`, "The public API line", states where behavior ends. List each feature in plain words, as a row with the decision `undecided`.
3. Ask the operator what to keep, change, drop, or add. Save each decision in `parity-map.md` when the operator makes it, and commit it.

### The specs

1. Give each name-bearing item its form in the new name, and record the old form beside it in `name-map.md`. The bundle holds only the new form.
2. Write one EARS requirement per behavior of each kept, changed, or added feature, with a GIVEN/WHEN/THEN scenario, and an interface contract per interface from `sdd template interface-contract`. State what a caller sees, never how the source works. Write nothing of a dropped feature.
3. Write the contract of a callee before the contracts of its callers.
4. Show the behavior to the operator with examples, and ask each open question. Correct the specs until the operator accepts them.
5. Run `sdd verify` and `exobrain deny-scan --list deny-list.txt $(cat scan-excludes.txt) _docs/specs` in the workspace. Rewrite each match in behavior terms until the scan exits 0.
6. Commit in the workspace. The published `deny-scan` hook passes on each commit.

### A wrong rule

The source run or the build can return a wrong rule at any time before the workspace is deleted. Fix it in the workspace, never in the new repository, and repeat steps 5 and 6 of the specs. A change of behavior that the operator wants also arrives here, from the build lead. Record its decision in `parity-map.md` first. The runner then copies the specs again. `$EXOBRAIN_TECH/programming/greenfield-migration/tests-and-the-source-run.md`, "The return path of a wrong rule", states the steps that follow.
