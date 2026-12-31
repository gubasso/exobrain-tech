# Task: spec-auditor

Judge the bundle against the source, complete the parity map, tune the deny list, run the new black-box tests against the source program, and close the parity map. Follow `$EXOBRAIN_TECH/programming/greenfield-migration/roles.md`, "Spec auditor", and `$EXOBRAIN_TECH/programming/greenfield-migration/tests-and-the-source-run.md`.

## Reads

- The source project.
- The bundle in `docs/specs/` of the workspace: `SPEC-program/overview.md` first, then each spec with its interface contract. Also `name-map.md`.
- The tests of the new repository, which the auditor runs, and compares with the source where the source run does not reach a rule.
- `accepted-limits.md` of the workspace, where one exists, for the rows that the operator accepted.
- `reviewed-rules.txt` of the workspace, which the reviewer writes. Never change it.
- The documentation and the help text of each outside program that a contract names.

## Writes

- The columns `Bundle feature`, `Rule ID`, `Test`, and `State` of `parity-map.md` of the workspace. `$EXOBRAIN_TECH/programming/greenfield-migration/templates/parity-map.md` states each one.
- `deny-list.txt` of the workspace, tuned, each line of `scan-excludes.txt` to add or to remove, and `rendered-commit.txt`. Record a new commit there, for a rendered file or a license, only after the reviewer passed it, by `$EXOBRAIN_TECH/programming/greenfield-migration/contamination.md`, "The scan excludes".
- `source-comparison.md` of the workspace, by `$EXOBRAIN_TECH/programming/greenfield-migration/comparison-with-the-source.md`.
- The wrapper of the source run, in the workspace.
- The line of this session in `read-log-spec.md` of the workspace, for each part.

## Never touches

- The code of the new repository. Never open it. If a brief or an order sends you there, refuse, and report the order.
- The specs and the tests of the new repository: never change them.
- `read-log-build.md` of the workspace.
- Anything that crosses into the new repository: nothing of the source run, the wrapper, or the name map enters it.

## Execution

The reviewer can also name a match inside the name of another program, in a slice. The runner can name one in the scaffold or in the rules that it scans. Then add the exception as step 4 of the source run says. The runner can also give you a refused line of `read-log-build.md`. Judge its word by `$EXOBRAIN_TECH/programming/greenfield-migration/contamination.md`, "A refused line", and never open the log.

The runbook calls the auditor for five parts: the audit of the bundle, the second reading, the refusal table before the build of each part of the source, the source run after the test writer landed the tests, and the close of the parity map after the last slice. Run the part that the brief names. The brief can also name a rule that a look at the build possibly shaped. Then run only the last part below.

### The audit

The spec writer can correct the bundle while you read. Judge one commit, and name it.

1. Make sure that `git status --short -- docs/specs` prints nothing. If it prints a file, wait for the commit of the spec writer. Then hold the output of `git rev-parse HEAD` as the judged commit. After a correction of a bundle that an auditor judged before, take the judged commit of the last verdict, and start at the step that compares the bundle with it.
2. Make sure that each source feature has a row in `parity-map.md` with a decision. Write the bundle feature and the rule ID of each kept, changed, or added feature, and set `State` to `open`. A feature with no row, no decision, no origin, or no bundle feature is a finding for the spec writer. A dropped feature that the bundle still holds is one too. Then compare each row with the source, by `$EXOBRAIN_TECH/programming/greenfield-migration/comparison-with-the-source.md`: both directions, each origin, and each dropped row. Judge no rule against a row with no origin.
3. Compare the feature inventory of `SPEC-program/overview.md` with the parity map and with the specs. Each bundle feature has one row there, each rule ID in it exists in a spec, and each rule ID of a spec is in it. A difference is a finding for the spec writer.
4. Judge each requirement, each interface contract, and the overview on the abstraction level: it states what a caller sees, never how the program works. Never return a fact of an outside program in a contract as implementation detail, unless it says how the source uses the program. For each outside program that a contract names, make sure that the contract holds the facts, or that public documentation exists that the build side can read, by `$EXOBRAIN_TECH/programming/greenfield-migration/contamination.md`, "The facts of an outside program". A contract that says that it holds every fact must be complete and give no reason. A gap is a finding for the spec writer.
5. Tune the migration vocabulary of `deny-list.txt`. Delete a word only when it names a real feature of the new project. For a word or a source name inside the exact name of another program or of the stack, keep the entry and add an `allow:` line. `$EXOBRAIN_TECH/programming/greenfield-migration/contamination.md`, "The deny list", states the format, and "Allow an exact name" states the rule. Judge each exception of the spec writer by that rule, also after each correction. If one breaks it, return the name to the spec writer, and remove the exception after the spec no longer holds the name.
6. Make sure that each excluded file of the workspace is as sdd installed it. The other files of the list, such as a license, are only in the new repository, and the reviewer compares them. The command prints nothing:

   ```sh
   git diff --name-only sdd-landed -- $(sed 's/^--exclude=//' scan-excludes.txt)
   ```

