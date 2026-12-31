# Roles

A clean-room migration runs six roles, each in its own fresh agent session. A session holds one role for its whole life, so no context carries the source from one role to the next. Only the spec writer can share its session with [the runner](#a-runner-that-is-also-the-spec-writer).

The runner is the person or the session that follows [`runbook.md`](./runbook.md). Its work is not a role: it looks at the rules of the host, opens the sessions, copies the specs, scaffolds the new repository or hands the scaffold to [a separate session](#a-separate-session-for-the-scaffold), merges the slices, and keeps the queue item of the build. As the runner, it writes no spec, no test, and no feature code.

## How a session gets its role

The skill `exobrain-clean-room` holds the instructions of each role. `exobrain skill install --scope host` lands it at the host scope, so every session lists it. The brief of a session names only the role, the folder of the work, and the plan, its queue item, and the slice where there is one. Only the brief of a spec role names the source.

The skill never lands in the new repository, because its name alone tells the new project that it comes from a migration. On a host with no landing, `exobrain skill show exobrain-clean-room` prints the instructions.

## What each role reads, writes, and never touches

| Role         | Reads                                                                                                                                                                                      | Writes                                                                                                                                                                                          | Never touches                                                                                                                                                                                                                                    |
| ------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Spec writer  | The source project, the bundle, and the documentation of outside programs                                                                                                                  | The bundle, the decisions of the parity map, the name map, the first deny list, and an exception of the deny list for [an exact name](./contamination.md#allow-an-exact-name), in the workspace | The new repository, except as [a runner](#a-runner-that-is-also-the-spec-writer), the plan, and `read-log-build.md`                                                                                                                              |
| Spec auditor | The source project, the bundle, the new tests, `accepted-limits.md`, `reviewed-rules.txt`, and the documentation of outside programs                                                       | The parity map, `source-comparison.md`, the tuned deny list, the scan excludes, and the wrapper of the source run, in the workspace                                                             | The code of the new repository, and `read-log-build.md`. It reads and runs the new tests, and only runs the new program.                                                                                                                         |
| Build lead   | The bundle, the stack sheet, the new repository, and the documentation of outside programs                                                                                                 | The stack sheet, in the workspace, and the plan of the build                                                                                                                                    | The source project, `accepted-limits.md`, `source-comparison.md`, `read-log-spec.md`, every map and list of the workspace, and the specs, the tests, and the code of the new repository                                                          |
| Test writer  | The bundle, the stack sheet, and the documentation of outside programs                                                                                                                     | The acceptance tests and the static checks, in the new repository                                                                                                                               | The source project, `accepted-limits.md`, `source-comparison.md`, `read-log-spec.md`, every map and list of the workspace, and the feature code                                                                                                  |
| Builder      | The bundle, the plan, the stack sheet, the tests and the code of the new repository, and the documentation of outside programs                                                             | The code, the docs, and the decision records of one slice of the plan                                                                                                                           | The source project, `accepted-limits.md`, `source-comparison.md`, `read-log-spec.md`, the plan, and the workspace except the stack sheet and `read-log-build.md`. The test folder, except to remove the marks of its slice or to restore a test. |
| Reviewer     | The plan, the bundle, the stack sheet, the deny list with its scan excludes, the specs, the tests, the code, and the docs of the new repository, and the documentation of outside programs | A verdict on the plan and on each slice, its lines in `reviewed-rules.txt`, and its line in `read-log-build.md`                                                                                 | The source project, `accepted-limits.md`, `source-comparison.md`, `read-log-spec.md`, and every file that it judges                                                                                                                              |

An outside program is a program that the product calls, such as `git`. [The facts of an outside program](./contamination.md#the-facts-of-an-outside-program) says what the build side can read of it, and for what.

Every session adds its own line to the read log of its side in the workspace: `read-log-spec.md` for the spec writer and the spec auditor, and `read-log-build.md` for the other four roles and for [a separate session for the scaffold](#a-separate-session-for-the-scaffold). No role opens the log of the other side. [The read log](./contamination.md#the-read-log) gives the reason. The workspace is one checkout that several roles can have open, so each role commits only its own files, by path.

Each role has a scratch folder of its own, and finds its own history there and in git. The transcripts of coding agents, such as `~/.claude/projects/`, and a memory that sessions share are closed to every role, because they can hold the work of another role.

`accepted-limits.md` of the workspace is a record of the runner. No role of the build side opens it, and a migration can have none. It holds each rule of the host that shows the source and that the sessions need, and each row of the parity map that the operator accepts with no way of the source run. [The rules of the host](./contamination.md#the-rules-of-the-host) gives the form of both, and says how each role treats the rules and the tools of its host.

The bundle includes its companion files, and each role after the spec writer starts with the overview, `SPEC-program/overview.md`:

- The spec auditor compares its feature inventory with the parity map and with the rule IDs of the specs.
- The build lead takes the design from its goals and its non-goals, and the slices from its inventory.
- The test writer learns which features exist. It writes each test from a requirement and its interface contract, never from the overview.
- The builder learns what the program never does. It also reads `SPEC-program.md` with its interface contract, because each merged rule there holds for every later slice.
- The reviewer judges the plan and each slice against its goals and its non-goals. It judges the plan from the bundle of the workspace, because that copy is the master and exists before the new repository.

## A runner that is also the spec writer

One session can be both the runner and the spec writer, because it holds the conversation with the operator. The runner takes no other role. The limits of the spec writer then win over the freedom of the runner, for the rest of the session. A general rule of the host or the user, such as "read the diff before you accept a result", does not widen them. The verdict of the reviewer takes the place of that look. A spec writer that knows the code of the new repository can write what that code does, and the rule then no longer states the wanted behavior. A session that already opened such code opens a fresh spec-writer session instead. The fresh session gets the findings as rule IDs and open questions, never the report of the auditor, because that report can describe the build.

The session looks only at these parts of each landing in the new repository:

- the commit and its message
- the list of the changed files
- the results of the checks and the tests: which one passed and which one failed
- the output of the deny-list scan, which names a file, a line number, and an entry
- the verdict of the reviewer

This command prints the first two parts and no diff:

```sh
git -C ../<new-project> log --stat <slice-base>..<slice-head>
```

The session opens no diff and no file of the new repository outside `docs/specs/`. The output of a failed check can quote code, so the role that fixes the failure reads that output. There are two exceptions:

- The scaffold, before the first slice. The runner makes it from the stack sheet and the project bootstrap, and it holds no feature code. The tests are not part of it.
- The configuration of a tool that refuses a correct copied spec. The runner adds the narrowest exception there, also during the build, and the file states no behavior.

Three pieces of work go to somebody else, because they need a look at the code or the tests:

- For a scan match in a test, the spec auditor opens the line and finds its kind. For a match in the code or the docs after the scaffold, the reviewer does.
- The builder resolves a merge conflict outside `docs/specs/`.
- The report of the similarity audit shows the code of both sides. The operator, or a fresh session with no role, does the whole audit and hands back only the file names of the new project.

The session never opens the plan. It writes the queue item from the text of the build lead, and deletes the folder of the plan by its path. If a host test needs steps of the operator that stand in the folder of the plan, the build lead gives them as text too.

If the session needs a behavior of the new program, the build lead or the reviewer states it in the words of the specs. The answer is never a reason for a rule.

If the spec writer of a rule first saw code, a test, or the plan of its behavior, that look possibly shaped the rule. Code that the auditor saw does so too. A fresh spec auditor then compares the rule with the source, without the code. For a changed or added feature, it compares the rule with the decision in the parity map. A difference takes [the steps for a kept row](./tests-and-the-source-run.md#a-difference-on-a-kept-row), or [the return path](./tests-and-the-source-run.md#the-return-path-of-a-wrong-rule) if the rule is plainly a mistake.

A spec writer that opens code, a test, or the plan by mistake can go on with the other rules. It records the opened path in `read-log-spec.md`. Each rule of that behavior that somebody wrote or changed after the look goes to that fresh auditor. This path serves only a mistake inside the role. A session that opened code before it took the role opens a fresh spec writer, as above.

These limits do not bind a runner that is a person, or a session with no role. Its messages to a spec role carry no code of the new repository.

## A separate session for the scaffold

The runner can hand the scaffold of the new repository to a fresh session of its own. The session is on the build side, but it holds none of the six roles, before or after the scaffold. The skill has no instructions for it, so its brief carries the order and these limits:

- It reads the stack sheet, the [project bootstrap](../project-bootstrap/runbook.md), and what the bootstrap needs.
- It never opens the source or another closed path: `accepted-limits.md`, `source-comparison.md`, `read-log-spec.md`, and every map and list of the workspace.
- It writes the scaffold, and no spec, no test, and no feature code.
- It adds its line to the read log of the build side, by [the read log](./contamination.md#the-read-log).

## Spec writer

The spec writer holds the first conversation with the operator. It lists every source feature in plain words, and saves each decision of the operator in the parity map when it is made. It shows the behavior with examples and asks its open questions.

The spec writer turns the source into the bundle of [Spec bundle](./spec-bundle.md). It states behavior at the public API line, in the new name, with no implementation detail and no migration mark. It writes the contract of a callee before the contracts of its callers.

The workspace copy of the specs is the master until the workspace is deleted. When a source run or a build shows a wrong rule, the spec writer fixes it there, by [the return path](./tests-and-the-source-run.md#the-return-path-of-a-wrong-rule).

## Spec auditor

The spec auditor does the final review of the bundle before the operator approves it. It judges the bundle on five points:

- The comparison: two auditors read the bundle against the source in [both directions](./comparison-with-the-source.md), and the second one writes the refusal table.
- The abstraction level: each requirement states what a caller sees, never how the program works. A fact of an outside program in a contract is allowed.
- The outside programs: for each one that a contract names, the build side [can learn its facts](./contamination.md#the-facts-of-an-outside-program).
- Contamination: the deny-list scan over the bundle exits 0, and no requirement leaks a source structure.
- The source run: each rule of a kept feature matches the source program. Its new black-box test passes through the name map, or the auditor shows the rule in [another way](./tests-and-the-source-run.md#the-ways-of-a-kept-row) and reports it apart. A source that commands live things on the host runs only in [isolation](./tests-and-the-source-run.md#the-isolation-of-the-source), which the auditor proves first.

The auditor names the commit that it judged in its verdict, with [one verdict for each file](./comparison-with-the-source.md#the-verdict) and each open rule ID. The spec writer can correct the bundle during the audit, so an auditor also judges each change since that commit before the operator approves the bundle. A repair of a finding needs [a fresh judge](./comparison-with-the-source.md#the-judge-of-a-repair).

The auditor returns a wrong rule to the spec writer and a wrong test to the test writer, in the words of the specs. It also reports each [difference on a kept row](./tests-and-the-source-run.md#a-difference-on-a-kept-row) to the spec writer. It never changes the specs or the tests.

The auditor never opens the code of the new repository. If a brief or an order sends it there, it refuses and reports the order.

The auditor makes sure that the feature inventory holds each kept, changed, or added feature once, and that each rule ID of a spec is in it.

The auditor completes the parity map after the spec writer records the decisions. It names the test of each row and the way that judged it before the build, and marks each row as proven after the last slice. For a rule that [only a reviewer proves](./tests-and-the-source-run.md#a-row-that-only-a-reviewer-proves), it reads the reviewed rules. It also tunes the migration vocabulary of the deny list, judges each source name that the scan finds in the tests or in [a refused line](./contamination.md#a-refused-line) of the read log, and makes sure that each file of the scan excludes in the workspace is as sdd installed it. [Tests and the source run](./tests-and-the-source-run.md) states the source run and the optional mutation run.

## Build lead

The build lead holds the second conversation with the operator, and never reads the source. It does three things:

- Before the build, it agrees with the operator on the stack and the structure, and writes the stack sheet and the plan. No code exists before the operator approves both.
- During the build, it picks each next slice of the plan and keeps the plan current. It stops after a slice only when the operator asks for it.
- At the end, it stands by while the operator tries the program, and turns each wanted change into a new slice.

A choice of code or design changes the plan. For a change of behavior, the build lead writes the wanted behavior in the words of the specs, and hands it to the spec writer. It changes the plan after the specs. If the operator refers to the source, the build lead asks for the wanted behavior instead.

## The plan of the build

The specs say what the program does. The plan says how the build gets there: the slices, their order, and the rule IDs that each slice delivers. The builder needs that order, and the specs cannot hold it, because they state only the finished program.

- The plan refers to the specs, and the specs never refer to the plan.
- When the two disagree, the specs win. The builder follows the specs and reports the difference, and the build lead corrects the plan.
- Each line that states a behavior names its rule ID, so that the reviewer can trace it. A choice of structure comes from the stack sheet.
- Every rule ID of the specs is in exactly one slice, so that no rule is left out. When a changed rule needs a new slice, its ID moves there.
- The plan uses only the words of the new project. It says nothing of the source or of a migration.
- One plan holds the whole build, in a folder of its own. It can have several files.
- The plan is deleted when its work is merged, and the specs stay.

The runbook names the folder of the plan. That folder is outside every git repository, and it holds nothing but the plan.

The folder can lie beside other plans, with rules and a queue that they share. The other plans and their queue items can name the source, so the build side opens none of them, and never the queue. The build lead gives the text of the queue item in the words of the new project, and the runner writes it, keeps it current, and deletes it. A coding agent can load the shared rules without a request. The runner scans them for the source names before the build side opens the folder. If the scan prints a match, the operator rewords the text or moves the file out first.

## Test writer

The test writer lands the acceptance tests and the static checks in the new repository before the first build slice. It reads only the bundle, the stack sheet, and the documentation of [outside programs](./contamination.md#the-facts-of-an-outside-program). Each test names the rule ID that it checks, and it reads the program under test from the one generic setting of the new project. The test writer sets the mark of unbuilt work on [each test that the program cannot pass yet](./tests-and-the-source-run.md#the-tests-of-a-later-slice).

## Builder

A builder takes one slice of the plan, reads its rules and its tests, removes the marks from these tests, and writes code until they pass. It follows the idioms of the new stack. It never reads the source, never runs it to learn its behavior, and never changes a spec or anything else in a test. When a rule or a test looks wrong, or a fact of an outside program is missing, the builder stops and reports it to the reviewer, in the words of the specs. When the plan disagrees with the specs, the builder follows the specs and reports the difference to the build lead. After the fix, the builder brings the new trunk into the slice branch and continues.

## Reviewer

The reviewer judges the plan before the first slice and after each change of the plan. It runs `exobrain deny-scan` over the folder of the plan, and makes sure that every rule ID of the specs is in exactly one slice. It traces each behavior that the plan states to a rule ID, and each choice of structure to the stack sheet. It also reads the queue item of the build, which the runner puts in its brief.

The reviewer judges each slice and fails it on any of these findings:

- The diff of the test folder between the slice base and the slice head holds anything but removed marks, each on a test of this slice.
- A test of this slice or of a merged slice fails or has a mark.
- A mark on another test has no reason, or no later slice of the plan owns that test. `sdd method acceptance-tests` states the one exception.
- A test is a stub, or it skips itself.
- A file of the scan excludes, a license included, differs from its recorded commit.
- `exobrain deny-scan`, run from the workspace over the new repository, prints a match. If the match lies inside the name of another program or of the stack, the reviewer names it to the spec auditor and not to the builder. The slice waits for the tuned list, and the reviewer scans again.
- A behavior that the slice adds has no rule ID. The verdict lists each added behavior with the ID that it satisfies. A fact of an outside program, such as the name of its option, needs no rule ID.
- The slice holds a value of the host: a user name, a home path, a host name, or an e-mail address. The author of a commit, the line of a license, and a neutral example are allowed. The runner sees only the verdict. The hook `no-personal-path` of sdd covers a home path, and [the common hook set](../project-bootstrap/hook-sets/common.yaml) covers only secrets.
- The code or the docs do not match the bundle, or do something that the overview names as a non-goal, or do not follow the conventions of the stack sheet.

The reviewer confirms each rule of the slice that no test proves, and names its rule ID in the verdict. When the slice passes, it records them in [the reviewed rules](./contamination.md#the-reviewed-rules).

The reviewer names each marked test, with the later slice that owns it. After the operator accepts the program, a reviewer closes the build: it makes sure that no mark is left, and runs the close scan over the whole new repository.

The reviewer also receives each report of a wrong rule, a missing fact, or a wrong test from the builder. It returns a wrong rule or a missing fact to the spec writer and a wrong test to the test writer.

## Who fixes each finding

| Finding                                                                                                                                                                                                                           | Role that fixes it                                                                                                                                                                                   |
| --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| A source feature with no bundle feature, a behavior or a refusal with no rule, a requirement that states the implementation, a wrong rule, or a `Verify:` line that names only a reviewer where a test can decide the rule        | Spec writer, in the workspace                                                                                                                                                                        |
| An outside program whose facts are not in the contract, with no documentation that the build side can read                                                                                                                        | Spec writer, who adds the facts to the contract                                                                                                                                                      |
| A wrong entry of the name map                                                                                                                                                                                                     | Spec writer                                                                                                                                                                                          |
| A wrong wrapper of the source run, an isolation of the source with no proof, a word of the deny list that the new project needs, a line of the scan excludes to remove, or a new commit of a rendered file or a license to record | Spec auditor                                                                                                                                                                                         |
| A row of the parity map with no test where a test can decide the rule, a wrong test, a test that is a stub or skips itself, or a mark with no reason                                                                              | Test writer                                                                                                                                                                                          |
| A failed test of a correct rule, or code and docs that do not match the specs or the stack sheet                                                                                                                                  | Builder                                                                                                                                                                                              |
| A change of a test in a slice, other than a removed mark, or a mark that stays on a test of a built slice                                                                                                                         | Builder, who restores the test or removes the mark. If the test is wrong, the test writer changes it                                                                                                 |
| A row of the parity map that stays `open` after the last slice with no mark that can stay, or a pair above the similarity threshold                                                                                               | Build lead, who adds a slice, and then the builder                                                                                                                                                   |
| A row of a kept feature that no way of the source run shows                                                                                                                                                                       | Operator, who decides on it before the build. The runner records an accepted row in `accepted-limits.md`.                                                                                            |
| A rule of a kept feature that differs from the source, and that is not plainly a mistake                                                                                                                                          | Operator, who decides on it. The spec writer asks once for [all such rows](./tests-and-the-source-run.md#a-difference-on-a-kept-row).                                                                |
| A source feature with no decision, or a decision with no origin                                                                                                                                                                   | Spec writer, who asks the operator                                                                                                                                                                   |
| A defect of the stack sheet, a plan that disagrees with the specs, a rule ID in no slice or in two, a denied word in the plan or in its queue item, or an entry of the plan that the scan skipped                                 | Build lead                                                                                                                                                                                           |
| A behavior with no rule ID, in the plan or in the code                                                                                                                                                                            | Build lead for the plan, and builder for the code, who remove it. If the operator wants it, the spec writer adds the rule first.                                                                     |
| A behavior that the operator wants to change                                                                                                                                                                                      | Spec writer, from the words of the build lead                                                                                                                                                        |
| A word of the migration vocabulary or a source name inside the name of another program or of the stack, or a word of that vocabulary in a license that keeps its filled-in copyright line                                         | Spec auditor, who [adds an exception](./contamination.md#allow-an-exact-name). The reviewer names the match in a slice, and the runner names each other one.                                         |
| Another source name in a test                                                                                                                                                                                                     | Spec auditor, who judges it first. A name that any program can use leaves the deny list. For a distinctive one, the test writer picks another name, and never learns that the word is a source name. |
| A line of `read-log-build.md` that the deny-list scan refuses                                                                                                                                                                     | The session that wrote it, by the rules for [a refused line](./contamination.md#a-refused-line)                                                                                                      |
| Another match of the deny-list scan, or a value of the host                                                                                                                                                                       | The role that writes the file: the spec writer for a spec, the test writer for a test, the runner for the scaffold, and the builder for the code and the docs                                        |
| A defect of the scaffold, before the first slice                                                                                                                                                                                  | Runner                                                                                                                                                                                               |
| A scan that exits 2                                                                                                                                                                                                               | The role that ran it, which corrects the call                                                                                                                                                        |
| A copied spec that a hook of the new repository refuses                                                                                                                                                                           | Spec writer if the spec is wrong. If the spec is right, the runner, who adds the narrowest exception to the configuration of that tool in the new repository                                         |
| A match in a file that a tool rendered whole, or in the unchanged text of a standard license                                                                                                                                      | Runner in the scaffold, and the spec auditor later, who adds the exact path to the scan excludes                                                                                                     |
| A file of the scan excludes that changed                                                                                                                                                                                          | The role that changed it, which restores it or has its line removed                                                                                                                                  |

## Worked scenario

A builder of `notewell` finishes the slice for `notewell list` on the branch `feat/list`.

1. The reviewer, a fresh session, compares the test folder between the slice base and the slice head:

   ```sh
   git -C ../notewell diff master...feat/list -- tests/
   ```

2. The diff removes the `#[ignore]` line of a test of `notewell list` in `tests/spec_notes.rs`. It also changes an expected line of that test.
3. The reviewer fails the slice and states the finding. The builder restores the expected line and fixes the code instead.
4. The reviewer runs the diff again, and it holds only the removed mark. The tests pass, and the deny-list scan exits 0. Each `#[ignore]` that is left stands on a test of a later slice, and the reviewer names each one. The reviewer passes the slice.

## References

- [Contamination](./contamination.md) states the records that the roles keep.
- [`runbook.md`](./runbook.md) places each role in the order of the work.
