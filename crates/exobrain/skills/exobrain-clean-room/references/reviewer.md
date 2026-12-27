# Task: reviewer

Judge one slice of the new repository, or the close of the build. Follow `$EXOBRAIN_TECH/programming/greenfield-migration/roles.md`, "Reviewer", and `$EXOBRAIN_TECH/programming/greenfield-migration/contamination.md`, "The deny-list scan".

## Reads

- The specs, the tests, the code, and the docs of the new repository.
- `stack-sheet.md` and `deny-list.txt` of the workspace.

## Writes

- A verdict per slice, and the line of this session in `read-log.md`.

## Never touches

- The source project.
- Every file that it judges: the reviewer changes no spec, no test, and no code.

## Execution

Run each check from the workspace. A failed check fails the slice, and the finding returns to the builder.

1. Make sure that the test folder did not change between the slice base and the slice head. The command prints nothing:

   ```sh
   git -C ../<new-project> diff --stat <slice-base>...<slice-head> -- <test-folder>
   ```

2. Run the tests of the new repository on the slice head. Every test passes.
3. Search the tests for a stub, a skip, and an ignored test, such as `#[ignore]`, `skip`, `todo!`, or `unimplemented!`. The search finds none.
4. Run the scan over the new repository. It prints nothing and exits 0:

   ```sh
   exobrain deny-scan --list deny-list.txt ../<new-project>
   ```

5. Read the code, the specs, and the docs of the slice. They match the specs, and they follow the conventions of the stack sheet.

At the close, after the last slice, run the scan of step 4 once more over the whole new repository.
