# Greenfield Migration

This shelf is the handbook for a clean-room migration: a coding agent moves a project to a new tech stack, and the new project grows from an empty repository as if the old one never existed. The new project matches every behavior of the program at its public API line. It copies no implementation detail, no test, no name, and no history. It follows the idioms, the layout, and the tooling of its own stack.

The handbook drives the work through fresh agent sessions, one role each. Spec agents read the source project and write a spec bundle. Test writers, builders, and reviewers read only the bundle, the stack sheet, and the tests. A deny-list scan and a review of each slice hold the boundary between the two sides.

## How to use this shelf

1. Read [`runbook.md`](./runbook.md) first. It is the ordered recipe from an empty workspace to the last build slice and the removal of the workspace.
2. Read the chapter behind a step when you need its reason.
3. Copy the templates of [`templates/`](./templates/README.md) into the workspace when the runbook asks for them.
4. Give each role its instructions with `exobrain skill show exobrain-clean-room`.

## Chapters

| Chapter                                                   | One-line hook                                                                                       |
| --------------------------------------------------------- | --------------------------------------------------------------------------------------------------- |
| [Clean-room model](./clean-room-model.md)                 | The three spaces, the hard premises, why a clean room, and the risks that the prior art reports.    |
| [Spec bundle](./spec-bundle.md)                           | What the bundle holds, the public API line, the new name with its name map, and no migration marks. |
| [Tests and the source run](./tests-and-the-source-run.md) | New tests as the TDD target, the one setting for the program under test, and the auditor's run.     |
| [Contamination](./contamination.md)                       | The deny list, the parity map, the read log, the deny-list scan, and the similarity audit.          |
| [Roles](./roles.md)                                       | Each role, what it reads, what it writes, and what it never touches.                                |
| [Runbook](./runbook.md)                                   | The ordered recipe, one role and one check per step.                                                |

## Related shelves

- [Project bootstrap](../project-bootstrap/README.md) scaffolds the new repository.
- [CLI design](../cli-design/README.md) states the conventions of a command-line interface.
- [Company tech stack](../../company-tech-stack/README.md) and the [languages](../../languages/README.md) shelves name the stacks that a stack sheet picks from.
