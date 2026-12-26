# Roles

A clean-room migration runs five roles, each in its own fresh agent session. A session holds one role for its whole life, so no context carries the source from one role to the next. `exobrain skill show exobrain-clean-room` prints the instructions of each role.

## What each role reads, writes, and never touches

| Role         | Reads                                                                                 | Writes                                                                                   | Never touches                                               |
| ------------ | ------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------- | ----------------------------------------------------------- |
| Spec writer  | The source project, and the bundle                                                    | The bundle, the name map, and the first deny list, in the workspace                      | The new repository                                          |
| Spec auditor | The source project, the bundle, and the new tests                                     | The parity map, the tuned deny list, and the wrapper of the source run, in the workspace | The code of the new repository. It only runs the new tests. |
| Test writer  | The bundle and the stack sheet                                                        | The acceptance tests and the static checks, in the new repository                        | The source project, and every map and list of the workspace |
| Builder      | The bundle, the stack sheet, the tests, and the code of the new repository            | The code, the docs, and the decision records of one feature slice                        | The source project, the workspace, and the test folder      |
| Reviewer     | The specs, the tests, the code, and the docs of the new repository, and the deny list | A verdict per slice, and its line in the read log                                        | The source project, and every file that it judges           |

Every session adds its own line to the read log of the workspace.

## Spec writer

The spec writer turns the source into the bundle of [Spec bundle](./spec-bundle.md). It states behavior at the public API line, in the new name, with no implementation detail and no migration mark. It writes the contract of a callee before the contracts of its callers.

## Spec auditor

The spec auditor judges the bundle on three points:

- The abstraction level: each requirement states what a caller sees, never how the program works.
- Contamination: the deny-list scan over the bundle exits 0, and no requirement leaks a source structure.
- The source run: the new black-box tests pass against the source program, through the name map.

The auditor also fills the parity map, so that every source feature has its bundle feature, and tunes the migration vocabulary of the deny list. [Tests and the source run](./tests-and-the-source-run.md) states the source run and the optional mutation run.

## Test writer

The test writer lands the acceptance tests and the static checks in the new repository before the first build slice. It reads only the bundle and the stack sheet. Each test names the rule ID that it checks, and it reads the program under test from the one generic setting of the new project.

## Builder

A builder takes one feature slice, reads its rules and its tests, and writes code until the tests of that slice pass. It follows the idioms of the new stack. It never reads the source, never runs the source, and never changes a test. When a test looks wrong, the builder stops and reports it to the reviewer.

## Reviewer

The reviewer judges each slice and fails it on any of these findings:

- The diff of the test folder between the slice base and the slice head is not empty.
- A test fails.
- A test is a stub, a skip, or an ignored test.
- `exobrain deny-scan`, run from the workspace over the new repository, prints a match.
- The code, the specs, or the docs do not match the bundle, or do not follow the conventions of the stack sheet.

The reviewer runs the scan once more at the close, over the whole new repository.

## Worked scenario

A builder of `notewell` finishes the slice for `notewell list` on the branch `feat/list`.

1. The reviewer, a fresh session, compares the test folder between the slice base and the slice head:

   ```sh
   git -C ../notewell diff --stat master...feat/list -- tests/
   ```

2. The diff prints one line, `tests/cli.rs | 2 +-`. The builder changed an expected line of a test.
3. The reviewer fails the slice and states the finding. The builder reverts the test change and fixes the code instead.
4. The reviewer runs the diff again, and it prints nothing. The tests pass, no test carries `#[ignore]`, and the deny-list scan exits 0. The reviewer passes the slice.

## References

- [Contamination](./contamination.md) states the records that the roles keep.
- [`runbook.md`](./runbook.md) places each role in the order of the work.