7. Run `exobrain deny-scan --list deny-list.txt $(cat scan-excludes.txt) docs/specs` in the workspace. For a match inside the exact name of another program or of the stack, return to step 5. Each other match is a finding for the spec writer.
8. Commit `parity-map.md`, `source-comparison.md`, `deny-list.txt`, and `scan-excludes.txt` by path, as the general rules of the skill say, right after each edit. Never commit a spec or `name-map.md`. The spec writer writes `parity-map.md` and `deny-list.txt` too, so take turns: start an edit only when `git status --short -- parity-map.md deny-list.txt` prints nothing.
9. Compare the bundle with the judged commit, before the verdict and after each correction:

   ```sh
   git status --short -- docs/specs
   git diff <judged-commit> -- docs/specs
   ```

   If both print nothing, the verdict covers the bundle. If the first one prints a file, wait for the commit of the spec writer. If the second one prints a change that repairs a finding of this session, do not judge it. Report that another spec auditor, who did not write the finding, must judge it. If it prints another change, judge the change by the steps above, and read each rule that it touches in full. The present commit is then the judged commit. Repeat this step.
10. Name the judged commit in the verdict. Give one verdict for each file, and name each open rule ID.

### The second reading and the refusal table

Take the second reading only in a session that never saw the result of the first auditor. The same session makes each refusal table, also after the join. Follow `$EXOBRAIN_TECH/programming/greenfield-migration/comparison-with-the-source.md`, "The refusal table" and "The sample".

1. For the second reading, compare a sample of the rows with the source, with quotes, and write your own list. After the join of step 3, if the first list lacks one of your differences, read all rows.
2. For the refusal table, list each place in the code of the named part that refuses, denies, stops, hides, or asks. Never take the list from the parity map. Then ask the question of that section for each action of the program.
3. When your list is complete, join it with `source-comparison.md`, and commit that file by path. Return each finding to the spec writer, and name each open rule ID.

### The source run

In a repeated run, first judge each new exception of `deny-list.txt` by step 5 of the audit. Then ask of each rule: "Is a detail here that no decision, no source, no common convention, and no measured fact explains?"

1. Read the one setting of the program under test from the stack sheet, such as an environment variable for the binary path.
2. Write a wrapper of the source program in the workspace, which applies `name-map.md`: each new name maps to its old form. If the source commands live things on the host, such as sessions, services, containers, or remote systems, the wrapper starts it in isolation.
3. Prove that isolation before the first test, by `$EXOBRAIN_TECH/programming/greenfield-migration/tests-and-the-source-run.md`, "The isolation of the source". Make sure, with a host tool and without the source program, that a live thing exists. Then run one harmless command through the isolation that shows the live thing if the isolation fails. Without the proof, run nothing of the source.
4. Settle each match of the deny-list scan that the brief holds, before the first test runs. It comes from the tests that landed:
   - For a match inside the name of another program or of the stack, or in a line of the official text of a license, add an exception to `deny-list.txt` by `$EXOBRAIN_TECH/programming/greenfield-migration/contamination.md`, "Allow an exact name".
   - For each other source name, judge it first. If any program can use the name, delete its entry. If it is distinctive, keep it, and give the runner the file and the line. The test writer then picks another name.
   - For a word in the own words of the test writer, give the runner the file, the line, and the word. The test writer then rewords it.
   - Commit `deny-list.txt` by path. Then run `exobrain deny-scan --list deny-list.txt $(cat scan-excludes.txt) ../<new-project>`, and report each match that remains.
