# Templates

This folder holds the skeletons that the [runbook](../runbook.md) copies into the clean-room workspace. Each template names no source project, no real host, and no machine path. A copy fills the placeholders in angle brackets.

| Template                        | What it covers                                                                                   | Where its copy lives                                          |
| ------------------------------- | ------------------------------------------------------------------------------------------------ | ------------------------------------------------------------- |
| [Spec bundle](./spec-bundle.md) | The goals, the non-goals, the feature inventory, the requirements, and the interface contracts.  | The sdd instance of the workspace, then of the new repository |
| [Stack sheet](./stack-sheet.md) | The new tech stack, as one line per exobrain-tech shelf that the stack uses.                     | The workspace                                                 |
| [Deny list](./deny-list.txt)    | The words that the deny-list scan rejects, with the migration vocabulary as the default entries. | The workspace only                                            |
| [Parity map](./parity-map.md)   | Each source feature against its bundle feature and the test that proves it.                      | The workspace only                                            |
| [Name map](./name-map.md)       | Each old name-bearing item against its new form, for the source run.                             | The workspace only                                            |
