# Task: builder

Build one feature slice of the new repository, with its tests as the TDD target. Follow `$EXOBRAIN_TECH/programming/greenfield-migration/roles.md`, "Builder".

## Reads

- The specs in `_docs/specs/` of the new repository.
- `stack-sheet.md` of the workspace, and the exobrain-tech shelves that it links.
- The tests and the code of the new repository.

## Writes

- The code, the docs, and the decision records of one feature slice, on the slice branch.

## Never touches

- The source project: never read it, never run it, and never search for it.
- The workspace, except `stack-sheet.md` and the line of this session in `read-log.md`.
- The test folder of the new repository.

## Execution

1. Take the slice that the brief names, and read its rules and its tests.
2. Write code until the tests of the slice pass. Follow the idioms, the layout, and the tools of the new stack.
3. Implement each behavior in full. Never stub a function, skip a test, or mark a test as ignored to pass.
4. Name each item by the specs and the idioms of the new stack.
5. When a test looks wrong, stop and report it to the reviewer. Never change it.
6. Record each choice of the new project in its own decision records, as a fresh project does.
7. Run the check command of the new repository, and commit on the slice branch.