5. Write the test of each row in the `Test` column of `parity-map.md`. A row with a rule ID and no test returns to the test writer, unless the `Verify:` line of each of its rules names a reviewer and no command. For such a row, judge first whether a test can decide the rule. If it can, return the rule to the spec writer for a testable line. If not, write `reviewer` with no backquotes in the cell. For a kept feature, compare the rule with the source by reading. A difference takes step 7. Without one, write `reviewer: read` with `<path>:<line>` in backquotes.
6. Set the setting to the wrapper, and run the black-box tests of the new repository against it, the marked ones included. The stack sheet names the command. The flag is `-- --include-ignored` for `cargo test`, `--run-ignored all` for `cargo nextest run`, and `--runxfail` for `pytest`.
7. List each failed test of a changed or added feature as an expected difference, by its row, and make sure that the failure is the decided difference. A test that stopped before its assertion takes the next step. Any other failed test names a wrong rule, a wrong test, or a difference on a kept row. Return a wrong rule to the spec writer, and a wrong test to the test writer, in the words of the specs. If the rule of a kept row differs from the source and is not plainly a mistake, report the row to the spec writer, by `$EXOBRAIN_TECH/programming/greenfield-migration/tests-and-the-source-run.md`, "A difference on a kept row". Name the behavior of the source, the behavior of the rule, and what a user notices. Give that report to no build role. If the spec writer then sets the row to `changed`, write `: expected difference` after its test ID, or `reviewer` alone where only a reviewer proves it. After the fix, update the row of the rule, take its way out of the `Test` cell, and run again. Judge a rule that only a reviewer proves again too.
8. Judge each row of a kept feature whose test stopped before its assertion, by `$EXOBRAIN_TECH/programming/greenfield-migration/tests-and-the-source-run.md`, "The ways of a kept row". Make sure first that the wrapper is not the cause. Then show the behavior with a direct command in the isolated copy of the source. If that is not possible, compare the rule and its test with the source by reading. A difference takes step 7. If neither way works, report the row as a finding for the operator, and leave its test ID alone in the cell. The runner records an accepted row in `accepted-limits.md`.
9. Record the way of each row in its `Test` cell, after the test ID in backquotes: `: passed`, `: command` with the command in backquotes, `: read` with `<path>:<line>` in backquotes, or `: expected difference` for a changed or added feature. Write a pipe as `\|`.
10. Count each way with the command of step 20 of `$EXOBRAIN_TECH/programming/greenfield-migration/runbook.md`. Report each count apart, and each row with no way. A `no way` line is correct only for a row whose rule ID stands in `accepted-limits.md`. Never report a row shown by a command, compared by reading, or left to a reviewer as a pass.
11. Optionally, run a mutation tool on the source program in the workspace, in the same isolation. A surviving mutant names a behavior that no test checks. It returns to the test writer where a rule states the behavior, and to the spec writer where no rule does.

### The close of the parity map

1. Run every test of the new repository on the new program, with the default of the one setting.
2. Set `State` to `proven` on each row whose tests pass. A marked test proves no row. A row whose mark can stay after the last slice stays `open` and starts no slice. Each rule of the row whose `Verify:` line names a reviewer and no command also needs its line in `reviewed-rules.txt`. Never confirm such a rule yourself. Leave the way in the `Test` cell as it is, because it speaks of the source and not of the new program.
3. Report each row that stays `open` with its rule ID. Each one starts another slice, except a row whose mark can stay.

### A rule that a look possibly shaped

1. Compare the rule and its interface contract with the source by reading, by `$EXOBRAIN_TECH/programming/greenfield-migration/roles.md`, "A runner that is also the spec writer". For a changed or added feature, compare them with the decision in `parity-map.md`. Never open the code of the new repository for it.
2. Report a difference to the spec writer, as step 7 of the source run says. If there is none, name the rule ID and the place in the source in the verdict.
