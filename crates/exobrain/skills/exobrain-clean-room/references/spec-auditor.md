# Task: spec-auditor

Judge the bundle against the source, fill the parity map, tune the deny list, and run the new black-box tests against the source program. Follow `$EXOBRAIN_TECH/programming/greenfield-migration/roles.md`, "Spec auditor", and `$EXOBRAIN_TECH/programming/greenfield-migration/tests-and-the-source-run.md`.

## Reads

- The source project.
- The bundle in `_docs/specs/` of the workspace, and `name-map.md`.
- The tests of the new repository, which the auditor only runs.

## Writes

- `parity-map.md` of the workspace, from `$EXOBRAIN_TECH/programming/greenfield-migration/templates/parity-map.md`.
- `deny-list.txt` of the workspace, tuned.
- The wrapper of the source run, in the workspace.

## Never touches

- The code, the specs, and the tests of the new repository.
- Anything that crosses into the new repository: nothing of the source run, the wrapper, or the name map enters it.

## Execution

The runbook calls the auditor twice: once for the audit of the bundle, and once for the source run after the test writer landed the tests. Run the part that the brief names.

### The audit

1. Fill one row of `parity-map.md` per source feature, with its bundle feature. A source feature with no bundle feature is a finding for the spec writer.
2. Judge each requirement on its abstraction level: it states what a caller sees, never how the program works.
3. Tune the migration vocabulary of `deny-list.txt`. Delete a word only when it names a real feature of the new project. `$EXOBRAIN_TECH/programming/greenfield-migration/contamination.md`, "The deny list", states the format.
4. Run `exobrain deny-scan --list deny-list.txt _docs/specs` in the workspace. A match is a finding for the spec writer.

### The source run

1. Read the one setting of the program under test from the stack sheet, such as an environment variable for the binary path.
2. Write a wrapper of the source program in the workspace, which applies `name-map.md`: each new name maps to its old form.
3. Set the setting to the wrapper, and run the black-box tests of the new repository against it.
4. A test that fails names a wrong bundle or a wrong test. Return the finding to the spec writer or to the test writer, and run again after the fix.
5. Optionally, run a mutation tool on the source program in the workspace. A surviving mutant names a behavior that no test checks, and it returns to the test writer.
