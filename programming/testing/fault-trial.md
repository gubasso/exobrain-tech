# Prove that a test fails without the fix

A fault trial puts the old code back for one test run. The test must fail on the old code, or it does not guard the fix. This guide loses no work and adds no commit beyond the fix itself.

## Prerequisites

- The fix and its test are written, and the test passes.
- The working tree and the index hold no other uncommitted change.
- You know the command that runs this one test. The example uses pytest, `src/slug.py`, and `tests/test_slug.py`.

## Steps

1. Commit the fix together with its test. If the test file is new, run `git add tests/test_slug.py` first.

   ```sh
   git commit -m "fix(slug): return lowercase text" -- src/slug.py tests/test_slug.py
   ```

2. Make sure that nothing is uncommitted.

   ```sh
   git status --short
   ```

   Expected: no output. If a line appears, commit that work before you go on. Step 4 overwrites unstaged work in the path, and step 7 takes back whatever the index holds.

3. Run the test with the fix.

   ```sh
   pytest -q tests/test_slug.py
   ```

   ```text
   1 passed in 0.02s
   ```

4. Take the old version of the fixed file, and leave the test file alone.

   ```sh
   git restore --source=HEAD~1 -- src/slug.py
   ```

   `HEAD~1` is the commit before the fix when the fix is the last commit. Otherwise, use `<fix commit>~1`.

5. Make sure that only the working tree changed.

   ```sh
   git status --short
   ```

   Expected: one line for `src/slug.py`, with a blank first column and `M` in the second.

   The blank first column says that the index still holds the fix. Until step 7, do not stage or edit this file.

6. Run the same test again. It must fail on its own assertion.

   ```sh
   pytest -q tests/test_slug.py
   ```

   ```text
   E       AssertionError: assert 'Fault-Trial' == 'fault-trial'
   1 failed in 0.03s
   ```

   - If the test passes, it does not guard the fix. Do step 7, then correct the test and start again.
   - If the build, an import, or the setup fails, the trial proves nothing. Do step 7, then use [a case below](#when-the-old-version-does-not-fit).

7. Take the fix back from the index.

   ```sh
   git restore -- src/slug.py
   ```

8. Make sure that the fix is back.

   ```sh
   git status --short
   ```

   Expected: no output, so the file equals the committed fix. If `M` stays, repeat step 7. If `M` is in the first column, the old version is staged: run `git restore --source=HEAD --staged --worktree -- src/slug.py`.

9. Run the test one last time.

   ```sh
   pytest -q tests/test_slug.py
   ```

   ```text
   1 passed in 0.02s
   ```

## When the old version does not fit

| Case                                                                    | What to do                                                                                                                                                                                   |
| ----------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| The fix adds a file and changes a file that uses it                     | Restore only the changed file in step 4. The new file stays, and the old code does not call it.                                                                                              |
| The old code must run without the new file                              | Name both files in steps 4 and 7. Step 4 removes the new file, because the old commit does not have it, and the status shows `D` in the second column. Step 7 brings it back from the index. |
| The fix is only a new file, or the test is in the same file as the code | The old version gives a missing import or no test. In place of step 4, edit the committed file by hand and put the fault in. Step 7 removes the edit.                                        |
| The fix deletes or renames a file                                       | Step 4 brings the old path back as an untracked file, and the status shows `??`. In place of step 7, delete that path by its name. Restore the other files as usual.                         |

## When another way is better

| Way                                                                                                                         | Use it when                                                                                                                                             |
| --------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------- |
| [Write the test first](../cli-design/09-testing-and-quality/regression-safeguards.md#test-driven-development-for-ai-agents) | The fix does not exist yet. The first run of the test is then the proof, and no trial is necessary.                                                     |
| Commit the fault, then run `git revert` on that commit                                                                      | The history must show the failure. It costs two commits, and a commit hook that runs the test refuses the first one.                                    |
| A throwaway worktree: `git worktree add --detach <path> <fix commit>`                                                       | The main folder must stay as it is, for example while a server or another person uses it. Do steps 2 to 9 there, then run `git worktree remove <path>`. |
| [A mutation tool](../cli-design/09-testing-and-quality/testing-strategy.md#mutation-testing-as-quality-gate)                | The question is about the whole suite, not about one test and one fix.                                                                                  |

`git checkout <commit> -- <path>` is no substitute for step 4. It [also stages the old version](../../tools/git/README.md#take-a-file-or-path-from-another-branch), so step 7 brings the fault back in place of the fix.

## Reference

Read on 2026-12-28:

- [git restore](https://git-scm.com/docs/git-restore), on the place that it changes: "If neither option is specified, by default the working tree is restored." The two options are `--staged` and `--worktree`.
- The same page, on the source without `--source`: "If not specified, the contents are restored from `HEAD` if `--staged` is given, otherwise from the index."
- The same page, on a new file: "If a path is tracked but does not exist in the restore source, it will be removed to match the source."
- [git status](https://git-scm.com/docs/git-status), on the two columns: "X shows the status of the index and Y shows the status of the working tree."
- [git worktree](https://git-scm.com/docs/git-worktree), on `remove`: "Only clean worktrees (no untracked files and no modification in tracked files) can be removed."
- [pytest exit codes](https://docs.pytest.org/en/stable/reference/exit-codes.html): a failed test exits with 1. In a test with pytest 9.2.0, a missing import exits with 2.
