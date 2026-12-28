# Templates

This folder holds the skeletons that the [runbook](../runbook.md) copies into the clean-room workspace. Each template names no source project, no real host, and no machine path. A copy fills the placeholders in angle brackets.

| Template                                             | What it covers                                                                                   | Where its copy lives                                                                |
| ---------------------------------------------------- | ------------------------------------------------------------------------------------------------ | ----------------------------------------------------------------------------------- |
| [Domain spec](./specs/SPEC-domain.md)                | The purpose and the requirements of one domain.                                                  | `_docs/specs/SPEC-<domain>.md` of the workspace, then of the new repository         |
| [Program spec](./specs/SPEC-program.md)              | The purpose and the requirements that hold for the whole program.                                | `_docs/specs/SPEC-program.md` of the workspace, then of the new repository          |
| [Program overview](./specs/SPEC-program/overview.md) | The goals, the non-goals, and the one feature inventory of the program.                          | `_docs/specs/SPEC-program/overview.md` of the workspace, then of the new repository |
| [Stack sheet](./stack-sheet.md)                      | The new tech stack, the structure, and one line per exobrain-tech shelf that the stack uses.     | The workspace                                                                       |
| [Deny list](./deny-list.txt)                         | The words that the deny-list scan rejects, with the migration vocabulary as the default entries. | The workspace only                                                                  |
| [Parity map](./parity-map.md)                        | Each source feature with its decision, its bundle feature, and the test that proves it.          | The workspace only                                                                  |
| [Name map](./name-map.md)                            | Each old name-bearing item against its new form, for the source run.                             | The workspace only                                                                  |

## The spec templates

The files under `specs/` have the names and the folders of their copies, so each link between them also works in the copy. Only `domain` changes: write the name of the domain in its place. Each file holds one part of the [spec bundle](../spec-bundle.md) and no instruction to delete.

The skeleton of an interface contract is not here, because sdd owns it. `sdd template interface-contract` prints it, and the runbook writes it to `SPEC-<domain>/interface-contract.md`. A contract keeps only the sections that its domain has. For a program that the product calls, the spec writer adds [the section `Outside programs`](../spec-bundle.md#the-facts-of-an-outside-program-in-a-contract).
