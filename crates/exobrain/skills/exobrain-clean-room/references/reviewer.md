# Task: reviewer

Judge the plan of the build, one slice of the new repository, or the close of the build. Follow `$EXOBRAIN_TECH/programming/greenfield-migration/roles.md`, "Reviewer", and `$EXOBRAIN_TECH/programming/greenfield-migration/contamination.md`, "The deny-list scan".

## Reads

- For the plan, the bundle in `docs/specs/` of the workspace, because that copy is the master and exists before the new repository.
- For a slice, the specs, the tests, the code, and the docs of the new repository.
- `SPEC-program/overview.md` of either copy first, for the goals, the non-goals, and the feature inventory. Then each spec with its interface contract.
- The plan of the build, in the folder that the brief names, and the text of its queue item, where the brief holds one.
- `stack-sheet.md`, `deny-list.txt`, `scan-excludes.txt`, and `rendered-commit.txt` of the workspace. If the workspace holds `scan-excludes-new.txt`, the new repository landed another version of sdd. Then read that list for the new repository, and compare by `$EXOBRAIN_TECH/programming/greenfield-migration/contamination.md`, "Two versions of sdd".
- The official public documentation and the help text of each outside program that a spec or an interface contract names, for facts only, by general rule 17 of the skill.

## Writes

- A verdict on the plan and on each slice, and the line of this session in `read-log-build.md`.
- One line in `reviewed-rules.txt` of the workspace for each rule that no test proves, when its slice passes.

## Never touches

- The source project.
- `accepted-limits.md` and `source-comparison.md` of the workspace, where they exist.
- `read-log-spec.md` of the workspace. It names the source.
- The other plans beside the plan of the build, and the queue. They can name the source.
- Every file that it judges: the reviewer changes no spec, no plan, no test, and no code.

## Execution

Run the part that the brief names.

### The plan

Judge the plan before the first slice and after each change of the plan. A finding returns to the build lead.

1. Scan the plan from the workspace. Name only the folder of the plan, never the folder above it. The scan reads the whole folder, because it lies outside every git repository. It prints nothing and exits 0. Exit code 2 means that the scan did not run. A skipped line names an entry that the scan did not read, and it is a finding:

   ```sh
   exobrain deny-scan --list deny-list.txt <plan-folder>
   ```

2. Compare the rule IDs of the specs with the rule IDs of the slices, by the command of the runbook. Every rule ID is in exactly one slice.
3. Compare the plan with the overview. Together, the slices serve each goal, and no slice does what a non-goal names.
4. Trace each behavior that the plan states to the rule ID that its line names, and read that rule. Trace each choice of structure to the stack sheet. A fact of an outside program needs no rule ID. A behavior with no rule ID is a finding, also when the scan prints nothing.
5. Read the plan and the queue item in the brief. Each uses only the words of the new project, and says nothing of a source or of a migration.

### A slice

Check out the slice head in the new repository, and run each check from the workspace. A failed check fails the slice. `$EXOBRAIN_TECH/programming/greenfield-migration/roles.md`, "Who fixes each finding", names the role that receives the finding.

1. Read the diff of the test folder between the slice base and the slice head. It adds no line, and each line that it removes belongs to the mark of a test of this slice. Any other change of a test fails the slice, and a wrong test goes to the test writer. The command:

   ```sh
   git -C ../<new-project> diff <slice-base>...<slice-head> -- <test-folder>
   ```

2. Run the acceptance tests of the new repository on the slice head. Every test of this slice and of each merged slice passes, and none of them has a mark. A mark on the test of a later slice is correct with its reason. Name each marked test, with the later slice of the plan that owns its rule ID. A mark that no later slice owns fails the slice, apart from the exception in `sdd method acceptance-tests`.
3. Search the tests for a stub and for a test that skips itself, such as `todo!`, `unimplemented!`, or an early return. The search finds none. A test or a helper that touches a process, a file, or a service that the test did not start or create fails the slice.
4. Make sure that no excluded file changed since its recorded commit. The list holds files that a tool rendered whole, and each license with its unchanged official text. The command prints nothing. If a tool rendered a listed file again, the command prints only files of that tool. Then run the check of the tool. If the slice replaced a license, the command prints only the license. Then compare it with the official text. Read the diff where `$EXOBRAIN_TECH/programming/greenfield-migration/contamination.md`, "The scan excludes", says so. The command:

   ```sh
   sed 's/^--exclude=//' scan-excludes.txt | while read -r f; do { git show "sdd-landed:$f" 2>/dev/null || git -C ../<new-project> show "$(cat rendered-commit.txt):$f"; } | cmp -s - "../<new-project>/$f" || echo "$f"; done
   ```

5. Run the scan over the new repository. It prints nothing and exits 0. If a match lies inside the name of another program or of the stack, name it to the spec auditor, and not to the builder. After the auditor tuned the list, scan again. A denied word in the words of the builder returns to the builder. The command:

   ```sh
   exobrain deny-scan --list deny-list.txt $(cat scan-excludes.txt) ../<new-project>
   ```

6. List each behavior that the slice adds, with the rule ID that it satisfies, and put the list in the verdict. Read the diff for a command, a flag, an output, a file, a default, and an error that a caller sees. A behavior with no rule ID is a finding, also when the scan prints nothing. A choice of structure traces to the stack sheet. A fact of an outside program, such as the name of its option, needs no rule ID, and the behavior that uses it does.
7. Confirm each rule of the slice whose `Verify:` line names a reviewer and no command. Name its rule ID in the verdict, with what you confirmed. If the slice passes, add one line per rule to `reviewed-rules.txt`, in the form of `$EXOBRAIN_TECH/programming/greenfield-migration/contamination.md`, "The reviewed rules", and commit that file by path. If you cannot confirm the rule, the slice fails.
8. Search the diff and the commits of the slice for a value of the host: a user name, a home path, a host name, or an e-mail address. The author of a commit, the line of a license, and a neutral example are allowed. Give the runner only the verdict.
9. Read the code and the docs of the slice. They match the specs and the interface contracts, they do nothing that the overview names as a non-goal, and they follow the conventions of the stack sheet.

### The close of the build

Close the build after the operator accepts the program and before the workspace is deleted. Read the trunk of the new repository. A failed check starts another slice, and the close then runs again.

1. Search the tests for the mark that the stack sheet names. The search finds none, apart from the exception in `sdd method acceptance-tests`.
2. Run the scan of step 5 of a slice once more.

### A report of the builder

When the builder reports a wrong rule, a missing fact of an outside program, or a wrong test, read the rule and the test. Return a wrong rule or a missing fact to the spec writer, and a wrong test with a correct rule to the test writer. Send the gap as a question, by `$EXOBRAIN_TECH/programming/greenfield-migration/tests-and-the-source-run.md`, "The return path of a wrong rule". Never say what the program does or what is built. If both are correct, return the report to the builder.
