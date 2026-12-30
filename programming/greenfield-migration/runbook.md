# Runbook: migrate a project to a new stack in a clean room

This runbook takes a source project to a new project on a new tech stack, from an empty clean-room workspace to the last build slice and the removal of the workspace. It covers the clean-room procedure only. The scaffold of the new repository follows [project bootstrap](../project-bootstrap/runbook.md), and the chapters of this shelf hold the reasons.

The steps use `<source>` for the checkout of the source project, `<new-project>` for the new name, and `<new-project>.ws/` for the folder that holds the workspace and the new repository. Each command runs in `<new-project>.ws/clean-room/` unless the step names another folder. The steps use the `codebase` profile of sdd and its documentation root `docs/`: only a project whose product is a content tree takes `knowledge-base` and `_docs/`.

The steps use `<source-paths>` for the paths of the source that the migration covers, relative to `<source>`. Write `.` for the whole source, or a list such as `app docs/guide.md`. If it is not `.`, name the paths in the brief of each spec role too.

The steps use `<plan-folder>` for `<new-project>.ws/_pending-plans/<plan>/`, the one folder that holds only the plan of the build. `<plan>` is a short name that no other plan uses, such as `build-<new-project>`. Write `<source>`, `<new-project>.ws/`, and `<plan-folder>` as full paths, because the steps and the sessions run in different folders.

`_pending-plans/` is a permanent folder of the project. It can hold its own `AGENTS.md`, a queue, and other plans, and no step changes or deletes them, except the queue item of the build and each line that names it.

Warning: this location of the plan is temporary. A proper place or tool will replace it, and this page is the only one that names it.

