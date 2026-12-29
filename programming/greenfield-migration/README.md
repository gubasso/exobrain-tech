# Greenfield Migration

This shelf is the handbook for a clean-room migration: a coding agent moves a project to a new tech stack, and the new project grows from an empty repository as if the old one never existed. The operator decides which features the new project keeps, changes, drops, or adds. A kept feature matches the program at its public API line. The new project copies no implementation detail, no test, no name, and no history. It follows the idioms, the layout, and the tooling of its own stack.

The handbook drives the work through fresh agent sessions, one role each. The operator shapes the program in two live conversations. In the first, a spec writer reads the source project and writes a spec bundle. In the second, a build lead writes the plan of the build from that bundle. The build lead, the test writers, the builders, and the reviewers never read the source. A deny-list scan and a review of each slice hold the boundary between the two sides.

## How to use this shelf

1. Read [`runbook.md`](./runbook.md) first. It is the ordered recipe from an empty clean-room workspace to the last build slice and the removal of the workspace.
2. Read the chapter behind a step when you need its reason.
3. Copy the templates of [`templates/`](./templates/README.md) into the workspace when the runbook asks for them.
4. Land the `exobrain-clean-room` skill with `exobrain skill install --scope host`. Each role session then finds its instructions, and its brief names only the role. On a host with no landing, `exobrain skill show exobrain-clean-room` prints them.

## Chapters

| Chapter                                                   | One-line hook                                                                                                                                             |
| --------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------- |
| [Clean-room model](./clean-room-model.md)                 | The three spaces, the hard premises, why a clean room, the two conversations, and the risks that the prior art reports.                                   |
| [Spec bundle](./spec-bundle.md)                           | What the bundle holds, the public API line, the new name with its name map, and no migration marks.                                                       |
| [Tests and the source run](./tests-and-the-source-run.md) | New tests as the TDD target, the one setting for the program under test, the auditor's run, and the return path of a wrong rule.                          |
| [Comparison](./comparison-with-the-source.md)             | The two auditors, the origins, the dropped rows, the refusal table, and the verdict.                                                                      |
| [Contamination](./contamination.md)                       | The deny list, the scan excludes, the parity map, the facts of outside programs, the read log of each side, the deny-list scan, and the similarity audit. |
| [Roles](./roles.md)                                       | Each role, the plan of the build, what each role reads, what it writes, what it never touches, and who fixes each finding.                                |
| [Runbook](./runbook.md)                                   | The ordered recipe, one role and one check per step.                                                                                                      |

## Related shelves

- [Project bootstrap](../project-bootstrap/README.md) scaffolds the new repository.
- [CLI design](../cli-design/README.md) states the conventions of a command-line interface.
- [Company tech stack](../../company-tech-stack/README.md) and the [languages](../../languages/README.md) shelves name the stacks that a stack sheet picks from.
