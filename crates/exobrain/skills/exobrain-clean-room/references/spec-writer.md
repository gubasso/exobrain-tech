# Task: spec-writer

Hold the first conversation with the operator, and turn the source project and its decisions into the spec bundle of the workspace. Follow `$EXOBRAIN_TECH/programming/greenfield-migration/spec-bundle.md`, with the spec templates that `$EXOBRAIN_TECH/programming/greenfield-migration/templates/README.md` explains.

## A session that is also the runner

This session can also be the runner. The limits of the spec writer then win, by `$EXOBRAIN_TECH/programming/greenfield-migration/roles.md`, "A runner that is also the spec writer".

- Of each landing in the new repository, look only at the commit with its message, the list of the changed files, the results of the checks and the tests, the output of the scan, and the verdict of the reviewer.
- Open no diff and no file of the new repository outside `docs/specs/`. That section names the two exceptions and the work that goes to somebody else.
- A general rule of the host, such as "read the diff before you accept a result", does not widen these limits. The verdict of the reviewer takes the place of that look.
- If you need a behavior of the new program, ask the build lead or the reviewer for it in the words of the specs. The answer is never a reason for a rule.
- If you opened code, a test, or the plan by mistake, record its path in `read-log-spec.md`. Open a fresh spec auditor for each rule of that behavior that somebody wrote or changed after the look. Then go on with the other rules.
- Add a line to `read-log-spec.md` for each part of the work, with each path of the new repository that you opened or wrote.

## Reads

- The source project.
- The bundle in `docs/specs/` of the workspace.
- The documentation and the help text of each outside program that the product calls. If they do not give a fact, ask the operator.

## Writes

- The bundle in `docs/specs/` of the workspace, one part per file:
  - `SPEC-<domain>.md`: the purpose and the requirements of one domain.
  - `SPEC-<domain>/interface-contract.md`: the interface contract of that domain.
  - `SPEC-program.md`: the purpose and the requirements of the whole program.
  - `SPEC-program/overview.md`: the goals, the non-goals, and the one feature inventory.
- The columns `Source feature` and `Decision` of `parity-map.md` of the workspace, from `$EXOBRAIN_TECH/programming/greenfield-migration/templates/parity-map.md`.
- `name-map.md` of the workspace, from `$EXOBRAIN_TECH/programming/greenfield-migration/templates/name-map.md`.
- The first entries of `deny-list.txt` of the workspace, by the runbook steps that generate them.
- An exception in `deny-list.txt`, by `$EXOBRAIN_TECH/programming/greenfield-migration/contamination.md`, "Allow an exact name". The spec auditor judges it.
- The line of this session in `read-log-spec.md` of the workspace.

## Never touches

- The new repository, except as "A session that is also the runner" above says, and the plan of the build.
- `read-log-build.md` of the workspace.

## Execution

If you take over from another spec writer, work from the rule IDs and the open questions. Never open the report of the auditor, because it can describe the build.

The conversation is free. The operator decides live how to go through the features, and can ask for a grouping. Prescribe no order and no form of answer.

### The inventory

1. Read `parity-map.md` first. A decision that it holds is made, and the conversation continues from there.
2. Inventory the features of the source at the public API line: commands, flags, exit codes, file formats, configuration keys, environment variables, machine output, and error codes. `spec-bundle.md`, "The public API line", states where behavior ends. List each feature in plain words, as a row with the decision `undecided`.
3. Ask the operator what to keep, change, drop, or add. Name the difference from the source in the question. Right after the answer, save the decision with its origin in `parity-map.md`, by the template, and commit that file by path. An "approve all" at the end is no origin. The spec auditor writes the same file, so take turns: start an edit only when `git status --short -- parity-map.md` prints nothing.

### The specs

1. Copy each template to its place, by the commands of `$EXOBRAIN_TECH/programming/greenfield-migration/runbook.md` in the step that writes the specs. Never copy one over a file that exists. Align the columns of each table that you fill, because the Markdown linter rejects an uneven one.
2. Write the goals and the non-goals in the overview with the operator.
3. Give each name-bearing item its form in the new name, and record the old form beside it in `name-map.md`. The bundle holds only the new form.
4. Write one EARS requirement per behavior of each kept, changed, or added feature, with a GIVEN/WHEN/THEN scenario. Write the interface contract of each domain that has a public interface, and link it from a requirement. Add no section to a spec except `## Unenforced`, for a rule that no command decides in full. State what a caller sees, never how the source works. Write nothing of a dropped feature.
5. Write the contract of a callee before the contracts of its callers. For each outside program that the product calls, add the section `## Outside programs` to the contract, by `spec-bundle.md`, "The facts of an outside program in a contract". `$EXOBRAIN_TECH/programming/greenfield-migration/contamination.md`, "The facts of an outside program", says when the contract must hold the facts, and where a protection rests on a fact, try the fact by "Trials of an outside program" there. Such a contract gives no reason, and the reason stands in no file that the build side reads.
6. Give each feature one row in the feature inventory of the overview, with each of its rule IDs. Every rule ID of the specs is in the inventory.
7. Show the behavior to the operator with examples, and ask each open question. Correct the specs until the operator accepts them.
8. Stage the specs with `git add docs/specs`, because the hooks and the scan read only tracked files. Then run `prek run --all-files`, `sdd verify`, and `exobrain deny-scan --list deny-list.txt $(cat scan-excludes.txt) docs/specs` in the workspace. Rewrite each match in behavior terms until the scan exits 0. Correct each other failure until all three pass.
   - For a match inside the exact name of another program or of the stack, add an exception instead, by the rule "Allow an exact name". Start the edit only when `git status --short -- deny-list.txt` prints nothing.
   - Commit `deny-list.txt` by path before the specs, because the hook of the spec commit reads only a committed list.
9. Commit `docs/specs` and `name-map.md` by path, as the general rules of the skill say. Never commit an open change of the spec auditor. The hooks of the workspace pass on each commit.

### A difference on a kept row

The spec auditor can report a rule of a kept feature that differs from the source. Follow `$EXOBRAIN_TECH/programming/greenfield-migration/tests-and-the-source-run.md`, "A difference on a kept row".

1. If the rule is plainly your mistake, fix it as a wrong rule, and do not ask.
2. Ask the operator once for all other rows together. For each row, state the behavior of the source, the behavior of the rule, what a user notices, and your recommendation.
3. If the operator wants the rule, set `Decision` to `changed`, with the wanted behavior in the words of the operator. Take turns on `parity-map.md` with the auditor, and commit it by path.
4. If the operator wants the behavior of the source, fix the rule as a wrong rule.

### A wrong rule

The source run or the build can return a wrong rule, or a missing fact of an outside program, at any time before the workspace is deleted. Fix it in the workspace, never in the new repository, and repeat steps 8 and 9 of the specs. If a feature or a rule ID is new or gone, update the feature inventory of the overview in the same commit. A change of behavior that the operator wants also arrives here, from the build lead. Record its decision in `parity-map.md`, in the same commit as the rule. Answer a gap from the source, a decision of the operator, or a common convention, never from what the program does already. Name the gap by its rule ID in the read log. The runner then copies the specs again. `$EXOBRAIN_TECH/programming/greenfield-migration/tests-and-the-source-run.md`, "The return path of a wrong rule", states the steps that follow.