The runner is the person or the session that follows this runbook. It opens each role session and does each step that names no role. A session can be both the runner and the spec writer. It then does the work of each spec-writer session itself, and keeps [its limits](./roles.md#a-runner-that-is-also-the-spec-writer) in every step. The operator is the person who owns the new project and makes its decisions.

## Prerequisites

- A checkout of the source project at `<source>`, which builds and runs.
- The name and the email address that the commits of the new project carry.
- A new name for the new project, which no name-bearing item of the source uses.
- A tech stack for the new project that exobrain-tech documents under `languages/` and `programming/project-bootstrap/`.
- The host tools `git`, `prek`, `curl`, `sdd` 0.20.2 or newer, Universal Ctags, and `exobrain` 4.0.0 or newer. Exuberant Ctags has the same command name, `ctags`, and it does not serve. This check prints nothing:

  ```sh
  for t in git prek curl sdd exobrain; do command -v "$t" > /dev/null || echo "missing: $t"; done
  printf '%s\n' 4.0.0 "$(exobrain --version 2> /dev/null | cut -d' ' -f2)" | sort -CV || echo "missing: exobrain 4.0.0 or newer"
  ctags --version 2> /dev/null | grep -q '^Universal Ctags' || echo "missing: Universal Ctags"
  ```

  If it prints a line, stop, and install the tool that the line names.
- The setup that `exobrain doctor` checks. It exits 0, and the lines `source-checkout`, `source-tag`, and `skills-host` say `OK`. Set `EXOBRAIN_TECH` to a checkout of exobrain-tech for the first two. Land the `exobrain-clean-room` skill with `exobrain skill install --scope host` for the third. The line `skills-project` says `NOTE`, because the skill never lands in a project.
- JPlag, only when the source and the new project share a language. See [Contamination](./contamination.md#get-jplag).
- A coding agent that can open a fresh session for each role.
- A folder `<new-project>.ws/` that lies outside every git repository. It is empty, or it holds only these folders:
  - `clean-room/`, empty
  - `<new-project>/`, empty, or a git repository with no commit and no other file
  - `_pending-plans/`, empty or with its own files

  If the sessions run in a sandbox that opens only existing folders, create all three before the start:

  ```sh
  mkdir -p <new-project>.ws/{clean-room,<new-project>,_pending-plans}
  ```

  This check prints nothing:

  ```sh
  git -C <new-project>.ws rev-parse --show-toplevel 2> /dev/null
  find <new-project>.ws -mindepth 1 -maxdepth 2 -not -path '*/_pending-plans*' -not -path '*/clean-room' -not -path '*/<new-project>' -not -path '*/<new-project>/.git'
  git -C <new-project>.ws/<new-project> rev-parse --quiet --verify HEAD 2> /dev/null
  ```

  If it prints a path, stop. The folder lies in a repository, or it holds files that the steps do not expect. If it prints a commit, stop too. The new repository must start with no commit.

## Steps

1. Create the clean-room workspace as a local git repository. Nobody pushes it.

   - Create the repository. The command also accepts an existing empty folder:

     ```sh
     git init <new-project>.ws/clean-room
     ```

     Expected: `Initialized empty Git repository in .../clean-room/.git/`. If it prints `Reinitialized existing Git repository`, the folder was not empty. Return to the prerequisites.

   - Set the commit identity of the repository. Without one, each commit fails on a host that has no global identity:

     ```sh
     git config user.name "<name>" && git config user.email "<email>"
     ```

     Expected: `git config --get-regexp '^user\.'` prints both values.

2. Land an sdd instance in the workspace by the sdd-setup skill. Use the profile that the new repository will use. The workspace takes the version of the `sdd` of the host.

   - Read the skill:

     ```sh
     sdd skill show sdd-setup
     ```

     Expected: the instructions of the skill.

   - Run the skill with its flag `--no-plan`. The order to follow this runbook is the confirmation that the skill asks for, for its plan and for each task. A failed probe or a refusal of `sdd` still stops the run. Render a stage, and preview the landing:

     ```sh
     sdd stage --target . --profile codebase --docs-scratch none --writing-style builtin
     sdd init --stage <stage-root> --dry-run
     ```

     Expected: the first command prints `<stage-root>`, a folder outside the workspace. The second one lists the files to write, and `git status --short` prints nothing. Without `--dry-run`, `sdd init` writes at once in an empty repository.

   - Apply the landing:

     ```sh
     sdd init --stage <stage-root> --apply && sdd verify
     ```

     Expected: a line that starts with `OK`. Then finish the post-flight of the skill, which removes the stage.

   - Commit the landing, and tag it. The second tag marks the last copy of the specs:

     ```sh
     git add -A && git commit -m "docs: land the sdd instance" && git tag sdd-landed && git tag specs-copied
     ```

     Expected: `git tag` prints `sdd-landed` and `specs-copied`. If the commit fails with `Author identity unknown`, return to step 1.

   - List the files that sdd installed. The scans leave them out. See [Contamination](./contamination.md#the-scan-excludes).

     ```sh
     git rev-parse --verify refs/tags/sdd-landed > /dev/null && git ls-tree -r --name-only sdd-landed | grep -vxE 'AGENTS\.md|\.markdownlint-cli2\.jsonc|\.pre-commit-config\.yaml|\.spec-driven-docs/manifest\.json' | sed 's/^/--exclude=/' > scan-excludes.txt
     ```

     Expected: `wc -l scan-excludes.txt` prints a count above 0, and each line is `--exclude=` with the exact path of one file. If the command prints `fatal: Needed a single revision`, the tag does not exist. Return to the commit of the landing.

3. Copy the templates of this shelf into the workspace.

   - Copy the records:

     ```sh
     cp "$EXOBRAIN_TECH"/programming/greenfield-migration/templates/{deny-list.txt,parity-map.md,name-map.md,stack-sheet.md} .
     ```

     Expected: `ls` also prints `deny-list.txt`, `name-map.md`, `parity-map.md`, and `stack-sheet.md`.

   - Create the two read logs, one for each side, and the file of the reviewed rules. The hook of step 7 fails on a path that does not exist:

     ```sh
     touch read-log-build.md read-log-spec.md reviewed-rules.txt
     ```

     Expected: `ls` also prints `read-log-build.md`, `read-log-spec.md`, and `reviewed-rules.txt`. See [the read log](./contamination.md#the-read-log) and [the reviewed rules](./contamination.md#the-reviewed-rules).

   - Take the records out of the Markdown linter of the workspace. Their long lines and their placeholders fail its default rules. `accepted-limits.md` and `source-comparison.md` do not exist yet:

     ```sh
     sed -i 's|^  "ignores": \[$|&\n    "accepted-limits.md",\n    "name-map.md",\n    "parity-map.md",\n    "read-log-build.md",\n    "read-log-spec.md",\n    "source-comparison.md",\n    "stack-sheet.md",|' .markdownlint-cli2.jsonc
     ```

     Expected: `git diff --stat` prints `.markdownlint-cli2.jsonc` with 7 insertions. From now on, `sdd verify` prints this line before its `OK` line, and that is correct:

     ```text
     DRIFT adopted file requires reconciliation: .markdownlint-cli2.jsonc
     ```

4. Append the symbols of the source to the deny list. `<languages>` is the list of the programming languages of the source, such as `Sh,Python`, with the names that `ctags --list-languages` prints. Leave out Markdown, JSON, and other text formats, because their headings and keys are not symbols.

   ```sh
   git -C <source> ls-files -z --error-unmatch -- <source-paths> | tr '\0' '\n' | (cd <source> && ctags --languages=<languages> -f - -L -) | grep -v '^!_TAG_' | cut -f1 | sort -u >> deny-list.txt
   ```

   Expected: `wc -l deny-list.txt` prints a count above the default entries of the template. If the command prints `did not match any file`, `Unknown language`, or `cannot open input file`, correct the paths or the languages. Then copy the template again, and repeat this step.

5. Append the path parts of the source to the deny list.

   ```sh
   git -C <source> ls-files -z --error-unmatch -- <source-paths> | tr '\0/' '\n\n' | sort -u >> deny-list.txt
   ```

   Expected: `grep -c . deny-list.txt` grows by the count of distinct path parts.

6. Tune the deny list. Keep each distinctive name, and delete each name that any program can use. Keep the line `# Source names` in its place, with every source name below it, because some scans read only the part below it. Never sort the file. See [Contamination](./contamination.md#tune-a-long-deny-list).

   - Write the candidates for deletion to a file: the names of one plain word, and the names of test functions.

     ```sh
     sed '1,/^# Source names/d; /^ *\(#\|allow:\)/Id' deny-list.txt | grep -xE '[._]*([[:upper:]]?[[:lower:]]+|[[:upper:]]+|[0-9]+)([.][[:alnum:]]+)*|[Tt]est[[:upper:]_].*|.*_test' > common-names.txt
     ```

     Expected: `common-names.txt` holds names such as `run`, `src`, `README.md`, and `test_adds_a_note`, and no exception.

   - Rescue the distinctive names. Delete from `common-names.txt` each name that only the source uses, such as its own name:

     ```sh
     "$EDITOR" common-names.txt
     ```

     Expected: every name that remains in the file is common.

   - Delete the common names from the deny list. The command keeps the migration vocabulary and each exception:

     ```sh
     awk 'FILENAME == ARGV[1] { common[$0]; next } /^# Source names/ { names = 1 } !(names && $0 in common)' common-names.txt deny-list.txt > deny-list.new && mv deny-list.new deny-list.txt && rm common-names.txt
     ```

     Expected: `wc -l deny-list.txt` prints a smaller count.

   - Add the name of the source project and each old name-bearing item, below the line `# Source names`. If a longer common word contains a short source name, replace its plain line with `word:<name>`. The short name stays in the list. If the name under an exception is gone, delete the exception and its comment too. Delete a word of the migration vocabulary only when it is a real feature of the new project.

     ```sh
     "$EDITOR" deny-list.txt
     ```

     Expected: the list holds the name of the source.

   - Make sure that no source name is above the line `# Source names`:

     ```sh
     diff <(sed '/^# Source names/q' "$EXOBRAIN_TECH"/programming/greenfield-migration/templates/deny-list.txt) <(sed '/^# Source names/q' deny-list.txt)
     ```

     Expected: no output, or only the words of the migration vocabulary that you deleted or added, and the exceptions for a word of that vocabulary with their comments. If a line that starts with `>` holds a source name, move the name below the line. Move an exception for a source name, with its comment, directly above that name. If the output shows most of the file, restore the line `# Source names` to its place.

   - Find the common names that remain. Scan the shelf of the new language, which holds ordinary text of the new stack:

     ```sh
     exobrain deny-scan --list <(sed '1,/^# Source names/d' deny-list.txt) "$EXOBRAIN_TECH"/languages/<language> | sed 's/.*: //' | sort | uniq -c | sort -rn
     ```

     Expected: no output. For each name that it prints, delete the entry, or give a short source name the form `word:<name>`. Then run the scan again. An entry can stay when the shelf names the source itself, or when the match lies inside the exact name of another program. If a later scan reports that name, the spec auditor [adds an exception](./contamination.md#allow-an-exact-name).

7. Add the published `deny-scan` hook to the workspace, over the bundle, the stack sheet, the read log of the build side, and the reviewed rules. Pin the `rev` at the exobrain-tech tag that the host runs.

   - Append the hook to `.pre-commit-config.yaml`:

     ```sh
     cat >> .pre-commit-config.yaml <<EOF
       - repo: https://github.com/gubasso/exobrain-tech
         rev: <tag>
         hooks:
           - id: deny-scan
             args: [--list, deny-list.txt, $(grep 'docs/specs/' scan-excludes.txt | paste -sd,), docs/specs, stack-sheet.md, read-log-build.md, reviewed-rules.txt]
     EOF
     ```

   - Install the git hooks, and run the new one:

     ```sh
     prek install && prek run deny-scan --all-files
     ```

     Expected: the hook passes on the empty bundle.

   - Commit the records and the hook:

     ```sh
     git add -A && git commit -m "chore: add the records of the scans"
     ```

     Expected: no hook fails, and `git status --short` prints nothing.

8. Open a fresh spec-writer session for the first conversation. The session finds its skill by discovery. See [Roles](./roles.md#how-a-session-gets-its-role).

   ```text
   You are the spec writer of the clean-room migration in <new-project>.ws/. The source is <source>. Start with the inventory.
   ```

   The spec writer lists every feature of the source in plain words. The operator decides in the conversation what to keep, change, drop, or add. The conversation is free. See [Clean-room model](./clean-room-model.md#the-two-conversations).

   Expected: each feature has a row in `parity-map.md` with its `Source feature` and its `Decision`, which names its origin. The spec writer saves each decision when the operator makes it.

   - Count the features with no decision:

     ```sh
     grep -cE '[^\\]\| *undecided *\|' parity-map.md
     ```

     Expected: `0`.

   - Find each broken row. A pipe inside a cell is written `\|`:

     ```sh
     sed 's/\\|//g' parity-map.md | awk -F'|' '/^\|/ && NF != 8 { print NR ": " $0 }'
     ```

     Expected: no output. If it prints a row, the spec writer escapes the pipes of its cells.

9. Write the specs in the same conversation. A fresh spec-writer session can continue from `parity-map.md`.

   ```text
   You are the spec writer of the clean-room migration in <new-project>.ws/. The source is <source>. Continue with the specs.
   ```

   The spec writer copies the spec templates, and fills them. It never copies one over a file that exists:

   - Copy the spec of the whole program, with its overview:

     ```sh
     [ -e docs/specs/SPEC-program.md ] || cp -r "$EXOBRAIN_TECH"/programming/greenfield-migration/templates/specs/SPEC-program{.md,} docs/specs/
     ```

     Expected: `ls docs/specs/SPEC-program` prints `overview.md`.

   - Copy the spec of each domain. `program` is the name of the spec above, so no domain takes it:

     ```sh
     [ -e docs/specs/SPEC-<domain>.md ] || cp "$EXOBRAIN_TECH"/programming/greenfield-migration/templates/specs/SPEC-domain.md docs/specs/SPEC-<domain>.md
     ```

   - Write the skeleton of the interface contract of each spec with a public interface, `SPEC-program.md` included. `<domain>` is then `program`:

     `````sh
     mkdir -p docs/specs/SPEC-<domain> && [ -s docs/specs/SPEC-<domain>/interface-contract.md ] || sdd template interface-contract | sed '1,/^````markdown$/d; /^````$/,$d' > docs/specs/SPEC-<domain>/interface-contract.md
     `````

     Expected: `head -n 1 docs/specs/SPEC-<domain>/interface-contract.md` prints `# <Domain> interface contract`. If the command prints `no such document`, the `sdd` of the host is older than 0.20.2. Install a newer one, and run the command again.

   The spec writer aligns the columns of each table that it fills, because the Markdown linter of the workspace rejects an uneven one. A placeholder that stays fails the hooks too.

   - If the `deny-scan` hook refuses the exact name of another program or of the stack, the spec writer [adds an exception](./contamination.md#allow-an-exact-name). Stage the specs, and commit the list before them. prek hides each change that the commit leaves out, so the hook of the spec commit reads only a committed list:

     ```sh
     git add docs/specs && git commit -m "chore: allow an exact name" -- deny-list.txt && git commit -m "docs: write the specs" -- docs/specs
     ```

     Expected: the `deny-scan` hook passes on both commits.

   The spec writer drafts the specs, shows the behavior with examples, and asks its open questions. The operator corrects them until they are accepted.

   Expected: the bundle is in `docs/specs/`, in the files that [Spec bundle](./spec-bundle.md#what-the-bundle-holds) names. `name-map.md` is filled, and `read-log-spec.md` has the line of the session. Each commit passes the hooks of the workspace.

10. Open a fresh spec-auditor session for the final review of the whole bundle. It makes sure that every source feature has a row, and that the feature inventory of `SPEC-program/overview.md` matches the specs. It fills the columns `Bundle feature` and `Rule ID` of `parity-map.md`, and sets `State` to `open`. It judges the abstraction level and the contamination of the bundle. For each outside program that a contract names, it makes sure that the contract holds the facts, or that public documentation exists that the build side can read. See [Contamination](./contamination.md#the-facts-of-an-outside-program).

    ```text
    You are the spec auditor of the clean-room migration in <new-project>.ws/. The source is <source>. Do the audit.
    ```

    The auditor also compares each row with the source. Then open a second, fresh auditor session with the order "Do the second reading." It reads a sample of the rows. See [Comparison with the source](./comparison-with-the-source.md).

    The spec writer can correct the bundle while the auditor reads, in the same checkout:

    - Each role commits only its own files, by path, right after each edit. For example, the auditor runs:

      ```sh
      git commit -m "docs: map the features to the bundle" -- parity-map.md
      ```

      Expected: `git show --stat` names only that file, and an open change of the other role is still in `git status --short`.

    - The spec writer owns `docs/specs` and `name-map.md`. The auditor owns `scan-excludes.txt`. Both write `parity-map.md` and `deny-list.txt`, so they take turns: a role starts an edit only when `git status --short -- parity-map.md deny-list.txt` prints nothing.
    - The auditor judges each exception of the spec writer by [the rule](./contamination.md#allow-an-exact-name):

      ```sh
      grep -i -C1 '^ *allow:' deny-list.txt
      ```

      Expected: each exception below its comment, and an exception for a source name directly above that name, or no output. If one breaks the rule, the spec writer rewords the spec first. Then the auditor removes the exception. In the other order, the hook refuses the list.

    - The auditor names the commit that it judged in its verdict, `<judged-commit>`. After each later correction, an auditor judges what changed since that commit, and names the new one. A repair of a finding needs [a fresh judge](./comparison-with-the-source.md#the-judge-of-a-repair):

      ```sh
      git diff <judged-commit> -- docs/specs
      ```

      Expected: no output after the last verdict.

    Expected: each kept, changed, or added feature names a bundle feature, and each file of the bundle has a verdict that names its open rule IDs. If the auditor finds a feature with no row, return to step 8. If it has another finding, return to step 9.

11. Approve the bundle. The operator reads the specs, and tags the approved commit. The build side starts only after this step.

    - Make sure that the bundle is the one that the last verdict names:

      ```sh
      git status --short -- docs/specs && git diff --stat <judged-commit> HEAD -- docs/specs
      ```

      Expected: no output. If it prints a file, return to step 10 for that change.

    - Tag the commit. It can be later than `<judged-commit>`, because the check above shows that the bundle did not change:

      ```sh
      git tag -f bundle-approved
      ```

      Expected: `git tag --points-at HEAD` prints `bundle-approved`. If the operator wants a change, return to step 9.

12. Open a fresh build-lead session for the second conversation. The operator and the build lead agree on the stack and the structure of the new project. The build lead writes `stack-sheet.md`, with one line per exobrain-tech shelf that the stack uses.

    Before the session opens:

    - Scan the rules of the host. A coding agent also loads the rules of its host and its user into each session, and the build side sees them. `<rules-path>` is each file or folder that the agent loads. Take the list from the agent itself or from its documentation, with each file that a rule file includes. Copy the rules, so that the scan reads the target of each link, and scan the copy for the source names:

      ```sh
      rules=$(mktemp -d); cp -rL --no-preserve=mode --parents -t "$rules" <rules-path>...; exobrain deny-scan --list <(sed '1,/^# Source names/d' deny-list.txt) "$rules"; rm -r "$rules"
      ```

      Expected: no output. A line of `cp`, such as `cannot stat` for a broken link, and a skipped line each name a file that the scan did not read. Correct the path, or read that file yourself. If a match lies inside the exact name of another program, the spec auditor [adds an exception](./contamination.md#allow-an-exact-name). Then run the scan again.

    - Read each rule too, because no scan finds an idea without its name. For each rule that names or describes the source, do one of these:
      - If the sessions can work without the rule, the operator leaves it out for the build side.
      - If the sessions need it, the rule stays. Record it in `accepted-limits.md`, as one line with its path, what it shows of the source, and why the sessions need it. Write the home folder as `~`, because a hook of the workspace rejects a personal path. No role of the build side reads this file. See [Contamination](./contamination.md#the-rules-of-the-host).

      ```sh
      git add accepted-limits.md && git commit -m "chore: record the accepted limits" -- accepted-limits.md
      ```

      Expected: the commit passes. With no rule that stays, there is no file and no commit.

    - If the rules of the host change later, repeat these checks before the next session of the build side.
    - If the agent opens a session only inside a git repository, create the new repository now, by the `git init` command of step 16. Commit nothing in it.

    Then open the session:

    ```text
    You are the build lead of the clean-room migration in <new-project>.ws/. Start with the design.
    ```

    From this step on, the operator describes the wanted behavior and never refers to the source.

    Expected: each line of the sheet links a path that exists under `$EXOBRAIN_TECH`, and the commit passes the `deny-scan` hook.

13. Write the plan of the build in `<plan-folder>`, in the same conversation. The build lead writes it from the overview, the specs, and the stack sheet: the slices, their order, and the rule IDs that each slice delivers. See [Roles](./roles.md#the-plan-of-the-build).

    - Scan the `AGENTS.md` and the `CLAUDE.md` of `_pending-plans/`, before a session of the build side opens that folder. Many coding agents load them without a request. The scan reads only the source names of the deny list, because ordinary rules hold words of the migration vocabulary:

      ```sh
      for f in <new-project>.ws/_pending-plans/{AGENTS,CLAUDE}.md; do [ ! -e "$f" ] || exobrain deny-scan --list <(sed '1,/^# Source names/d' deny-list.txt) "$f"; done
      ```

      Expected: no output. If it prints `holds no entry`, the deny list lost its line `# Source names`. Return to step 6. If it prints another line, stop. For a match inside the exact name of another program, the spec auditor [adds an exception](./contamination.md#allow-an-exact-name). For each other match, the operator rewords the text, or moves the file out of the folder. Then run the scan again.

    - If the folder has an `AGENTS.md`, the build lead follows its rules for the name and the form of the plan.
    - Create the folder of the plan, and write the plan in it:

      ```sh
      mkdir -p <plan-folder>
      ```

    - If `_pending-plans/` has a queue, the build lead gives the text of the queue item, in the words of the new project. The runner adds the item to the queue. The build lead never opens the queue, because the items of other plans can name the source.

    Expected: each slice lists its rule IDs as list items, and each item holds only one rule ID in backquotes. Each other line that states a behavior names its rule ID too. The last slice is the closing slice, which has no rule ID.

14. Open a fresh reviewer session for the plan. Repeat this step after each change of the plan, before the next slice starts.

    ```text
    You are the reviewer of the clean-room migration in <new-project>.ws/. Judge the plan in <plan-folder>.
    ```

    If the build has a queue item, the runner adds its full text to this brief.

    - Scan the plan:

      ```sh
      exobrain deny-scan --list deny-list.txt <plan-folder>
      ```

      Expected: no output, and the exit code is 0. A skipped line is a finding too. See [Contamination](./contamination.md#the-deny-list-scan).

    - Compare the rule IDs of the specs with the rule IDs of the slices:

      ```sh
      diff <(git diff --name-only --diff-filter=d sdd-landed HEAD -- ':(glob)docs/specs/SPEC-*.md' | xargs -r grep -hoP '^### `\K[a-z0-9-]+:[a-z0-9-]+(?=`)' | sort) <(find <plan-folder> -type f -exec grep -hoP '^\s*- `\K[a-z0-9-]+:[a-z0-9-]+(?=`$)' {} + | sort)
      ```

      Expected: no output, because every rule ID is in exactly one slice.

    - Compare the plan with `docs/specs/SPEC-program/overview.md`.

      Expected: together, the slices serve each goal, and no slice does what a non-goal names.

    - Trace each behavior that the plan states to its rule ID, and each choice of structure to the stack sheet.

      Expected: no behavior is left without a rule ID, also when the scan prints nothing.

    - Read the queue item in the brief, if there is one. The reviewer never opens the queue, because the items of other plans can name the source.

      Expected: the item uses only the words of the new project.

    If a check fails, the build lead corrects the plan or the text of the queue item in step 13.

15. Approve the design and the plan. The operator reads both, and tags the commit of the stack sheet. No code exists before this step.

    ```sh
    git tag -f design-approved
    ```

    Expected: `git tag` prints `design-approved`. If the operator wants another design, return to step 12. If the operator wants another plan, return to step 13.

16. Bootstrap the new repository at `<new-project>.ws/<new-project>/` by [project bootstrap](../project-bootstrap/runbook.md) and the overlay of the language. The folder can exist already, if it is empty or a git repository with no commit. Give the acceptance tests their own command, outside the hooks and CI. See [Tests and the source run](./tests-and-the-source-run.md#the-tests-of-a-later-slice).

    - Make sure that the new repository has no commit yet:

      ```sh
      git -C ../<new-project> rev-parse --verify HEAD
      ```

      Expected: the command fails with `fatal:`. If it prints a commit, stop, because the new project starts at its first commit.

    - Create the repository, with the commit identity of step 1. If it exists already, `git init` prints `Reinitialized existing Git repository`. That is correct here, unlike in step 1:

      ```sh
      git init ../<new-project> && git -C ../<new-project> config user.name "<name>" && git -C ../<new-project> config user.email "<email>"
      ```

      Expected: `git -C ../<new-project> config --get-regexp '^user\.'` prints both values.

    - Follow the bootstrap in it. The runner can hand this part to [a separate session](./roles.md#a-separate-session-for-the-scaffold), with its limits and the version of `sdd` in the brief. Pin `sdd` as a dev dependency of the new repository, at the version that this command prints in the workspace:

      ```sh
      grep '"canon_version"' .spec-driven-docs/manifest.json
      ```

      Expected: the new repository passes its own check command, with an sdd instance and no feature code.

      The user documentation of the new project shares `docs/` with the specs: it goes into `guides/`, `reference/`, or `explanation/`, or into a folder of its own beside them.

    - Make sure that both repositories landed the same version of sdd:

      ```sh
      diff <(grep '"canon_version"' .spec-driven-docs/manifest.json) <(grep '"canon_version"' ../<new-project>/.spec-driven-docs/manifest.json)
      ```

      Expected: no output. If the versions differ, follow [Contamination](./contamination.md#two-versions-of-sdd) before step 18.

17. Copy the specs into the sdd instance of the new repository. The workspace copy stays the master, and nobody edits the copied specs. Give the build side the open rule IDs of the last verdict with each copy. Never copy a map, a list, the comparison with the source, the accepted limits, the reviewed rules, or a read log.

    - Copy each spec file and each companion file that changed since the last copy:

      ```sh
      git diff --no-renames --name-only --diff-filter=d specs-copied HEAD -- docs/specs | xargs -r cp --parents -t ../<new-project>
      ```

    - Remove each of these files that the workspace no longer holds:

      ```sh
      git diff --no-renames --name-only --diff-filter=D specs-copied HEAD -- docs/specs | (cd ../<new-project> && xargs -r rm -f)
      ```

    - Run the `sdd` that the new repository pins, in its own dev environment, and never the `sdd` of the host:

      ```sh
      (cd ../<new-project> && nix develop --command sdd verify)
      ```

      Expected: a line that starts with `OK`. If it fails on a copied spec, the spec writer fixes the spec in the workspace, and this step runs again.

    - Commit the specs to the trunk of the new repository by its workflow. Give the commit its own message, in the words of the specs. Never copy the message of the workspace, because it can hold its words, such as "parity map". A hook there can refuse a copied spec that passed every hook of the workspace. For example, a spell checker refuses a deliberately wrong key in an example, or a generated anchor. For each hook that refuses a copied spec, do one of these:
      - If the spec is wrong, the spec writer fixes it in the workspace, and this step runs again. A spec that holds a name of the source is wrong.
      - If the spec is right, the runner adds the narrowest exception to the configuration of that tool in the new repository, such as one word in `_typos.toml`. Then the runner commits it with the specs.

      The runner never edits the copied spec, never skips the hook, and never adds a name of the source to the configuration.
    - Mark the copy in the workspace:

      ```sh
      git tag -f specs-copied
      ```

    Expected: `git tag --points-at HEAD` prints `specs-copied`.

18. Scan the new repository for contamination.

    - On the first run of this step only, record the trunk commit of the scaffold. No role changed a rendered file or a license yet:

      ```sh
      git -C ../<new-project> rev-parse HEAD > rendered-commit.txt
      ```

    - Run the scan:

      ```sh
      exobrain deny-scan --list deny-list.txt $(cat scan-excludes.txt) ../<new-project>
      ```

      Expected: no output, and the exit code is 0.

    - If the scan reports a file that a tool rendered whole, such as `flake.lock` or a skill of release-kit, add its exact path to the list. Then run the scan again. See [Contamination](./contamination.md#the-scan-excludes).

      ```sh
      echo '--exclude=<path>' >> scan-excludes.txt
      ```

    - If the scan reports the text of a standard license, such as `LICENSE-APACHE`, compare the file with the official text, apart from spaces. For another license than Apache-2.0, take the address from [Contamination](./contamination.md#compare-a-license-with-the-official-text):

      ```sh
      diff <(curl -fsSL https://www.apache.org/licenses/LICENSE-2.0.txt | tr -s '[:space:]' '\n' | sed '/^$/d') <(tr -s '[:space:]' '\n' < ../<new-project>/<path> | sed '/^$/d')
      ```

      Expected: no output. Then add the exact path to the list, by the command above, and run the scan again. If it prints a word, the file is not the unchanged text, for example because its copyright line is filled in. Do not add it. Follow [Contamination](./contamination.md#compare-a-license-with-the-official-text). If you put the official text back on this first run, commit it to the trunk, and record the trunk commit again.

    - If a match lies inside the name of another program or of the stack, such as `legacyPackages` in a flake, or in a license that keeps its filled-in copyright line, the spec auditor [adds an exception](./contamination.md#allow-an-exact-name). On the first run of this step, the match waits for the auditor of step 20 and does not block step 19.

    If the scan prints another match, [Roles](./roles.md#who-fixes-each-finding) names the role that fixes it. When this step runs again after the tests landed, a runner that is also the spec writer opens no matched file outside `docs/specs/`. [Its limits](./roles.md#a-runner-that-is-also-the-spec-writer) name the role that finds the kind of the match.

19. Open a fresh test-writer session. It reads only the specs, with their overview and their interface contracts, the stack sheet, and the documentation of outside programs that [the rule](./contamination.md#the-facts-of-an-outside-program) allows. It lands the tests on the trunk before the first build slice. See [Tests and the source run](./tests-and-the-source-run.md).

    ```text
    You are the test writer of the clean-room migration in <new-project>.ws/.
    ```

    Expected: the tests of the new repository run and fail, because no feature code exists. Each test names the rule ID that it checks. A rule whose `Verify:` line names a reviewer and no command has no test.

    - After the tests land on the trunk, the runner scans the new repository from the workspace:

      ```sh
      exobrain deny-scan --list deny-list.txt $(cat scan-excludes.txt) ../<new-project>
      ```

      Expected: no output, and the exit code is 0. Exit code 2 is an error, and step 20 waits until the scan runs. Exit code 1 does not block step 20.

    - For each match, find its kind and the role that acts. If the runner is also the spec writer, it opens no test and gives each match to the spec auditor of step 20, who finds the kind:
      - A word of the migration vocabulary in the words of the test writer: the test writer rewords it. The runner gives the file, the line, and the word.
      - A match inside the name of another program or of the stack, or in a license that keeps its filled-in copyright line: the spec auditor of step 20 [adds an exception](./contamination.md#allow-an-exact-name).
      - Another match of an entry below the line `# Source names`: the spec auditor of step 20 judges it first. The runner tells the test writer nothing about it before that.

20. Open a fresh spec-auditor session for the source run. It fills the `Test` column of `parity-map.md`. It sets the one setting for the program under test to a wrapper of the source program, which applies the name map, and runs the new black-box tests. If the source commands live things on the host, the wrapper starts it in isolation, and the auditor [proves the isolation](./tests-and-the-source-run.md#the-isolation-of-the-source) before the first test. No proof, no run.

    ```text
    You are the spec auditor of the clean-room migration in <new-project>.ws/. The source is <source>. Do the source run.
    ```

    If the scan of step 19 left a match for the auditor, the runner adds its line to this brief.

    Expected: every row of `parity-map.md` with a rule ID names a test and the way that judged it, except a row that the operator accepts below. A row that [only a reviewer proves](./tests-and-the-source-run.md#a-row-that-only-a-reviewer-proves) holds `reviewer` in the place of the test. For a kept feature, the test passes against the source program, a command shows the behavior, or the auditor compares the rule with the source by reading. A changed or added feature can take `expected difference`. See [The ways of a kept row](./tests-and-the-source-run.md#the-ways-of-a-kept-row).

    - Before the first test runs, settle each match that step 19 left for the auditor, because a changed test needs a new run. The auditor adds an exception for the name of another program or of the stack, or for a line of a license. A word in the own words of the test writer returns to the test writer. A source name that any program can use leaves the list. For a distinctive one, the test writer picks another name. The runner then gives only the file and the line, and never says that the word is a source name.

    - Count the rows of each way, and find each row with none:

      ```sh
      sed 's/\\|//g' parity-map.md | awk -F' *[|] *' '$3 !~ /^(kept|changed|added)/ { next } { w = $6; sub(/^`[^`]*`(, *`[^`]*`)*/, "", w); k = "no way" } w == ": passed" { k = "passed" } w ~ /^: command `.+`$/ { k = "command" } w ~ /^: read `.+:[0-9]+`$/ { k = "read" } w == ": expected difference" && $3 !~ /^kept/ { k = "expected difference" } w == "reviewer" && $3 !~ /^kept/ { k = "reviewer" } w ~ /^reviewer: read `.+:[0-9]+`$/ && $3 ~ /^kept/ { k = "reviewer" } { n[k]++ } k == "no way" { print NR ": " $0 } END { for (k in n) print k ": " n[k] }'
      ```

      Expected: one count for each way in use, and no `no way` line except for an accepted row, for example:

      ```text
      passed: 9
      command: 4
      read: 2
      expected difference: 3
      reviewer: 1
      ```

      The order of the lines can differ. Each row that the command prints has no way, or a cell in another form. Correct the form. A `no way` line is correct only for a row whose rule ID stands in `accepted-limits.md`.

    - If no way works for a row, the operator decides on it before step 21. If the operator accepts the row, the runner adds its line to `accepted-limits.md`. The command also creates the file if step 12 did not. See [The ways of a kept row](./tests-and-the-source-run.md#the-ways-of-a-kept-row).

      ```sh
      cat >> accepted-limits.md <<'EOF'
      - `<rule-id>`: no way of the source run shows it. The operator accepts it, because <reason of the operator>.
      EOF
      git add accepted-limits.md && git commit -m "chore: record the accepted limits" -- accepted-limits.md
      ```

      Expected: the commit passes, and `git show --stat` names only `accepted-limits.md`.

    - If a row has no test, and a test can decide its rule, return to step 19 with the row in the words of the specs. If its `Verify:` line names only a reviewer, return the rule to the spec writer first. If no test can decide it, the row takes `reviewer`.
    - If a test stops before its assertion, the auditor makes sure that the wrapper is not the cause. The row then takes another way.
    - If any other test fails, or another way shows a difference, and the rule is plainly a mistake of the spec writer, follow [the return path](./tests-and-the-source-run.md#the-return-path-of-a-wrong-rule).
    - If the rule of a kept row differs from the source in any other case, give the spec writer the rule ID and the open question of each such row. It asks the operator once for all such rows, before step 21. See [A difference on a kept row](./tests-and-the-source-run.md#a-difference-on-a-kept-row).

      Expected: each such row is `changed`, or its rule took the return path.

    - If the rule is right and the test is wrong, return to step 19 with the test. Then run this step again.
    - Run the scan of step 19 again, after the last change of the tests and of the deny list.

      Expected: no output, and the exit code is 0. Step 21 starts only after that.

21. Open a fresh builder session for the next slice of the plan. The build lead picks the slice, and never one with an open rule. Before the build of each part, the second auditor of step 10 writes [the refusal table](./comparison-with-the-source.md#the-refusal-table) for that part of the source, with the order "Write the refusal table for `<part>`." The builder reads the specs, the plan, the stack sheet, the tests, and the documentation of [outside programs](./contamination.md#the-facts-of-an-outside-program). It never reads the source.

    ```text
    You are the builder of the clean-room migration in <new-project>.ws/. The plan is in <plan-folder>. Build the slice <slice>.
    ```

    Expected: the tests of the slice pass on the slice branch. If the builder reports a wrong rule, a missing fact, or a wrong test, open the reviewer of step 22 for that report.

22. Open a fresh reviewer session, with the slice head checked out in the new repository. It judges the slice. See [Roles](./roles.md#reviewer).

    ```text
    You are the reviewer of the clean-room migration in <new-project>.ws/. The plan is in <plan-folder>. Judge the slice <slice-base>...<slice-head>.
    ```

    - Compare the test folder between the slice base and the slice head:

      ```sh
      git -C ../<new-project> diff --stat <slice-base>...<slice-head> -- <test-folder>
      ```

      Expected: no output.

    - Run the acceptance tests of the new repository. Expected: every test of this slice and of each merged slice passes, and none is a stub, a skip, or an ignored test. The reviewer names each test that still fails, with the later slice of the plan that owns its rule ID.
    - Confirm each rule of the slice whose `Verify:` line names a reviewer and no command. The verdict names the rule ID with what the reviewer confirmed. If the slice passes, the reviewer adds one line per rule to the workspace, in the form of [the reviewed rules](./contamination.md#the-reviewed-rules):

      ```sh
      git add reviewed-rules.txt && git commit -m "docs: record the reviewed rules" -- reviewed-rules.txt
      ```

      Expected: the commit passes the `deny-scan` hook. With no such rule in the slice, there is no commit.

    - List each behavior that the slice adds, with the rule ID that it satisfies. Expected: no behavior is left without a rule ID, also when the scan prints nothing. A choice of structure traces to the stack sheet, and a fact of an outside program needs no rule ID.
    - Make sure that no excluded file changed since its recorded commit, a license included:

      ```sh
      sed 's/^--exclude=//' scan-excludes.txt | while read -r f; do { git show "sdd-landed:$f" 2>/dev/null || git -C ../<new-project> show "$(cat rendered-commit.txt):$f"; } | cmp -s - "../<new-project>/$f" || echo "$f"; done
      ```

      Expected: no output. If a tool rendered a listed file again in this slice, or the slice replaced a license, follow [Contamination](./contamination.md#the-scan-excludes) before the slice is merged.

    - Run the deny-list scan from the workspace:

      ```sh
      exobrain deny-scan --list deny-list.txt $(cat scan-excludes.txt) ../<new-project>
      ```

      Expected: no output, and the exit code is 0.

    If the slice fails, return to step 21 with the finding. If the finding is a wrong rule, a wrong test, or a word of the deny list, [Roles](./roles.md#who-fixes-each-finding) names the role that fixes it first.

23. Merge the slice by the workflow of the new repository. A runner that is also the spec writer checks a slice by the verdict of the reviewer, never by the code. See [its limits](./roles.md#a-runner-that-is-also-the-spec-writer). Return to step 21 for the next slice, until every planned slice except the closing slice is merged.

    ```sh
    git -C ../<new-project> branch --no-merged
    ```

    Expected: no output.

    The build does not wait for the operator. The build lead stops after each slice only when the operator asks for it. The operator can step in at any time, try the program, and change the plan or the behavior:

    - If the operator changes the code or the design, the build lead changes the plan in step 13, and the stack sheet where it states the choice.
    - If the operator changes the behavior, follow [the return path](./tests-and-the-source-run.md#the-return-path-of-a-wrong-rule). The plan changes after the specs.

24. Open a fresh spec-auditor session to close the parity map. It runs every test of the new repository on the new program, and sets the `State` of each row with passing tests to `proven`. A rule that only a reviewer proves counts only when this command prints its line:

    ```sh
    grep -F '`<rule-id>`:' reviewed-rules.txt
    ```

    ```text
    You are the spec auditor of the clean-room migration in <new-project>.ws/. Close the parity map.
    ```

    Expected: `grep -cE '[^\\]\| *open *\|' parity-map.md` prints `0`. If a row stays `open`, the build lead adds a slice for its rule in step 13. Repeat step 14, and continue from step 21.

25. Run the similarity audit if the source and the new project share a language. Skip this step for a new language. If the runner is also the spec writer, the operator or a fresh session with no role does this whole step, and hands back only the files of the new project above the threshold. See [Contamination](./contamination.md#the-similarity-audit).

    - Export the source as the old submission:

      ```sh
      mkdir -p similarity/old && git -C <source> archive --prefix=source/ HEAD -- <source-paths> | tar -x -C similarity/old
      ```

    - Export the new project as the new submission:

      ```sh
      mkdir -p similarity/new && git -C ../<new-project> archive --prefix=new/ HEAD | tar -x -C similarity/new
      ```

    - Compare the two:

      ```sh
      java -jar <jplag-jar> -M RUN -l <language> -new similarity/new -old similarity/old
      ```

      Expected: the report shows no pair above the threshold that the operator sets. If a pair is above it, write down only its files of the new project.

    - Delete the two submissions and the report, before a session of the build side opens again. Both hold the code of the source, and no later step reads them. `rm -rf` deletes them with no prompt, and they do not reach the trash:

      ```sh
      rm -rf similarity results.jplag
      ```

      Expected: `git status --short -- similarity results.jplag` prints nothing.

    If a pair was above the threshold, the build lead adds a slice in step 13 that names only the files that you wrote down. Repeat step 14, and continue from step 21.

26. Try the whole program. The operator runs it, in a free conversation with the build lead, for as many rounds as needed.

    ```text
    You are the build lead of the clean-room migration in <new-project>.ws/. The plan is in <plan-folder>. The operator tries the program.
    ```

    Each change that the operator wants becomes a new slice of the plan, by the two routes of step 23. Repeat step 14, and continue from step 21.

    Before the switch to the new program, the operator runs the test of each [dropped protection](./comparison-with-the-source.md#dropped-rows) that the host or another tool takes over.

    Expected: the operator accepts the program. The workspace stays until then, because a late change of behavior needs the source side.

27. Open a fresh builder session for the closing slice. It adds the command of the acceptance tests to the hooks and CI of the new repository.

    ```text
    You are the builder of the clean-room migration in <new-project>.ws/. The plan is in <plan-folder>. Build the closing slice: add the acceptance tests to the hooks and CI.
    ```

    Expected: the hooks run every acceptance test on the slice branch, and they pass.

28. Open a fresh reviewer session for the closing slice. It repeats each check of step 22.

    ```text
    You are the reviewer of the clean-room migration in <new-project>.ws/. The plan is in <plan-folder>. Judge the closing slice <slice-base>...<slice-head>.
    ```

    Expected: every test passes with no exception, and the two scan commands print nothing. If a check fails, return to step 27 with the finding.

29. Merge the closing slice by the workflow of the new repository.

    ```sh
    git -C ../<new-project> branch --no-merged
    ```

    Expected: no output.

30. Run the close scan over the whole trunk of the new repository, in the reviewer session of step 28.

    ```sh
    exobrain deny-scan --list deny-list.txt $(cat scan-excludes.txt) ../<new-project>
    ```

    Expected: no output, and the exit code is 0. If the scan prints a match, return to step 27 with the finding.

31. Delete the plan of the build. Its work is merged, and the specs stay in the new repository. Make sure that step 30 passed first.

    - Delete the folder of the plan. `rm -rf` deletes it with no prompt. Make sure that the path ends in `<plan>`, because its parent holds the other plans.

      ```sh
      rm -rf <plan-folder>
      ```

      Expected: no output.

    - Delete the queue item of the build, if there is one. Follow the `AGENTS.md` of the folder for each item that waits for it. Leave every other item and plan.
    - Make sure that nothing names the deleted plan:

      ```sh
      find <new-project>.ws/_pending-plans -type f -exec grep -HnwF -e '<plan>' {} +
      ```

      Expected: no output. If it prints a line, correct that line by the `AGENTS.md` of the folder.

32. Delete the workspace from `<new-project>.ws/`. `rm -rf` deletes the deny list, the maps, the comparison with the source, the accepted limits, the reviewed rules, and both read logs with no prompt. Make sure that step 30 passed first.

    ```sh
    rm -rf clean-room
    ```

    Expected: no output. In a sandbox that mounts the folder itself, `rm` deletes the content and then prints `Device or resource busy`. In that case, run `rmdir clean-room` outside the sandbox.

33. Verify the result from `<new-project>.ws/`.

    ```sh
    ls
    ```

    Expected: `<new-project>` and `_pending-plans`, and no `clean-room`. The check command of the new repository passes.

## Reference

- [Clean-room model](./clean-room-model.md): the three spaces, the two conversations, and the flow of the work.
- [Spec bundle](./spec-bundle.md): what the spec writer writes.
- [Tests and the source run](./tests-and-the-source-run.md): the tests rule, the source run, and the return path of a wrong rule.
- [Comparison with the source](./comparison-with-the-source.md): the two auditors, the refusal table, and the verdict.
- [Contamination](./contamination.md): the deny list, the maps, the read log, and the audits.
- [Roles](./roles.md): what each session reads and writes, and who fixes each finding.
