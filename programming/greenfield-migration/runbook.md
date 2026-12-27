# Runbook: migrate a project to a new stack in a clean room

This runbook takes a source project to a new project on a new tech stack, from an empty workspace to the last build slice and the removal of the workspace. It covers the clean-room procedure only. The scaffold of the new repository follows [project bootstrap](../project-bootstrap/runbook.md), and the chapters of this shelf hold the reasons.

The steps use `<source>` for the checkout of the source project, `<new-project>` for the new name, and `<new-project>.ws/` for the folder that holds the workspace and the new repository. Each command runs in `<new-project>.ws/clean-room/` unless the step names another folder. The steps write `_docs/` for the documentation root of the `knowledge-base` profile of sdd. With the `codebase` profile, write `docs/` instead.

The runner is the person or the session that follows this runbook. It opens each role session and does each step that names no role.

## Prerequisites

- A checkout of the source project at `<source>`, which builds and runs.
- A new name for the new project, which no name-bearing item of the source uses.
- A chosen tech stack that exobrain-tech documents under `languages/` and `programming/project-bootstrap/`.
- `git`, `prek`, `sdd`, `universal-ctags`, and the `exobrain` CLI on the `PATH`, with `exobrain deny-scan`.
- The `exobrain-clean-room` skill at the host scope, which `exobrain skill install --scope host` lands.
- JPlag or Dolos on the `PATH`, when the source and the new project share a language.
- A coding agent that can open a fresh session for each role.
- An empty folder `<new-project>.ws/`.

## Steps

1. Create the clean-room workspace as a local git repository. Nobody pushes it.

   ```sh
   git init <new-project>.ws/clean-room
   ```

   Expected: `Initialized empty Git repository in .../clean-room/.git/`

