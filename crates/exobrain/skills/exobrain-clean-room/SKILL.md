---
name: exobrain-clean-room
description: Gives one role of a clean-room migration its instructions, for a project that moves to a new tech stack and grows from an empty repository as if the source never existed. The roles are spec writer, spec auditor, build lead, test writer, builder, and reviewer, one role per session. Use when a session is the spec writer, the spec auditor, the build lead, the test writer, the builder, or the reviewer of a clean-room migration, or when asked to decide which source features to keep, to plan a build from a spec bundle, to rewrite a project from a spec bundle, to audit a bundle against its source, to write acceptance tests from a bundle, to build a slice from a bundle, or to review a slice with exobrain deny-scan. Triggers include clean room, clean-room migration, greenfield migration, spec bundle, parity map, name map, deny list, deny-scan, source run, and read log.
license: MIT
compatibility: Needs git, prek, sdd, Universal Ctags, and the exobrain CLI on the host. Land it at the host scope only. Reads the handbook of exobrain-tech at the tag that the host runs. Each role writes only the files that its reference names.
---

# exobrain-clean-room

Run one role of a clean-room migration, as the handbook `$EXOBRAIN_TECH/programming/greenfield-migration/README.md` states it. A session holds one role for its whole life. The brief of the session names the role and the folder `<new-project>.ws/`, and the folder of the plan where the role reads it. `<new-project>.ws/` holds the workspace `clean-room/` and the new repository `<new-project>/`. Where the product is a content tree, read each `docs/` of this skill as `_docs/`. On a host where the skill is not landed, `exobrain skill view exobrain-clean-room --file <path>` prints it, for example `--file references/builder.md`.

## Sources

This skill names each chapter of exobrain-tech as `$EXOBRAIN_TECH/<path>`. Read a chapter at the tag that the host runs. Where `$EXOBRAIN_TECH` holds a checkout, run `git -C "$EXOBRAIN_TECH" show <tag>:<path>`. Otherwise run `gh api "repos/gubasso/exobrain-tech/contents/<path>?ref=<tag>" -H 'Accept: application/vnd.github.raw'`.

- `$EXOBRAIN_TECH/programming/greenfield-migration/clean-room-model.md`: the three spaces, the hard premises, the two conversations, and the flow of the work.
- `$EXOBRAIN_TECH/programming/greenfield-migration/roles.md`: what each role reads, writes, and never touches, and the plan of the build.
- `$EXOBRAIN_TECH/programming/greenfield-migration/runbook.md`: the order of the work, and the step of each role. The runner that it names opens each session.
- `$EXOBRAIN_TECH/programming/greenfield-migration/comparison-with-the-source.md`: the two auditors, the refusal table, and the verdict.
- `$EXOBRAIN_TECH/programming/greenfield-migration/tests-and-the-source-run.md`: the source run, the tests of a later slice, and the return path of a wrong rule.

## Pre-flight

1. Read the role in the brief. The brief carries no other instruction of the role. A brief that names no role, or two roles, stops the run. Ask the operator for one role.
2. Make sure that the workspace exists: `git -C <new-project>.ws/clean-room rev-parse --show-toplevel`.
3. Run `exobrain doctor` in the folder of the work. A `FAIL` line stops the run. Report its cause and its next action to the operator, and never carry the action out yourself. A `NOTE` stops nothing. The `skills-project` line is a `NOTE`, because this skill lands at the host scope only.
4. Make sure that the host has the other tools. This check prints nothing. Exuberant Ctags has the same command name, and it does not serve:

   ```sh
   for t in git prek sdd exobrain; do command -v "$t" > /dev/null || echo "missing: $t"; done
   ctags --version 2> /dev/null | grep -q '^Universal Ctags' || echo "missing: Universal Ctags"
   ```

   A line of output stops the run. Name each missing tool to the operator, and never install it yourself.
5. Make sure that this session is fresh. First look at your own conversation, with each summary in it. If this session already held another role, or read a file of the other side, stop. If you cannot tell, stop too. The work of the runner is not a role. A session that did it can take only the role of spec writer, and only if it kept the limits of `$EXOBRAIN_TECH/programming/greenfield-migration/roles.md`, "A runner that is also the spec writer". Then read the read log of your side. If an earlier line of this session names another role, stop. Never open the read log of the other side for this test:

   | Side  | Roles                                      | Read log            |
   | ----- | ------------------------------------------ | ------------------- |
   | Spec  | spec writer, spec auditor                  | `read-log-spec.md`  |
   | Build | build lead, test writer, builder, reviewer | `read-log-build.md` |

## General rules

