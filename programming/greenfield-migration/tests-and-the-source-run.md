# Tests and the Source Run

The acceptance tests and the static checks of the new project are new, and they live in the new repository. A fresh test-writer session lands them before the first build slice. Builders read them as their TDD target. Before the build starts, the spec auditor runs them once against the source program, to catch a wrong bundle.

## The tests rule

`sdd` owns the general rules of an acceptance test: what it is, how it comes from a rule, the `VERIFIES` marker, the mark of a test of unbuilt work, and the `Verify:` command. `sdd method acceptance-tests` prints them. This page adds only what a migration needs.

Nobody reuses, ports, or mirrors a test of the source project, not even one to one. Every test is new:

- It is written in the language of the new stack. A bash source with a Rust target gets Rust tests.
- It comes from the English text of the spec bundle only: a requirement, with the interface contract that it links. The overview holds no rule, so no test comes from it. Only a fact of a program that the product calls can come from [its documentation](./contamination.md#the-facts-of-an-outside-program).
- It stays at the public API line of [Spec bundle](./spec-bundle.md).

The test writer is a fresh session that never read the source. Its brief points only at the bundle and at the stack sheet.

No test captures output on the source side. A golden master or an HTTP recording of the source program would carry the source into the new repository. The snapshot tools, such as insta or ApprovalTests, still serve tests that the new project writes from the bundle.

## Tests as the TDD target

The test writer lands the tests in the new repository before the first build slice. No code exists yet, so the test writer sets the mark of unbuilt work on each test. Each builder takes one slice of the plan, removes the marks from the tests of that slice, and writes code until they pass.

Builders change nothing else in a test. For each slice, the diff of the test folder between the slice base and the slice head holds only removed marks, each on a test of this slice. The reviewer enforces this rule by reading that diff, and no hook does it. Any other change of a test goes back to the test writer through the reviewer.

## The tests of a later slice

Every test lands before the first slice. The mark keeps the test of a later slice from blocking a push, and its reason names the missing work. The reason uses the words of the specs, because the deny-list scan reads it too.

The hooks and CI of the new repository run the acceptance tests from the scaffold on, so each merged slice stays protected. Until the first slice lands, every test has a mark. `cargo nextest run` fails when it runs no test, so its command in the hooks takes `--no-tests=pass`. The first slice removes this option.

The reviewer refuses a mark on a test of the slice under review or of a merged slice. A mark on the test of a later slice is correct with its reason. The plan of the build names the slice that owns each rule ID, and the reviewer names each marked test with that slice. `sdd method acceptance-tests` states which mark can stay after the last slice.

After the operator accepts the program and before the workspace is deleted, a reviewer makes sure that no other mark is left, and runs the close scan. If the operator asks for one more slice, that slice is the last one, and the close follows it.

## One setting for the program under test

The tests take the program under test from one generic setting, which the new project also uses for its own runs. A black-box CLI test reads the binary path from an environment variable, with the build output as its default. An HTTP test reads the base URL the same way.

The setting names nothing of the source. It is the plain switch that any project offers to run its tests against an installed build.

## The source run

The spec auditor runs the new black-box tests against the source program before the build, and again when a rule changes:

1. The auditor sets the one setting from the workspace, so that it points at the source program.
2. Where the source program carries an old name, the auditor applies the name map in the workspace, for example with a wrapper script that maps each new name to its old form.
3. If the source program commands live things on the host, the wrapper starts it [in isolation](#the-isolation-of-the-source). The auditor proves the isolation before the first test.
4. The auditor writes the test of each row in the `Test` column of the parity map. A row with no test returns to the test writer, who adds the test before the first build slice, unless [only a reviewer proves its rules](#a-row-that-only-a-reviewer-proves).
5. The auditor runs the whole suite, the marked tests included. The flag is `-- --include-ignored` for `cargo test`, `--run-ignored all` for `cargo nextest run`, and `--runxfail` for `pytest`. Without it, a marked test proves nothing about the source. If the wrapper is wrong, the auditor fixes it. Each row of a kept feature that has a test must end with [one of three ways](#the-ways-of-a-kept-row): its test passes, a command shows the behavior, or the auditor compares the rule with the source by reading.
6. The auditor lists each failed test of a changed or added feature as an expected difference, by its row in the parity map. The auditor makes sure that the failure is the decided difference. A test that stops before its assertion proves neither, so [the ways](#the-ways-of-a-kept-row) judge its row. Any other failure means a wrong rule or a wrong test, or [a difference on a kept row](#a-difference-on-a-kept-row) that the operator decides. A dropped feature has no bundle feature and no test.
7. A wrong rule takes the return path below. A wrong test goes to the test writer. The auditor then runs the tests again.

The auditor never changes the source project. Nothing of the source, of the name map, or of the source run enters the bundle or the new repository.

### The isolation of the source

A source program can command live things on the host, such as sessions, services, containers, or remote systems. A test can then stop or change a thing that somebody uses. Such a source runs only in isolation, where it reaches none of these things. This rule covers each test, each command that the auditor runs on the source, and the mutation run.

The wrapper starts the source inside the isolation, so each test runs there. The auditor chooses the tool. One example is a container that holds a copy of the source, with no socket, no credential, and no network of the host.

The auditor proves the isolation before the first test of each source run:

1. With a tool of the host and without the source program, the auditor makes sure that a live thing exists, because an empty list proves nothing when nothing is live. If none exists, the auditor starts a harmless one.
2. Through the isolation of the wrapper, the auditor runs one harmless command that shows the live thing if the isolation fails, such as a command that lists it. The auditor does this for each kind of live thing that the source commands.
3. If the command shows the live thing, or fails for another reason, the isolation has no proof. The auditor fixes the wrapper and repeats the proof.

Without the proof, nothing of the source runs.

### The ways of a kept row

A test can stop before its assertion, because the isolated source cannot do a step that the test needs. If many tests share that step, the run does not reach most rows. The auditor first makes sure that the wrapper is not the cause. Then each such row of a kept feature takes one of two other ways. The auditor uses the second one only when the first one is not possible:

1. A direct command in the isolated copy of the source shows the behavior of the rule.
2. The auditor compares the rule and its test with the source by reading, and records the place in the source.

If the command or the reading shows that the source does something else than the rule, the row has [a difference](#a-difference-on-a-kept-row). If only the test is wrong, it goes to the test writer. If neither way works, the row is a finding for the operator, who decides on it before the build.

If the operator accepts the row, its `Test` cell keeps the test ID alone, or `reviewer` alone. The runner records the rule ID and the reason in `accepted-limits.md`, in the form that [Contamination](./contamination.md#the-rules-of-the-host) gives. If the rule or its test changes later, the runner removes the line, and the next source run judges the row again.

The auditor records the way in the `Test` cell of the parity map, after the test ID. The map lives only in the workspace, so the command and the place never reach the build side. The strongest way comes first:

| `Test` cell                             | Meaning                                                                                                         |
| --------------------------------------- | --------------------------------------------------------------------------------------------------------------- |
| `` `<test id>`: passed ``               | The test passed against the source program.                                                                     |
| `` `<test id>`: command `<command>` ``  | The command showed the behavior in the isolated copy.                                                           |
| `` `<test id>`: read `<path>:<line>` `` | The auditor compared the rule and the test with this place in the source.                                       |
| `` `<test id>`: expected difference ``  | The source lacks the behavior that a changed or added feature decides. A kept feature never takes this form.    |
| `` reviewer: read `<path>:<line>` ``    | Only a reviewer proves the rules of this kept row, and the auditor compared them with this place in the source. |
| `reviewer`                              | Only a reviewer proves the rules of this changed or added row. In a kept row, no way judged it yet.             |
| `` `<test id>` ``                       | No way judged the row. After the source run, this is correct only for a row that the operator accepted.         |

- The backquotes around each test ID, command, and place are part of the form. A pipe in a command is written `\|`.
- A row with several tests names them all, with a comma between them. The lowest line of the table that fits one of them counts for the row.
- If the test of a changed or added feature stops before its assertion, the auditor shows the decided difference by a command or by reading. A rule of a changed feature that the source already follows takes one of the three ways.
- When a rule or its test changes, its row goes back to the test ID alone, or to `reviewer` alone, until the next source run.

The report of the source run counts each way apart, with the command of step 20 of [`runbook.md`](./runbook.md). It never calls a row shown by a command, compared by reading, or left to a reviewer a pass. It names each accepted row apart too. A source run proves only what the test of a row covers, so it does not replace [the comparison with the source](./comparison-with-the-source.md).

A test that stopped before its assertion proved nothing about itself. It can be wrong, and then it fails in the build on correct code. The builder reports it, and it goes to the test writer as any wrong test does.

### A difference on a kept row

A rule of a kept feature can differ from the source. A failed test, a direct command, or a reading can show it, also in a row that only a reviewer proves. So can the comparison of a rule that [a look at the build possibly shaped](./roles.md#a-runner-that-is-also-the-spec-writer). The decision `kept` told the operator that the behavior stays, so the difference is a decision of the operator. The approval of the bundle does not show that the operator knew of it.

1. The auditor makes sure that the test is right. A wrong test of a rule that matches the source goes to the test writer.
2. The auditor reports each such row to the spec writer, with the behavior of the source, the behavior of the rule, and what a user notices. The report names the source, so it stays between the spec roles and the operator. No build session reads it.
3. If the rule is plainly a mistake of the spec writer, it takes [the return path](#the-return-path-of-a-wrong-rule) with no question.
4. The spec writer asks the operator once for all other rows together, with a recommendation for each:
   - If the operator wants the rule, the spec writer sets the row to `changed`, with the wanted behavior in its words. The auditor then writes `expected difference`, or another form that fits a changed row. The rule and its test stay as they are.
   - If the operator wants the behavior of the source, the rule takes the return path.

All of it ends before the first build slice. If a later source run finds such a difference during the build, it takes the same steps, and the slice that owns the rule waits.

### A row that only a reviewer proves

Some rules have the line `Verify: reviewer confirms <what>`, because no test can decide them. A row takes the word `reviewer` in the place of the test ID only when the `Verify:` line of each of its rules names a reviewer and no command. The word has no backquotes, so it differs from a test with the ID `` `reviewer` ``.

1. The auditor first judges whether a test can decide the rule. If it can, the rule returns to the spec writer, who gives it a testable `Verify:` line.
2. A row of a changed or added feature takes `reviewer` alone. For a row of a kept feature, the auditor also compares the rule with the source by reading, and records the place. If they differ, the row has [a difference](#a-difference-on-a-kept-row).
3. The reviewer of the slice that owns the rule confirms it, and names the rule ID in the verdict with what it confirmed. When the slice passes, the reviewer adds that line to `reviewed-rules.txt` of the workspace, by [Contamination](./contamination.md#the-reviewed-rules).
4. After the last slice, the auditor sets the row to `proven` only when each of its rule IDs has a line there.

A row with both kinds of rules names its tests, and the ways above judge it. Each of its reviewer rules also needs its line in `reviewed-rules.txt` before the row is `proven`.

## The return path of a wrong rule

A wrong rule takes the same path before the build and during it. A rule of a kept feature that differs from the source is wrong only when [the steps for a difference](#a-difference-on-a-kept-row) say so. A change of behavior that the operator wants on side 2 takes it too. The build lead then writes the wanted behavior in the words of the specs, and the path starts at step 2. A missing [fact of an outside program](./contamination.md#the-facts-of-an-outside-program) takes the path as a wrong rule, whichever build role finds it. The spec writer then fixes the interface contract:

1. Before the build, the spec auditor returns the failed rule to the spec writer. During the build, the builder stops and reports the rule to the reviewer, and the reviewer returns it to the spec writer. The build side sends the gap as a question: the rule ID, the open case, what a user notices, and measured facts of outside programs. It never says what the program does or what is built. A recommendation gives a reason from the side of the user.
2. The spec writer fixes the rule in the workspace. The answer comes from the source, a decision of the operator, or a common convention. "The program does it already" is no reason. The read log names the gap by its rule ID. For a change of behavior, the spec writer also records the decision in the parity map, in the same commit. If a feature or a rule ID is new or gone, the spec writer updates the feature inventory of `SPEC-program/overview.md` too. `sdd verify` and `exobrain deny-scan` pass there.
3. The runner repeats the copy of the specs and the scan of the new repository, by [`runbook.md`](./runbook.md). The repeated copy also removes a spec file that the workspace no longer holds. If `reviewed-rules.txt` has a line for the changed rule, the runner removes it.
4. The test writer fixes the test on the trunk from the new text of the rule. During the build, it also sets the mark on that test if the program cannot pass it yet. A rule that only a reviewer proves has no test to fix.
5. A fresh spec auditor asks for each rule: "Is a detail here that no decision, no source, no common convention, and no measured fact explains?" An example is a fixed order of a list that nobody asked for. The auditor judges the changed rule and each new exception of the deny list, updates its row in the parity map, takes the way out of its `Test` cell, sets the row to `open`, and repeats the source run.
6. If a rule ID is new or gone, or a merged slice holds the changed rule, the build lead updates the plan. The changed rule moves to a new slice. The reviewer judges the plan again.
7. During the build, the builder brings the new trunk into the slice branch, and continues from the new rule and the new test. The new base of the slice includes both, so the diff of the slice still holds only removed marks.

A wrong test with a correct rule goes directly to step 4 of this path. In step 5, its row loses its way too.

## An optional mutation run

A mutation run proves that a suite catches a fault. A mutation tool changes the program at one point, and a good suite fails on that change. [TestSuiteBench](https://arxiv.org/abs/2610.13065) found that agent suites written from specs are weak, so the mutation run is worth its cost on a large bundle.

- On the new project, a mutation tool of its stack runs on the new code: cargo-mutants for Rust, mutmut for Python, Stryker for JavaScript, or PIT for Java.
- In the workspace, the spec auditor can run a mutation run on the source program, beside the source run. It runs in the same [isolation](#the-isolation-of-the-source), after the same proof, because a mutant can do what the source never does. A surviving mutant names a behavior that no test checks. If a rule states the behavior, the test writer adds a test from it. If no rule states it, the spec writer adds the rule first.

## No differential run during the build

A differential run, as in Diffy or Scientist, runs the source and the new build on the same input and compares the output. The handbook runs none during the build. A builder who sees source output learns the source, and the build stops being clean. The source run of the auditor is the only run of the source program for the migration. A session can still run a tool of its host for its own work, as [The rules of the host](./contamination.md#the-rules-of-the-host) says. It happens before the build, and again when a rule changes.

## Worked scenario

The new project `notewell` is a Rust CLI. Its tests read the binary from `NOTEWELL_BIN`, with `target/debug/notewell` as the default.

1. The test writer reads the rule `notes:list-prints-one-line-per-note` and writes a test with assert_cmd that runs `notewell list` on two notes and expects two lines.
2. The spec auditor writes a wrapper `notewell` in the workspace that sets `JOTTER_DIR` from `NOTEWELL_DIR` and runs `jotter "$@"`. `jotter archive` commands a live service of the host, so the wrapper starts `jotter` in a container. A list of the services in the container does not show the live one, so the isolation has its proof.
3. The auditor runs the suite against the source:

   ```sh
   NOTEWELL_BIN="$PWD/bin/notewell" cargo test --manifest-path ../notewell/Cargo.toml --test spec_notes -- --include-ignored
   ```

4. One test fails. The source sorts the notes by title, not by id. The rule is plainly a mistake of the spec writer, who fixes it in the workspace. The runner copies the specs again, the test writer fixes the test, and that test passes.
5. The test of `notewell archive` stops before its assertion, because `jotter archive` calls that service and the container has none. The wrapper is not the cause. A direct command stops at the same call, so the auditor reads the source and records the place:

   ```text
   | `jotter list`    | kept. Origin: operator, 2027-01-04 | list notes    | `notes:list-prints-one-line-per-note` | `list_prints_one_line`: passed                | open |
   | `jotter archive` | kept. Origin: operator, 2027-01-04 | archive notes | `notes:archive-hides-a-note`          | `archive_hides_a_note`: read `src/archive:41` | open |
   ```

   The report says: one row passed by its test, none shown by a command, one compared by reading.
6. The build starts with a bundle that matches the program, and the map shows how the auditor knows it for each row.

## References

- [Roles](./roles.md) states what each role reads and writes.
- [Testing](../testing/README.md) holds the general testing shelf.
