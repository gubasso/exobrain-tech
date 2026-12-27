# Clean-Room Model

A clean-room migration rebuilds a program on a new tech stack from a written statement of its behavior, never from its code. The method comes from the clean-room reimplementations of the PC BIOS by Compaq and Phoenix. One team read the original and wrote a specification. A second team that never saw the original built from that specification alone.

## The three spaces

The method keeps three spaces apart. Each space has its own readers.

| Space                    | Holds                                                                                                              | Who reads it                                                                      |
| ------------------------ | ------------------------------------------------------------------------------------------------------------------ | --------------------------------------------------------------------------------- |
| The source project       | The program, its code, its tests, and its docs                                                                     | The spec writer reads it. The spec auditor reads it and runs it.                  |
| The clean-room workspace | The spec bundle, the stack sheet, the deny list, the scan excludes, the parity map, the name map, and the read log | The spec roles write it. The reviewer runs the scan from it.                      |
| The new repository       | A copy of the specs, and the tests, the code, and the docs of the new project                                      | The test writer, the builders, and the reviewer. The spec auditor runs its tests. |

The workspace is `<new-project>.ws/clean-room/`, a local git repository that nobody pushes. It carries its own sdd instance, so the bundle passes the same documentation gates as any spec. After the scaffold of the new repository, the runner copies the specs into its sdd instance. At the end of the migration, the workspace is deleted.

The workspace copy of the specs is the master until the workspace is deleted. Nobody edits the copied specs in the new repository. A build can show that a rule is wrong, and only the spec writer can fix it, because only the spec roles know the source. The spec writer fixes the rule in the workspace, and the runner copies the specs again. [Tests and the source run](./tests-and-the-source-run.md#the-return-path-of-a-wrong-rule) states each step of this path. The handbook refuses an edit by the spec writer in the new repository, because a session that read the source would then write in the new project.

No sandbox enforces the walls between the spaces. Fresh agent sessions with hard instructions carry them, and the scans and reviews of [Contamination](./contamination.md) catch a breach.

## The hard premises

- Full greenfield. The new project starts at commit one, by scaffold, bootstrap, and one feature at a time. It carries no leftover, no reference to the source, no stale comment, and no shared history.
- Feature parity at the level of behavior. The new project does everything the program does: its resources, its functions, and its top-level APIs. It never copies an implementation detail. [Spec bundle](./spec-bundle.md) states where behavior ends.
- The conventions of the new stack. The new project follows the idioms, the design patterns, the architecture, the layout, the checkers, the linters, and the tooling of its stack. Its docs, specs, decisions, and rules are all new.
- A new name. A shared name confuses coding agents, so the new project takes a new name, and every name-bearing item follows it.

## Why a clean room

A port that reads the old code carries the old design into the new stack. The new code then fights the idioms of its language, and the old shape stays where nobody can see it. A written behavior statement is the one artifact that both stacks share. The new team can then choose the design that its stack expects.

A clean room also gives a record. The read log names what each session read, the deny-list scan shows that no source name crossed, and the parity map shows that no feature was lost.

## The six steps

1. Spec agents read the source project and write the spec bundle in the workspace. The spec auditor fills the parity map.
2. A stack sheet names the new tech stack, with one line per exobrain-tech shelf that the stack uses.
3. The new repository bootstraps, and it receives a copy of the specs. The workspace keeps the master.
4. A fresh test writer lands the acceptance tests and the static checks. The spec auditor runs them against the source program, and a wrong rule returns to the spec writer.
5. Fresh builders build one feature slice at a time, with the tests as their target. A reviewer judges each slice. After the last slice, the spec auditor closes the parity map.
6. The deny-list scan runs over the bundle and over the new repository. The workspace is deleted at the end.

[`runbook.md`](./runbook.md) turns the six steps into commands.

## The risks that the prior art reports

- No tool proves that a clean room is clean. A model can hold the source in its training data. The read log is the best record.
- A rename defeats an identifier check. Only a structural check catches a renamed copy, and no mature tool works across languages.
- Agents game the oracle with stubs, skipped tests, and edited tests. The reviewer fails a slice whose test folder changed.
- Green tests do not prove equivalence. A gap in the tests passes into the new build.
- Specs couple. A fix to one entity can break another.

The prior art shows each risk in practice:

- The [Bun port from Zig to Rust](https://bun.com/blog/bun-in-rust) used one implementer, two adversarial reviewers in separate contexts, and one fixer. Agents still stubbed functions to compile, and semantic regressions reached users.
- The [Anthropic C compiler](https://www.anthropic.com/engineering/building-c-compiler) grew from an empty repository against the GCC torture suite. Its lesson is that the verifier must be nearly perfect.
- [nanolize](https://arxiv.org/abs/2612.10354) rewrote programs from scratch from a behavior spec, against a frozen set of checks.
- [TestSuiteBench](https://arxiv.org/abs/2610.13065) found that suites that agents write from specs are weak. [Tests and the source run](./tests-and-the-source-run.md) answers that finding with the source run and a mutation run.
- [SpecForge](https://arxiv.org/abs/2610.15708) fixes the spec of a callee before the specs of its callers. The spec writer follows the same order.
- The chardet 7.0 rewrite reported 1.29% maximum similarity under JPlag. It still drew a dispute, because the model saw chardet in training and one source file reached the run.

## Worked scenario

A team migrates `jotter`, a bash CLI that keeps notes, to a Rust CLI named `notewell`.

1. The operator creates `notewell.ws/clean-room/` and lands an sdd instance in it.
2. A spec-writer session reads `jotter` and writes the bundle: goals, a feature inventory of seven commands, EARS requirements, and the interface contract of each command. The bundle says `notewell` everywhere.
3. The spec auditor maps each `jotter` command to its bundle feature in the parity map. One command, `jotter archive`, has no bundle feature. The auditor sends the bundle back, and the spec writer adds `notewell archive` as a plain feature.
4. The deny-list scan over the bundle prints one match, a stray function name of the bash source in a scenario. The spec writer rewrites the scenario in behavior terms, and the scan exits 0.
5. The new repository bootstraps by the Rust overlay and receives a copy of the specs, and the test writer lands the tests. Builders then build one command per slice.

## References

- [Clean-room design](https://en.wikipedia.org/wiki/Clean-room_design), the method and the BIOS cases.
