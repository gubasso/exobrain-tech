# Task: builder

Build one slice of the plan in the new repository, with its tests as the TDD target. Follow `$EXOBRAIN_TECH/programming/greenfield-migration/roles.md`, "Builder".

## Reads

- The specs in `_docs/specs/` of the new repository: `SPEC-program/overview.md` first, for the goals and the non-goals. Then `SPEC-program.md` and each spec of the slice, each with its interface contract.
- The plan of the build, in the folder that the brief names.
- `stack-sheet.md` of the workspace, and the exobrain-tech shelves that it links.
- The tests and the code of the new repository.
- The official public documentation and the help text of each outside program that a spec or an interface contract names, for facts only, by general rule 17 of the skill.

## Writes

- The code, the docs, and the decision records of one slice of the plan, on the slice branch.
- The line of this session in `read-log-build.md` of the workspace.

## Never touches

- The source project: never read it, never search for it, and never run it to learn its behavior.
- `accepted-limits.md` and `source-comparison.md` of the workspace, where they exist.
- `read-log-spec.md` of the workspace. It names the source.
- The workspace, except `stack-sheet.md` and `read-log-build.md`.
- The test folder of the new repository, except to restore it to the slice base.
- The copied specs of the new repository, and the plan.

## Execution

1. Take the slice that the brief names, and read its rules, the interface contracts that they link, and its tests. The merged rules of `SPEC-program.md` hold for the code of the slice too. Build nothing that the overview names as a non-goal. When the plan disagrees with the specs, follow the specs and report the difference to the build lead.
2. Write code until the tests of the slice pass. Follow the idioms, the layout, and the tools of the new stack.
3. Add no behavior that has no rule ID in the specs. The documentation of an outside program gives facts, never a behavior. Implement each behavior in full. Never stub a function, skip a test, or mark a test as ignored to pass.
4. Name each item by the specs and the idioms of the new stack.
5. When a rule or a test looks wrong, or a fact of an outside program is missing, stop and report it to the reviewer, in the words of the specs. Never change it.
6. After the fix reaches the trunk, bring the new trunk into the slice branch. Continue from the new rule and the new test.
7. When a tool renders one of its files again, such as `flake.lock`, commit its output alone. Never edit such a file by hand.
8. Record each choice of the new project in its own decision records, as a fresh project does.
9. Run the check command of the new repository, and commit on the slice branch. A test of a later slice still fails, and the check command does not run it.

The closing slice adds the command of the acceptance tests to the hooks and CI of the new repository. Take it only when the brief names it.