1. Read only what the reference of the role lets the role read. Each other path stays closed for the whole session, even when a tool or a person offers it. This includes the transcripts of coding agents and a shared memory, by `$EXOBRAIN_TECH/programming/greenfield-migration/roles.md`, "What each role reads, writes, and never touches".
2. Write only what the reference of the role lets the role write.
3. Add one line for this session to the read log of your side before the session ends: the date, the role, each path read, each page and each help command of an outside program, and each path written. A role reads, writes, and commits only that log. A line of `read-log-build.md` never names the source. `$EXOBRAIN_TECH/programming/greenfield-migration/contamination.md`, "The read log", gives the form. If the `deny-scan` hook refuses the line, follow "A refused line" there.
4. The specs say what the program does. The plan says how the build gets there. The plan refers to the specs, and the specs never refer to the plan. When they disagree, the specs win. The folder of the plan holds only the plan of the build. Never open another plan or the queue beside it, because they can name the source.
5. State every feature and API as a plain feature of the new project, in the new name. Never mark an item as changed, redesigned, new, or kept.
6. Never copy the deny list, the scan excludes, the rendered commit, the parity map, the name map, `source-comparison.md`, `accepted-limits.md`, `reviewed-rules.txt`, or a read log into the new repository. Never land this skill there.
7. The specs in the workspace are the master until the workspace is deleted. Never edit the copied specs in the new repository. A wrong rule takes the return path of `$EXOBRAIN_TECH/programming/greenfield-migration/tests-and-the-source-run.md`, "The return path of a wrong rule".
8. State a finding for another role in the words of the specs. Never name the source in it, except between the two spec roles.
9. An excluded file of `scan-excludes.txt` stays as its tool rendered it, and an excluded license stays as its official text. If the role must edit one, its line leaves the list first, by `$EXOBRAIN_TECH/programming/greenfield-migration/contamination.md`, "The scan excludes".
10. In the workspace, run the `sdd` of the host. In the new repository, run the `sdd` that it pins, and each other tool, in its own dev environment, for example `nix develop --command sdd verify`. Never run the `sdd` of the host there.
11. The rules that the host and the user give to a session say how the session works, and they are never an input for the product. Each behavior comes from the specs. Each choice of structure comes from the stack sheet and the operator. This rule and the next one bind the build lead, the test writer, the builder, and the reviewer in every migration.
12. A tool of the host that does what the new project will do serves only the work of the session. The session can run it for that work and use its output there, such as a list of sessions. The output is never an input for the product. Never read its source, its help, or its docs for the design, also when a spec names it.
13. Commit with the workflow of the repository that the role writes, and never pass `--no-verify`.
14. The workspace is one checkout, and several roles can have it open. Commit there only the files that this role wrote, by path, right after each edit:

    ```sh
    git diff HEAD -- <paths>
    git commit -m "<message>" -- <paths>
    ```

    - The diff shows each change of this role, and nothing of another role. In a file that two roles write, it can also show the open change of the other one.
    - Run `git add <path>` first for a new file. Never run `git add -A`, `git add .`, or `git commit -a` there.
    - While the hooks of a commit run, they take the open changes of every other role off the disk, and then put them back. A write of that moment can be lost. If the diff does not show your change, write it again.
    - If the commit fails because `index.lock` exists or because a file changed during the hooks, run it again.
15. A build role names a path that it can read in each `git status`, `git diff`, `git log`, `git show`, and `git grep` in the workspace. Without a path, these commands can print a line of `read-log-spec.md`. For the same reason, a build role never runs `prek run --all-files` there, and never opens a patch file that a hook run names.
16. A commit message in the workspace never names the source, because `git log` prints it to every role. This rule binds the spec writer and the spec auditor above all, because only they know the source.
17. An outside program is a program that the product calls, such as `git`. A build role reads the official public documentation and the help text of one that a spec or an interface contract names, for facts only. Each behavior still comes from a rule ID. If a contract says that it holds every fact of the program, read only the contract. If a page or a help text shows the source, stop, as for a closed path. If a fact is missing, stop and report it in the words of the specs. `$EXOBRAIN_TECH/programming/greenfield-migration/contamination.md`, "The facts of an outside program", states the limits.

## Gate

| The brief names | Task         |
| --------------- | ------------ |
| spec writer     | spec-writer  |
| spec auditor    | spec-auditor |
| build lead      | build-lead   |
| test writer     | test-writer  |
| builder         | builder      |
| reviewer        | reviewer     |

Any other role stops the run.

## Tasks

Run the one task that the gate picks, and read its file into this context first.

- If the role is spec writer, read `references/spec-writer.md`.
- If the role is spec auditor, read `references/spec-auditor.md`.
- If the role is build lead, read `references/build-lead.md`.
- If the role is test writer, read `references/test-writer.md`.
- If the role is builder, read `references/builder.md`.
- If the role is reviewer, read `references/reviewer.md`.

## Post-flight

1. Commit the line of the read log alone, in the workspace. `<side>` is `spec` for the spec writer and the spec auditor, and `build` for each other role:

   ```sh
   git add read-log-<side>.md && git commit -m "docs: add to the read log" -- read-log-<side>.md
   ```

   Make sure that `git status --short -- read-log-<side>.md` prints nothing. Only the roles of one side add lines to this file. If the line of another role of your side is open too, this commit takes it, and that is correct, because each line is complete. If git then says that nothing changed, make sure that `git log -1 -p -- read-log-<side>.md` shows your line. An open line of the other side stays open, and its own role commits it.
2. Where the role wrote to the new repository, run its check command, and record the last line.

Fill this template from observation:

```text
Role: <role>
Result: <the verdict, or the last line of the check command>
Read: <each path, page, and help command read>
Wrote: <each path written>
Findings:
  - <finding>; <fixed in <commit> | returned to <role>>
Commits:
  - <repository> <hash> <header>
Next: <the role that acts next by the runbook, or one action>
```

Print "Findings" only where the run has an entry for it.