2. Land an sdd instance in the workspace by the sdd-setup skill. Use the profile and the sdd version that the new repository will use.

   - Read the skill, and run it:

     ```sh
     sdd skill show sdd-setup
     ```

     Expected: `sdd verify` passes in the workspace after the skill runs.

   - Commit the landing, and tag it. The second tag marks the last copy of the specs:

     ```sh
     git add -A && git commit -m "docs: land the sdd instance" && git tag sdd-landed && git tag specs-copied
     ```

     Expected: `git tag` prints `sdd-landed` and `specs-copied`.

   - List the files that sdd installed. The scans leave them out. See [Contamination](./contamination.md#the-scan-excludes).

     ```sh
     git ls-tree -r --name-only sdd-landed | grep -vxE 'AGENTS\.md|\.pre-commit-config\.yaml|\.spec-driven-docs/manifest\.json' | sed 's/^/--exclude=/' > scan-excludes.txt
     ```

     Expected: each line of `scan-excludes.txt` is `--exclude=` with the exact path of one file.

3. Copy the templates of this shelf into the workspace.

   ```sh
   cp "$EXOBRAIN_TECH"/programming/greenfield-migration/templates/{deny-list.txt,parity-map.md,name-map.md,stack-sheet.md} .
   ```

   Expected: `ls` prints `deny-list.txt`, `name-map.md`, `parity-map.md`, and `stack-sheet.md`.

4. Append the symbols of the source to the deny list.

   ```sh
   ctags -R -f - <source> | grep -v '^!_TAG_' | cut -f1 | sort -u >> deny-list.txt
   ```

   Expected: `wc -l deny-list.txt` prints a count above the default entries of the template.

5. Append the path parts of the source to the deny list.

   ```sh
   git -C <source> ls-files | tr '/' '\n' | sort -u >> deny-list.txt
   ```

   Expected: `grep -c . deny-list.txt` grows by the count of distinct path parts.

6. Edit the deny list by hand. Add the name of the source project and each old name-bearing item. Delete each common word that every program uses, such as `main`, `run`, or `src`. Keep the migration vocabulary, and delete a word of it only when it is a real feature of the new project. See [Contamination](./contamination.md#the-deny-list).

   ```sh
   "$EDITOR" deny-list.txt
   ```

   Expected: no entry in the file is a word that the new project needs.

7. Add the published `deny-scan` hook to the workspace, over the bundle and the stack sheet. Pin the `rev` at the exobrain-tech tag that the host runs.

   - Append the hook to `.pre-commit-config.yaml`:

     ```sh
     cat >> .pre-commit-config.yaml <<EOF
       - repo: https://github.com/gubasso/exobrain-tech
         rev: <tag>
         hooks:
           - id: deny-scan
             args: [--list, deny-list.txt, $(grep '_docs/specs/' scan-excludes.txt | paste -sd,), _docs/specs, stack-sheet.md]
     EOF
     ```

   - Install the git hooks, and run the new one:

     ```sh
     prek install && prek run deny-scan --all-files
     ```

     Expected: the hook passes on the empty bundle.

8. Open a fresh spec-writer session with this brief. The session finds its skill by discovery. See [Roles](./roles.md#how-a-session-gets-its-role).

   ```text
   You are the spec writer of the clean-room migration in <new-project>.ws/. The source is <source>.
   ```

   Expected: the session writes the bundle in `_docs/specs/` from [`templates/spec-bundle.md`](./templates/spec-bundle.md), fills `name-map.md`, and adds its line to `read-log.md`. Each commit passes the `deny-scan` hook.

9. Open a fresh spec-auditor session for the audit of the bundle. It fills the columns `Source feature`, `Bundle feature`, and `Rule ID` of `parity-map.md`, and sets `State` to `open`. It judges the abstraction level and the contamination of the bundle.

   ```text
   You are the spec auditor of the clean-room migration in <new-project>.ws/. The source is <source>. Do the audit.
   ```

   Expected: every row of `parity-map.md` names a bundle feature, and the auditor accepts the bundle. If the auditor has a finding, return to step 8 with it.

10. Write the stack sheet. Fill `stack-sheet.md` with one line per exobrain-tech shelf that the new stack uses.

    ```sh
    "$EDITOR" stack-sheet.md
    ```

    Expected: each line of the sheet links a path that exists under `$EXOBRAIN_TECH`.

11. Bootstrap the new repository at `<new-project>.ws/<new-project>/` by [project bootstrap](../project-bootstrap/runbook.md) and the overlay of the language. Give the acceptance tests their own command, outside the hooks and CI. See [Tests and the source run](./tests-and-the-source-run.md#the-tests-of-a-later-slice).

    ```sh
    git init ../<new-project>
    ```

    Expected: the new repository passes its own check command, with an sdd instance and no feature code.

12. Copy the specs into the sdd instance of the new repository. The workspace copy stays the master, and nobody edits the copied specs. Never copy a map, a list, or the read log.

    - Copy each spec file that changed since the last copy:

      ```sh
      git diff --no-renames --name-only --diff-filter=d specs-copied HEAD -- _docs/specs | xargs -r cp --parents -t ../<new-project>
      ```

    - Remove each spec file that the workspace no longer holds:

      ```sh
      git diff --no-renames --name-only --diff-filter=D specs-copied HEAD -- _docs/specs | (cd ../<new-project> && xargs -r rm -f)
      ```

    - Run `sdd verify` in the new repository. If it fails on a copied spec, the spec writer fixes the spec in the workspace, and this step runs again.
    - Commit the specs to the trunk of the new repository by its workflow.
    - Mark the copy in the workspace:

      ```sh
      git tag -f specs-copied
      ```

    Expected: `sdd verify` passes in the new repository.

13. Scan the new repository for contamination.

    ```sh
    exobrain deny-scan --list deny-list.txt $(cat scan-excludes.txt) ../<new-project>
    ```

    Expected: no output, and the exit code is 0. If the scan prints a match, [Roles](./roles.md#who-fixes-each-finding) names the role that fixes it.

14. Open a fresh test-writer session. It reads only the specs and the stack sheet, and it lands the tests on the trunk before the first build slice. See [Tests and the source run](./tests-and-the-source-run.md).

    ```text
    You are the test writer of the clean-room migration in <new-project>.ws/.
    ```

    Expected: the tests of the new repository run and fail, because no feature code exists. Each test names the rule ID that it checks.

15. Open a fresh spec-auditor session for the source run. It fills the `Test` column of `parity-map.md`. It sets the one setting for the program under test to a wrapper of the source program, which applies the name map, and runs the new black-box tests.

    ```text
    You are the spec auditor of the clean-room migration in <new-project>.ws/. The source is <source>. Do the source run.
    ```

    Expected: every row of `parity-map.md` names a test, and every test passes against the source program.

    - If a row has no test, return to step 14 with the row in the words of the specs.
    - If a test fails and the rule is wrong, follow [the return path](./tests-and-the-source-run.md#the-return-path-of-a-wrong-rule).
    - If a test fails and the rule is right, return to step 14 with the test. Then run this step again.

16. Open a fresh builder session for one feature slice. It reads the specs, the stack sheet, and the tests, and it never reads the source.

    ```text
    You are the builder of the clean-room migration in <new-project>.ws/. Build the slice of these rules: <rule IDs>.
    ```

    Expected: the tests of the slice pass on the slice branch. If the builder reports a wrong rule or a wrong test, open the reviewer of step 17 for that report.

17. Open a fresh reviewer session, with the slice head checked out in the new repository. It judges the slice. See [Roles](./roles.md#reviewer).

    ```text
    You are the reviewer of the clean-room migration in <new-project>.ws/. Judge the slice <slice-base>...<slice-head>.
    ```

    - Compare the test folder between the slice base and the slice head:

      ```sh
      git -C ../<new-project> diff --stat <slice-base>...<slice-head> -- <test-folder>
      ```

      Expected: no output.

    - Run the acceptance tests of the new repository. Expected: every test of this slice and of each merged slice passes, and none is a stub, a skip, or an ignored test. The reviewer names each test that still fails with the later slice that owns it.
    - Make sure that each excluded file is as sdd installed it:

      ```sh
      sed 's/^--exclude=//' scan-excludes.txt | while read -r f; do git show "sdd-landed:$f" | cmp -s - "../<new-project>/$f" || echo "$f"; done
      ```

      Expected: no output.

    - Run the deny-list scan from the workspace:

      ```sh
      exobrain deny-scan --list deny-list.txt $(cat scan-excludes.txt) ../<new-project>
      ```

      Expected: no output, and the exit code is 0.

    If the slice fails, return to step 16 with the finding. If the finding is a wrong rule, a wrong test, or a word of the deny list, [Roles](./roles.md#who-fixes-each-finding) names the role that fixes it first.

18. Merge the slice by the workflow of the new repository. Return to step 16 for the next slice, until every planned slice is merged.

    ```sh
    git -C ../<new-project> branch --no-merged
    ```

    Expected: no output, and no planned slice is left.

19. Open a fresh spec-auditor session to close the parity map. It runs every test of the new repository on the new program, and sets the `State` of each row with passing tests to `proven`.

    ```text
    You are the spec auditor of the clean-room migration in <new-project>.ws/. Close the parity map.
    ```

    Expected: `grep -c '| open ' parity-map.md` prints `0`. If a row stays `open`, return to step 16 with a slice for its rule.

20. Run the similarity audit if the source and the new project share a language. Skip this step for a new language. See [Contamination](./contamination.md#the-similarity-audit).

    - Export the source as the old submission:

      ```sh
      mkdir -p similarity/old && git -C <source> archive --prefix=source/ HEAD | tar -x -C similarity/old
      ```

    - Export the new project as the new submission:

      ```sh
      mkdir -p similarity/new && git -C ../<new-project> archive --prefix=new/ HEAD | tar -x -C similarity/new
      ```

    - Compare the two:

      ```sh
      jplag -l <language> -new similarity/new -old similarity/old
      ```

      Expected: the report shows no pair above the threshold that the operator sets. If a pair is above it, return to step 16 with a slice that names only the files of the new project. Then continue from step 19.

21. Open a fresh builder session for the closing slice. It adds the command of the acceptance tests to the hooks and CI of the new repository.

    ```text
    You are the builder of the clean-room migration in <new-project>.ws/. Build the closing slice: add the acceptance tests to the hooks and CI.
    ```

    Expected: the hooks run every acceptance test on the slice branch, and they pass.

22. Open a fresh reviewer session for the closing slice. It repeats each check of step 17.

    ```text
    You are the reviewer of the clean-room migration in <new-project>.ws/. Judge the closing slice <slice-base>...<slice-head>.
    ```

    Expected: every test passes with no exception, and the two scan commands print nothing. If a check fails, return to step 21 with the finding.

23. Merge the closing slice by the workflow of the new repository.

    ```sh
    git -C ../<new-project> branch --no-merged
    ```

    Expected: no output.

24. Run the close scan over the whole trunk of the new repository, in the reviewer session of step 22.

    ```sh
    exobrain deny-scan --list deny-list.txt $(cat scan-excludes.txt) ../<new-project>
    ```

    Expected: no output, and the exit code is 0. If the scan prints a match, return to step 21 with the finding.

25. Delete the workspace from `<new-project>.ws/`. `rm -rf` deletes the deny list, the maps, and the read log with no prompt. Make sure that step 24 passed first.

    ```sh
    rm -rf clean-room
    ```

    Expected: no output.

26. Verify the result from `<new-project>.ws/`.

    ```sh
    ls
    ```

    Expected: only `<new-project>` remains, and its own check command passes.

## Reference

- [Clean-room model](./clean-room-model.md): the three spaces and the six steps.
- [Spec bundle](./spec-bundle.md): what the spec writer writes.
- [Tests and the source run](./tests-and-the-source-run.md): the tests rule, the source run, and the return path of a wrong rule.
- [Contamination](./contamination.md): the deny list, the maps, the read log, and the audits.
- [Roles](./roles.md): what each session reads and writes, and who fixes each finding.
