# Task: reviewer

Judge one slice of the new repository, or the close of the build. Follow `$EXOBRAIN_TECH/programming/greenfield-migration/roles.md`, "Reviewer", and `$EXOBRAIN_TECH/programming/greenfield-migration/contamination.md`, "The deny-list scan".

## Reads

- The specs, the tests, the code, and the docs of the new repository.
- `stack-sheet.md`, `deny-list.txt`, and `scan-excludes.txt` of the workspace.

## Writes

- A verdict per slice, and the line of this session in `read-log.md`.

## Never touches

- The source project.
- Every file that it judges: the reviewer changes no spec, no test, and no code.

## Execution

Check out the slice head in the new repository, and run each check from the workspace. A failed check fails the slice. `$EXOBRAIN_TECH/programming/greenfield-migration/roles.md`, "Who fixes each finding", names the role that receives the finding.

1. Make sure that the test folder did not change between the slice base and the slice head. The command prints nothing:

   ```sh
   git -C ../<new-project> diff --stat <slice-base>...<slice-head> -- <test-folder>
   ```

2. Run the acceptance tests of the new repository on the slice head. Every test of this slice and of each merged slice passes. Name each test that still fails, with the later slice that owns it. A failure that no later slice owns fails the slice. In the closing slice, every test passes.
3. Search the tests for a stub, a skip, and an ignored test, such as `#[ignore]`, `skip`, `todo!`, or `unimplemented!`. The search finds none.
4. Make sure that each excluded file is as sdd installed it. The command prints nothing:

   ```sh
   sed 's/^--exclude=//' scan-excludes.txt | while read -r f; do git show "sdd-landed:$f" | cmp -s - "../<new-project>/$f" || echo "$f"; done
   ```

5. Run the scan over the new repository. It prints nothing and exits 0:

   ```sh
   exobrain deny-scan --list deny-list.txt $(cat scan-excludes.txt) ../<new-project>
   ```

6. Read the code and the docs of the slice. They match the specs, and they follow the conventions of the stack sheet.

After the closing slice is merged, run the scan of step 5 once more over the trunk of the new repository.

### A report of the builder

When the builder reports a wrong rule or a wrong test, read the rule and the test. Return a wrong rule to the spec writer, and a wrong test with a correct rule to the test writer. Describe the gap in the words of the specs. If both are correct, return the report to the builder.
