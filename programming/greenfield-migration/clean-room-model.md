# Clean-Room Model

A clean-room migration rebuilds a program on a new tech stack from a written statement of its behavior, never from its code. The method comes from the clean-room reimplementations of the PC BIOS by Compaq and Phoenix. One team read the original and wrote a specification. A second team that never saw the original built from that specification alone.

## The three spaces

The method keeps three spaces apart. Each space has its own readers.

| Space                    | Holds                                                                                                                                                                    | Who reads it                                                                      |
| ------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | --------------------------------------------------------------------------------- |
| The source project       | The program, its code, its tests, and its docs                                                                                                                           | The spec writer reads it. The spec auditor reads it and runs it.                  |
| The clean-room workspace | The spec bundle, the stack sheet, the deny list, the scan excludes, the two maps, the comparison, the accepted limits, the reviewed rules, and the read log of each side | The spec roles write it. The reviewer runs the scan from it.                      |
| The new repository       | A copy of the specs, and the tests, the code, and the docs of the new project                                                                                            | The test writer, the builders, and the reviewer. The spec auditor runs its tests. |

The workspace is `<new-project>.ws/clean-room/`, a local git repository that nobody pushes. It carries its own sdd instance, so the bundle passes the same documentation gates as any spec. The host supplies the tools of the workspace, such as `sdd` and Universal Ctags, and the new repository pins its own `sdd` ([Two versions of sdd](./contamination.md#two-versions-of-sdd)). After the scaffold of the new repository, the runner copies the specs into its sdd instance. At the end of the migration, the workspace is deleted.

The workspace copy of the specs is the master until the workspace is deleted. Nobody edits the copied specs in the new repository. A build can show that a rule is wrong, and only the spec writer can fix it, because only the spec roles know the source. The spec writer fixes the rule in the workspace, and the runner copies the specs again. [Tests and the source run](./tests-and-the-source-run.md#the-return-path-of-a-wrong-rule) states each step of this path. The handbook refuses an edit by the spec writer in the new repository, because a session that read the source would then write in the new project. If the spec writer is also the runner, it copies the specs as they are, inside [its limits](./roles.md#a-runner-that-is-also-the-spec-writer).

No sandbox enforces the walls between the spaces. Fresh agent sessions with hard instructions carry them, and the scans and reviews of [Contamination](./contamination.md) catch a breach.

## The hard premises

- Full greenfield. The new project starts at commit one, by scaffold, bootstrap, and one feature at a time. It carries no leftover, no reference to the source, no stale comment, and no shared history.
- A decision for each source feature. The operator keeps, changes, or drops each resource, function, and top-level API of the program, and can add new ones. A kept feature matches the program at the level of behavior. No feature copies an implementation detail. [Spec bundle](./spec-bundle.md) states where behavior ends.
- The conventions of the new stack. The new project follows the idioms, the design patterns, the architecture, the layout, the checkers, the linters, and the tooling of its stack. Its docs, specs, decisions, and rules are all new.
- A new name. A shared name confuses coding agents, so the new project takes a new name, and every name-bearing item follows it.

## Why a clean room

A port that reads the old code carries the old design into the new stack. The new code then fights the idioms of its language, and the old shape stays where nobody can see it. A written behavior statement is the one artifact that both stacks share. The new team can then choose the design that its stack expects.

A clean room also gives a record. The read log, one file for each side, names what each session read, the deny-list scan shows that no source name crossed, and the parity map shows that each source feature has a decision and that no kept feature was lost.

## The two conversations

The operator shapes the new program in two live conversations, one on each side of the wall. A written order cannot replace them, because the operator decides many points only when a feature or a running program is in view.

On side 1, from the source to the specs, the operator talks with the spec writer, which reads the source. The spec writer lists every feature in plain words, and the operator decides what to keep, change, drop, or add. The spec writer then drafts the specs, and the operator corrects them. Two spec auditors [compare the bundle with the source](./comparison-with-the-source.md), and the operator approves it. The verdict covers each file and names each open rule, whose slice waits. The build side starts only after that approval.

On side 2, from the specs to the new program, the operator talks with the build lead, which never reads the source. They agree on the stack and the structure, and the build lead writes the plan of the build from the specs. No code exists before the operator approves both. The slices then run one after the other, and the build does not wait for the operator. At the end, the operator tries the whole program, and each wanted change becomes a new slice. The side ends when the operator accepts the program.

Both conversations are free. The handbook prescribes no grouping, no order, and no form of answer. The operator can ask for a grouping that fits the project. Side 1 requires two results: each feature has a decision, and the parity map records each decision when the operator makes it. A fresh session can then continue the conversation. Side 2 requires the two approvals: the design with the plan, and the finished program.

On side 2, the operator describes the wanted behavior and never refers to the source. Feedback takes one of two routes:

- A choice of code or design stays on side 2 and changes the plan.
- A change of behavior goes to the spec writer, by [the return path](./tests-and-the-source-run.md#the-return-path-of-a-wrong-rule). The plan changes after the specs.

The workspace is deleted only after the operator accepts the program, because a late change of behavior still needs the source side.

## The flow of the work

1. The operator and the spec writer decide each feature, and the spec writer writes the bundle in the workspace. The spec auditor judges it, and the operator approves it.
2. The operator and the build lead agree on the design, and the build lead writes the stack sheet and the plan. The reviewer judges the plan, and the operator approves both.
3. The new repository bootstraps, and it receives a copy of the specs. The workspace keeps the master.
4. A fresh test writer lands the acceptance tests and the static checks. The spec auditor runs them against the source program, and a wrong rule returns to the spec writer.
5. Fresh builders build one slice of the plan at a time, with the tests as their target. A reviewer judges each slice. After the last slice, the spec auditor closes the parity map.
6. The operator tries the program and accepts it. A closing slice adds the acceptance tests to the hooks and CI, and the close scan runs over the new repository. The plan and the workspace are deleted.

[`runbook.md`](./runbook.md) turns this flow into commands.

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
2. A spec-writer session reads `jotter` and lists its eight commands. The operator keeps six of them, changes the output of `jotter list`, and drops `jotter sync`. The session records each decision in the parity map. It then writes the bundle: an overview with the goals, the non-goals, and an inventory of seven commands, and for each domain a spec with EARS requirements and an interface contract. The bundle says `notewell` everywhere.
3. The spec auditor maps each kept or changed command to its bundle feature in the parity map. One kept command, `jotter archive`, has no bundle feature. The auditor sends the bundle back, and the spec writer adds `notewell archive` as a plain feature. The operator approves the bundle.
4. The deny-list scan over the bundle prints one match, a stray function name of the bash source in a scenario. The spec writer rewrites the scenario in behavior terms, and the scan exits 0.
5. The operator and a build-lead session agree on Rust and on one crate. The build lead writes the stack sheet and a plan of seven slices, one command per slice, with a closing slice. The operator approves both.
6. The new repository bootstraps by the Rust overlay and receives a copy of the specs, and the test writer lands the tests. Builders then build one slice after the other.
7. The operator tries `notewell` and asks for a `--json` flag. The spec writer adds the rule, the build lead adds a slice, and the operator then accepts the program.

## References

- [Clean-room design](https://en.wikipedia.org/wiki/Clean-room_design), the method and the BIOS cases.
