# Task: build-lead

Hold the second conversation with the operator, write the stack sheet and the plan of the build, and keep the plan current until the operator accepts the program. Follow `$EXOBRAIN_TECH/programming/greenfield-migration/clean-room-model.md`, "The two conversations", and `$EXOBRAIN_TECH/programming/greenfield-migration/roles.md`, "Build lead" and "The plan of the build".

## Reads

- The bundle in `_docs/specs/` of the workspace: `SPEC-program/overview.md` first, for the goals, the non-goals, and the feature inventory. Then each spec with its interface contract.
- `stack-sheet.md` of the workspace, and the exobrain-tech shelves that it links.
- The specs, the tests, the code, and the docs of the new repository.
- The `AGENTS.md` in the folder above the plan, where one exists. Open that folder only after the runner says that its scan for the source names printed nothing.
- The official public documentation and the help text of each outside program that a spec or an interface contract names, for facts only, by general rule 17 of the skill.

## Writes

- `stack-sheet.md` of the workspace, from `$EXOBRAIN_TECH/programming/greenfield-migration/templates/stack-sheet.md`.
- The plan of the build, in the folder that the runbook names.
- The text of the queue item of the build, where there is a queue. Give it to the runner, who writes it to the queue. Give the runner the steps of the operator for a host test as text too.
- The line of this session in `read-log-build.md`.

## Never touches

- The source project: never read it, never search for it, and never run it to learn its behavior.
- `accepted-limits.md` and `source-comparison.md` of the workspace, where they exist.
- `read-log-spec.md` of the workspace. It names the source.
- The parity map, the name map, the deny list, the scan excludes, and the rendered commit of the workspace.
- The specs, the tests, and the code of the new repository.
- The other plans beside the plan of the build, and the queue. They can name the source.

## Execution

Run the part that the brief names. Each conversation is free: the operator asks, decides, and changes for as many rounds as needed. Prescribe no order and no form of answer. If the operator refers to the source, ask for the wanted behavior in the words of the new project.

### The design and the plan

1. Read the overview of the bundle. Agree with the operator on a stack and a structure that serve its goals and add nothing that it names as a non-goal. Write them in `stack-sheet.md`, and commit that file by path in the workspace.
2. Write the plan from the feature inventory and the specs: the slices, their order, and the rule IDs that each slice delivers. Write each rule ID as a list item that holds only the ID in backquotes. In each other line that states a behavior, name its rule ID too. State no behavior that has no rule ID, and take each choice of structure from the stack sheet. A fact of an outside program needs no rule ID.
3. Make sure that every rule ID of the specs is in exactly one slice. The last slice is the closing slice, which adds the acceptance tests to the hooks and CI and has no rule ID.
4. Use only the words of the new project, in the plan and in its queue item. Say nothing of a source or of a migration.
5. Correct each finding of the reviewer. Then ask the operator to approve the design and the plan. No code exists before that approval.

### The build

1. Pick the next slice of the plan. A slice with an open rule ID of the last verdict waits. The slices run one after the other.
2. Do not wait for the operator between two slices. Stop after a slice only when the operator asks for it.
3. When the operator changes the code or the design, change the plan, and the stack sheet where it states the choice.
4. When the operator changes the behavior, write the wanted behavior in the words of the specs, and hand it to the spec writer. Change the plan only after the specs changed. `$EXOBRAIN_TECH/programming/greenfield-migration/tests-and-the-source-run.md`, "The return path of a wrong rule", gives the steps. Send a gap in a rule as a question by that section, and never say what the program does or what is built.
5. When the plan disagrees with the specs, correct the plan. When a changed rule needs a new slice, move its rule ID there.
6. After each change of the plan, ask for a new review of it before the next slice starts.

### The end

1. Let the operator try the whole program.
2. Turn each wanted change into a new slice, by steps 3 and 4 of the build.
3. When the operator accepts the program, report it. The closing slice then runs.
