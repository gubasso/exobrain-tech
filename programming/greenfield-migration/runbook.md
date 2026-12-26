# Runbook: migrate a project to a new stack in a clean room

This runbook takes a source project to a new project on a new tech stack, from an empty workspace to the last build slice and the removal of the workspace. It covers the clean-room procedure only. The scaffold of the new repository follows [project bootstrap](../project-bootstrap/runbook.md), and the chapters of this shelf hold the reasons.

The steps use `<source>` for the checkout of the source project, `<new-project>` for the new name, and `<new-project>.ws/` for the folder that holds the workspace and the new repository. Each command runs in `<new-project>.ws/clean-room/` unless the step names another folder.

## Prerequisites

- A checkout of the source project at `<source>`, which builds and runs.
- A new name for the new project, which no name-bearing item of the source uses.
- A chosen tech stack that exobrain-tech documents under `languages/` and `programming/project-bootstrap/`.
- `git`, `prek`, `sdd`, `universal-ctags`, and the `exobrain` CLI on the `PATH`, with `exobrain deny-scan` and the `exobrain-clean-room` skill.
- JPlag or Dolos on the `PATH`, when the source and the new project share a language.
- A coding agent that can open a fresh session for each role.
- An empty folder `<new-project>.ws/`.

## Steps

1. Create the clean-room workspace as a local git repository. Nobody pushes it.

   ```sh
   git init <new-project>.ws/clean-room
   ```

   Expected: `Initialized empty Git repository in .../clean-room/.git/`

2. Land an sdd instance in the workspace by the sdd-setup skill.

   ```sh
   sdd skill show sdd-setup
   ```

   Expected: `sdd verify` passes in the workspace after the skill runs.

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

7. Write `.pre-commit-config.yaml` in the workspace with the published `deny-scan` hook, over the bundle and the stack sheet. Pin the `rev` at the exobrain-tech tag that the host runs.

   ```yaml
   repos:
     - repo: https://github.com/gubasso/exobrain-tech
       rev: <tag>
       hooks:
         - id: deny-scan
           args: [--list, deny-list.txt, _docs/specs, stack-sheet.md]
   ```

   Expected: `prek run deny-scan --all-files` passes on the empty bundle.

8. Open a fresh spec-writer session, and give it the spec-writer role of the skill.

   ```sh
   exobrain skill show exobrain-clean-room
   ```

   Expected: the session writes the bundle in `_docs/specs/` from [`templates/spec-bundle.md`](./templates/spec-bundle.md), fills `name-map.md`, and adds its line to `read-log.md`. Each commit passes the `deny-scan` hook.

9. Open a fresh spec-auditor session, and give it the spec-auditor role. It fills `parity-map.md` and judges the abstraction level and the contamination of the bundle.

   ```sh
   exobrain skill show exobrain-clean-room
   ```

   Expected: every row of `parity-map.md` names a bundle feature. If a row has none, return to step 8 with the finding.

10. Write the stack sheet. Fill `stack-sheet.md` with one line per exobrain-tech shelf that the new stack uses.

    ```sh
    "$EDITOR" stack-sheet.md
    ```

    Expected: each line of the sheet links a path that exists under `$EXOBRAIN_TECH`.

11. Bootstrap the new repository at `<new-project>.ws/<new-project>/` by [project bootstrap](../project-bootstrap/runbook.md) and the overlay of the language.

    ```sh
    git init ../<new-project>
    ```

    Expected: the new repository passes its own check command, with an sdd instance and no feature code.

12. Move the specs into the sdd instance of the new repository, in the new name and the new vocabulary. Copy only the specs and their companion folders, never a map, a list, or the read log.

    ```sh
    cp -r _docs/specs/. ../<new-project>/_docs/specs/
    ```

    Expected: `sdd verify` passes in the new repository.

13. Scan the new repository for contamination.

    ```sh
    exobrain deny-scan --list deny-list.txt ../<new-project>
    ```

    Expected: no output, and the exit code is 0.

14. Open a fresh test-writer session, and give it the test-writer role. It reads only the specs and the stack sheet, and it lands the tests before the first build slice. See [Tests and the source run](./tests-and-the-source-run.md).

    ```sh
    exobrain skill show exobrain-clean-room
    ```

    Expected: the tests of the new repository run and fail, because no feature code exists. Each test names the rule ID that it checks.

15. Open a fresh spec-auditor session for the source run. It sets the one setting for the program under test to a wrapper of the source program, which applies the name map, and runs the new black-box tests.

    ```sh
    exobrain skill show exobrain-clean-room
    ```

    Expected: every test passes against the source program. If a test fails, fix the rule and its test first, and run this step again.

16. Open a fresh builder session for one feature slice, and give it the builder role. It reads the specs, the stack sheet, and the tests, and it never reads the source.

    ```sh
    exobrain skill show exobrain-clean-room
    ```

    Expected: the tests of the slice pass on the slice branch.

17. Open a fresh reviewer session, and give it the reviewer role. It judges the slice. See [Roles](./roles.md#reviewer).

    - Compare the test folder between the slice base and the slice head:

      ```sh
      git -C ../<new-project> diff --stat <slice-base>...<slice-head> -- <test-folder>
      ```

      Expected: no output.

    - Run the tests of the new repository. Expected: every test passes, and none is a stub, a skip, or an ignored test.
    - Run the deny-list scan from the workspace:

      ```sh
      exobrain deny-scan --list deny-list.txt ../<new-project>
      ```

      Expected: no output, and the exit code is 0.

    If a check fails, the slice returns to step 16 with the finding.

18. Merge the slice by the workflow of the new repository. Return to step 16 for the next slice, until every row of `parity-map.md` names a passing test.

    ```sh
    grep -c '| open ' parity-map.md
    ```

    Expected: `0`.

19. Run the similarity audit if the source and the new project share a language. Skip this step for a new language. See [Contamination](./contamination.md#the-similarity-audit).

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

      Expected: the report shows no pair above the threshold that the operator sets.

20. Run the close scan over the whole new repository.

    ```sh
    exobrain deny-scan --list deny-list.txt ../<new-project>
    ```

    Expected: no output, and the exit code is 0.

21. Delete the workspace from `<new-project>.ws/`. `rm -rf` deletes the deny list, the maps, and the read log with no prompt. Make sure that step 20 passed first.

    ```sh
    rm -rf clean-room
    ```

    Expected: no output.

22. Verify the result from `<new-project>.ws/`.

    ```sh
    ls
    ```

    Expected: only `<new-project>` remains, and its own check command passes.

## Reference

- [Clean-room model](./clean-room-model.md): the three spaces and the six steps.
- [Spec bundle](./spec-bundle.md): what the spec writer writes.
- [Tests and the source run](./tests-and-the-source-run.md): the tests rule and the source run.
- [Contamination](./contamination.md): the deny list, the maps, the read log, and the audits.
- [Roles](./roles.md): what each session reads and writes.
