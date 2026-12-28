# Doctor Specification

<!--TOC-->

- [Purpose](#purpose)
- [Requirements](#requirements)
  - [`doctor:reports-every-finding` — doctor reports every finding in one run](#doctorreports-every-finding--doctor-reports-every-finding-in-one-run)
    - [Scenario: Two parts of the setup are broken](#scenario-two-parts-of-the-setup-are-broken)
  - [`doctor:source-checkout-is-exobrain-tech` — The checkout is proven by its content](#doctorsource-checkout-is-exobrain-tech--the-checkout-is-proven-by-its-content)
    - [Scenario: A fork has another name](#scenario-a-fork-has-another-name)
  - [`doctor:source-tag-is-the-running-release` — The checkout holds the tag of the running binary](#doctorsource-tag-is-the-running-release--the-checkout-holds-the-tag-of-the-running-binary)
    - [Scenario: A developer runs a build of the next version](#scenario-a-developer-runs-a-build-of-the-next-version)
  - [`doctor:tools-follow-the-source` — gh is needed only without a checkout](#doctortools-follow-the-source--gh-is-needed-only-without-a-checkout)
    - [Scenario: A host without gh has a checkout](#scenario-a-host-without-gh-has-a-checkout)
  - [`doctor:skills-match-the-landing` — Each landing matches its record and the running binary](#doctorskills-match-the-landing--each-landing-matches-its-record-and-the-running-binary)
    - [Scenario: A host updates exobrain and not the skills](#scenario-a-host-updates-exobrain-and-not-the-skills)
  - [`doctor:skills-have-one-owner` — A skill in both scopes is a failure](#doctorskills-have-one-owner--a-skill-in-both-scopes-is-a-failure)
    - [Scenario: A project pins exobrain on a host that also installs it](#scenario-a-project-pins-exobrain-on-a-host-that-also-installs-it)
  - [`doctor:reads-only` — doctor changes nothing and uses no network](#doctorreads-only--doctor-changes-nothing-and-uses-no-network)
    - [Scenario: An agent runs the doctor before each step](#scenario-an-agent-runs-the-doctor-before-each-step)
  - [`doctor:exit-codes` — doctor exits by what it found](#doctorexit-codes--doctor-exits-by-what-it-found)
    - [Scenario: A host has no checkout and no landing](#scenario-a-host-has-no-checkout-and-no-landing)
- [Unenforced](#unenforced)

<!--TOC-->

## Purpose

These rules govern `exobrain doctor`, the verb of the `exobrain` binary that checks the setup that the exobrain skills need. An agent runs it before it starts the work of a skill. This spec owns the checks, what each one accepts, the report, and the exit codes. `programming/cli-design/06-preflight-and-health-checks.md` states the practice of a doctor command, and these rules follow it. `SPEC-skill-landing.md` owns the landing that the doctor reads, and `SPEC-cli.md` owns the output streams. `exobrain host-check` checks the host tools of a project, and `exobrain outdated` reports what is behind. The doctor repeats neither.

## Requirements

### `doctor:reports-every-finding` — doctor reports every finding in one run

`exobrain doctor` MUST run every check before it exits, and MUST print each finding as one line on stdout with the ID of the check, a status, and a message. A check that finds several causes prints one line for each. The IDs are stable, and they print in this order:

| Category  | ID                | What it checks                                           |
| --------- | ----------------- | -------------------------------------------------------- |
| `tools`   | `tool-git`        | `git` is on the `PATH`                                   |
| `tools`   | `tool-gh`         | `gh` is on the `PATH`, when `EXOBRAIN_TECH` is not set   |
| `sources` | `source-checkout` | `EXOBRAIN_TECH` names a checkout of exobrain-tech        |
| `sources` | `source-tag`      | The checkout holds the release tag of the running binary |
| `skills`  | `skills-host`     | The landing of the host scope                            |
| `skills`  | `skills-project`  | The landing of the project scope                         |
| `skills`  | `skills-owner`    | No skill has a copy in both scopes                       |

The status is one of these:

- `OK`: the check passes.
- `NOTE`: there is nothing to check, or a failure of another line stops the check.
- `FAIL`: a skill can fail or read a wrong text. The line names the cause and ends with `Next:` and the next action.

The last line holds the version of the binary and the count of failures. `exobrain doctor <tools|sources|skills>` prints one category. A `FAIL` of the category `tools` prints in every category, because the other checks need the tools. With or without a category, `--json` prints one object with these keys:

- `schema_version`, which is 1, the version of this form
- `version`, the version of the binary
- `failed`, the count of failures
- `checks`, with `id`, `status` in lowercase, `message`, and `next` for each finding, where `next` is `null` without a failure

#### Scenario: Two parts of the setup are broken

- GIVEN `EXOBRAIN_TECH` names a missing folder, and a person edited a landed `SKILL.md`
- WHEN an agent runs `exobrain doctor`
- THEN one run prints a `FAIL` line for `source-checkout` and one for `skills-project`, and each line holds its own next action

Verify: `cargo nextest run -E 'test(doctor_reports)'`

### `doctor:source-checkout-is-exobrain-tech` — The checkout is proven by its content

When `EXOBRAIN_TECH` is set, `source-checkout` MUST pass only if the variable names a folder that meets all of these conditions:

- The path is absolute, and the folder exists.
- The folder is the root of a git work tree.
- The commit that is checked out there holds `crates/exobrain/Cargo.toml`, and the package in it is named `exobrain`.

The content is the proof, and never the folder name or the remote. A linked worktree and a fork therefore pass, and another git repository fails. The message of a failure holds the path. An unset or empty variable is a note, because the skills then read exobrain-tech from GitHub.

#### Scenario: A fork has another name

- GIVEN a clone of a fork in the folder `my-notes`, whose remote names another owner
- WHEN `EXOBRAIN_TECH` names that folder
- THEN `source-checkout` passes

Verify: `cargo nextest run -E 'test(doctor_source_checkout)'`

### `doctor:source-tag-is-the-running-release` — The checkout holds the tag of the running binary

When `source-checkout` passes, `source-tag` MUST fail if the checkout holds no tag `v<version>` of the running binary. The next action is `git -C "$EXOBRAIN_TECH" fetch --tags`.

A local read cannot tell a tag that nobody fetched from a tag that does not exist. The next action therefore also covers a tag that is still missing after the fetch. The remote is then a fork without the tag, or the binary is a development build with no release. The way on is a fetch from the upstream repository, or a released binary.

#### Scenario: A developer runs a build of the next version

- GIVEN a build whose version has no tag yet
- WHEN `exobrain doctor` runs with a checkout in `EXOBRAIN_TECH`
- THEN `source-tag` fails, and the line names the fetch and the development build

Verify: `cargo nextest run -E 'test(doctor_source_tag)'`

### `doctor:tools-follow-the-source` — gh is needed only without a checkout

`tool-git` MUST fail when `git` is not on the `PATH`, and `tool-gh` MUST fail when `gh` is not on the `PATH` and `EXOBRAIN_TECH` is not set. With the variable set, `tool-gh` is a note. Without `git`, each check that needs it is a note that names `git`, so one cause prints one failure.

#### Scenario: A host without gh has a checkout

- GIVEN a host without `gh`, and a valid checkout in `EXOBRAIN_TECH`
- WHEN `exobrain doctor` runs
- THEN no check fails, because the skills read each chapter through `git`

Verify: `cargo nextest run -E 'test(doctor_tools)'`

### `doctor:skills-match-the-landing` — Each landing matches its record and the running binary

`skills-host` and `skills-project` MUST compare each landing with its record and with the skills of the running binary, and MUST fail with a separate line for each of these causes:

| Cause                                               | Next action                                                        |
| --------------------------------------------------- | ------------------------------------------------------------------ |
| A run stopped before it finished                    | The `exobrain skill` command that repairs the landing              |
| A file is missing                                   | The same command                                                   |
| A file is from another version                      | The same command                                                   |
| A file is no longer part of a skill                 | The same command                                                   |
| A person edited a file                              | Move the file away, then the same command                          |
| No record lists a file in a skill folder            | Move the file out of the skill folder                              |
| A newer binary wrote the record                     | Run the newer binary, or uninstall and land the skills again       |
| The record or a skill folder cannot be read or used | Repair what the message names, or move it away and land them again |

At the project scope, the command names the landed skills and says that the `exobrain` that the project pins runs it. Beside a newer record, the three causes that only compare the versions do not print. A record of an older version passes when every file still holds the bytes of the running binary.

A scope with no landing is a note. A working folder outside every git work tree is a note for the project scope, and so is a work tree whose root is the home. A repository that git cannot open is a failure.

#### Scenario: A host updates exobrain and not the skills

- GIVEN a host landing of an older version, one of whose files changed since
- WHEN `exobrain doctor` runs with the new binary
- THEN `skills-host` names that file as one of another version, with `exobrain skill install --scope host` as the next action

Verify: `cargo nextest run -E 'test(doctor_skills)'`

### `doctor:skills-have-one-owner` — A skill in both scopes is a failure

If a skill of the binary has a copy in the project and in the host scope, then `skills-owner` MUST fail and name the skill. The host copy hides the project copy in Claude Code. The next action keeps the scope where `exobrain` is installed. When only one scope can be read, the check is a note.

#### Scenario: A project pins exobrain on a host that also installs it

- GIVEN `exobrain-hooks-setup` landed in the project and at the host scope, each one unedited
- WHEN `exobrain doctor` runs in the project
- THEN both landings pass, and `skills-owner` fails with `exobrain skill uninstall --scope`

Verify: `cargo nextest run -E 'test(doctor_skills_owner)'`

### `doctor:reads-only` — doctor changes nothing and uses no network

`exobrain doctor` MUST only read local files and run local `git` queries, and it writes no file and no cache. The git queries fetch no object, also in a partial clone. The doctor uses the code that the other verbs use for the same fact: the tool lookup, the identity of a checkout, and the inspection of a landing.

#### Scenario: An agent runs the doctor before each step

- GIVEN a home, a project with a landing, and a checkout
- WHEN `exobrain doctor` runs
- THEN no file under them changes

Verify: `cargo nextest run -E 'test(doctor_reads_only)'`

### `doctor:exit-codes` — doctor exits by what it found

`exobrain doctor` MUST exit with one of these codes:

- 0 when no printed check fails
- 1 when at least one printed check fails
- 2 on a usage error

#### Scenario: A host has no checkout and no landing

- GIVEN `git` and `gh` on the `PATH`, no `EXOBRAIN_TECH`, and no landed skill
- WHEN `exobrain doctor` runs
- THEN it prints notes and exits 0

Verify: `cargo nextest run -E 'test(doctor)'`

## Unenforced

No command decides these rules, or a command decides only part of each. A reviewer confirms the rest.

| Rule                | Reviewer confirms                                                                          |
| ------------------- | ------------------------------------------------------------------------------------------ |
| `doctor:reads-only` | No check opens a connection, and each check calls the code that the other verbs use for it |
