---
digest-of: programming/greenfield-migration
last-synced: 2026-12-27
token-estimate: 3100
---

# AGENTS

## Scope

This tree is the handbook of a clean-room migration. A coding agent moves a project to a new tech stack, and the new project grows from an empty repository as if the source never existed. The tree covers these parts:

- the clean-room model, its hard premises, and the two conversations with the operator
- the spec bundle and the public API line
- the tests and the source run
- the records that guard against contamination
- the roles, what each one reads, and the plan of the build
- the runbook and its templates

## Key Points

- Three spaces stay apart. The source project is read only by the spec writer and the spec auditor. The clean-room workspace, `<new-project>.ws/clean-room/`, is a local git repository with its own sdd instance that nobody pushes. The new repository holds a copy of the specs, the tests, and the code. No sandbox enforces the walls: fresh sessions with hard instructions carry them.
- Each of the two repositories gets its own commit identity right after `git init`. A new project takes the `knowledge-base` profile of sdd, unless it has a reason for `codebase`.
- The host supplies `git`, `prek`, `sdd`, Universal Ctags, and `exobrain`, and the workspace uses them. Exuberant Ctags has the same command name and does not serve. The new repository pins its own `sdd` as a dev dependency, at the version that the workspace landed, and runs it in its own dev environment. If the two versions differ, the new repository gets its own list of scan excludes, and its comparison reads only `rendered-commit.txt`.
- The workspace copy of the specs is the master until the workspace is deleted. Nobody edits the copied specs in the new repository. A wrong rule returns to the spec writer, in the words of the specs, before the build and during it. The spec writer fixes the workspace, the runner copies and scans again, the test writer fixes the test, and the spec auditor repeats the source run.
- The operator shapes the program in two free, live conversations. On side 1, the operator and the spec writer decide each source feature, and the spec writer writes the bundle. The spec auditor judges the bundle, and the operator approves it. On side 2, the operator and the build lead agree on the design and the plan, and no code exists before the operator approves both. The build does not wait for the operator. The operator tries the finished program, and the workspace stays until the operator accepts it.
- On side 2, the operator describes the wanted behavior and never refers to the source. A choice of code or design changes the plan. A change of behavior goes to the spec writer by the return path, and the plan changes after the specs.
- The specs say what the program does, and the plan says how the build gets there. The specs never refer to the plan, and they win when the two disagree. Every rule ID is in exactly one slice. The plan uses only the words of the new project, and it is deleted when its work is merged. It has a folder of its own, which can lie beside other plans with a shared queue. The scan and the deletion act on that folder alone. The other plans and the queue can name the source, so the build side never opens them. The runner scans the shared `AGENTS.md` and `CLAUDE.md` for the source names before the build side opens the folder, and the operator rewords or moves a file with a match. The runner writes and deletes the queue item of the build, and gives its text to the reviewer. `runbook.md` names the location, which is temporary.
- The new project is full greenfield. It matches each kept feature at the public API line, copies no implementation detail, follows the conventions of its own stack, and writes its docs, specs, and decisions from scratch.
- The new project takes a new name. The binary name, the configuration paths, and the environment variable prefix follow it, and the bundle states each item only in the new form. The name map in the workspace holds the old forms.
- The public API line: flags, exit codes, file formats, configuration keys, environment variables, machine output, and error codes are behavior and must match. Prose for humans is free. An item that does not fit the idioms of the new stack can change.
- The bundle has one part per file. `SPEC-<domain>.md` holds only the purpose and the EARS requirements with GIVEN/WHEN/THEN scenarios, because the hooks of sdd reject another section except `## Unenforced`. `SPEC-<domain>/interface-contract.md` holds the contract, from `sdd template interface-contract`. `SPEC-program.md` holds the rules of the whole program, and `SPEC-program/overview.md` holds the goals, the non-goals, and the one feature inventory. Each role after the spec writer starts with the overview, which holds no rule. The bundle holds no source identifier, no source path, no old name, and no migration mark. The new project never learns that it comes from a migration.
- Every test is new, in the language of the new stack, written from the bundle by a fresh test writer that never read the source. Each test names its rule ID. The tests land before the first build slice and read the program under test from one generic setting, such as an environment variable for the binary path.
- The spec auditor runs the new black-box tests against the source program before the build, through a wrapper that applies the name map. A wrong rule takes the return path, and a wrong test goes to the test writer. A failed test of a changed or added feature is an expected difference. A mutation run on the source is optional. No differential run happens during the build.
- The tests of later slices fail until their code exists. The reviewer requires a pass for this slice and each merged slice, and names the later slice of the plan that owns each test that still fails. The acceptance tests stay outside the hooks and CI until one closing slice adds them, after the operator accepts the program.
- The deny list holds the source symbols, paths, and names, and the migration vocabulary by default. The symbols come only from the programming languages of the source, and only from the tracked files that the migration covers. Distinctive names stay, common names leave, and a short source name takes the form `word:<name>`. It lives only in the workspace. `exobrain deny-scan --list <file> [<path>...]` matches it: the published `deny-scan` hook runs it in the workspace, and the reviewer runs it from the workspace on the plan, on each slice, and once at the close. Exit code 2 is an error and never a pass. Outside git, a skipped line names an entry that the scan did not read, and the reviewer returns it. `scan-excludes.txt` leaves out the exact files that sdd installed and the files that another tool rendered whole. A comparison with the commit that rendered them proves that none changed. `sdd verify` does not prove it.
- The parity map, the name map, and the read log live only in the workspace. A pipe in a cell of a map is written `\|`. The spec writer records the decision of each feature in the parity map: kept, changed, dropped, or added. The spec auditor writes the rule of each row at the audit, the test of each row at the source run, and `proven` after the last slice. JPlag or Dolos runs a similarity audit when both projects share a language, and only that case needs JPlag.
- Six roles run in separate fresh sessions: spec writer, spec auditor, build lead, test writer, builder, and reviewer. The runner opens the sessions and holds no role. `exobrain skill install --scope host` lands the skill of the roles, so a brief names only the role. The skill never lands in the new repository. `roles.md` names the role that fixes each finding. Builders never read the source and never change a test.
- The reviewer fails a slice whose test folder changed between the slice base and the slice head, a slice with a stubbed or skipped test or a failing test that no later slice owns, and a slice that the deny-list scan rejects.
- The folder `<new-project>.ws/` starts empty, or with empty folders for the workspace and the new repository and with the permanent folder of the plans. A sandbox that opens only existing folders needs all three.
- `runbook.md` runs the work in order: the workspace, the deny list, the inventory, the bundle, the audit, the design, the plan, the scaffold, the copy of the specs, the tests, the source run, the slices with their reviews, the close of the parity map, the acceptance, the closing slice, the close scan, and the removal of the plan and the workspace.

## Maintenance Notes

- This digest is generated. Regenerate it whenever the knowledge of the shelf changes. Update `last-synced` and `token-estimate` when you regenerate it. Add no guidance that the sources lack.
- The scaffold of the new repository belongs to `programming/project-bootstrap/`. This tree links it and never restates it.
- The current source files do not conflict.
