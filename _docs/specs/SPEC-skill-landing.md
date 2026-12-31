# Skill Landing Specification

<!--TOC-->

- [Purpose](#purpose)
- [Requirements](#requirements)
  - [`skill-landing:the-caller-names-the-scope` — The caller names the scope](#skill-landingthe-caller-names-the-scope--the-caller-names-the-scope)
    - [Scenario: A call names no scope](#scenario-a-call-names-no-scope)
  - [`skill-landing:installs-plain-copies` — install lands plain copies in both skill folders](#skill-landinginstalls-plain-copies--install-lands-plain-copies-in-both-skill-folders)
    - [Scenario: A project lands its second skill after a pin move](#scenario-a-project-lands-its-second-skill-after-a-pin-move)
  - [`skill-landing:the-record-attributes-each-file` — A record attributes each landed file](#skill-landingthe-record-attributes-each-file--a-record-attributes-each-landed-file)
    - [Scenario: A person edits a landed file](#scenario-a-person-edits-a-landed-file)
  - [`skill-landing:moves-only-its-own-files` — install moves only the files that are its own](#skill-landingmoves-only-its-own-files--install-moves-only-the-files-that-are-its-own)
    - [Scenario: A host goes back to an older exobrain](#scenario-a-host-goes-back-to-an-older-exobrain)
  - [`skill-landing:repairs-a-stopped-run` — The next run repairs a stopped one](#skill-landingrepairs-a-stopped-run--the-next-run-repairs-a-stopped-one)
    - [Scenario: A first landing stops after three files](#scenario-a-first-landing-stops-after-three-files)
  - [`skill-landing:stays-in-its-target` — A run changes nothing outside its target](#skill-landingstays-in-its-target--a-run-changes-nothing-outside-its-target)
    - [Scenario: A cloned project links its skill folder to the home](#scenario-a-cloned-project-links-its-skill-folder-to-the-home)
  - [`skill-landing:uninstalls-only-its-own-files` — uninstall removes only the files that are its own](#skill-landinguninstalls-only-its-own-files--uninstall-removes-only-the-files-that-are-its-own)
    - [Scenario: A person keeps notes beside a landed skill](#scenario-a-person-keeps-notes-beside-a-landed-skill)
  - [`skill-landing:warns-about-the-other-scope` — A skill in both scopes gets a warning](#skill-landingwarns-about-the-other-scope--a-skill-in-both-scopes-gets-a-warning)
    - [Scenario: The host holds an older copy](#scenario-the-host-holds-an-older-copy)
  - [`skill-landing:names-an-old-host-landing` — A command names a host landing older than the binary](#skill-landingnames-an-old-host-landing--a-command-names-a-host-landing-older-than-the-binary)
    - [Scenario: The host updates exobrain and not its skills](#scenario-the-host-updates-exobrain-and-not-its-skills)
  - [`skill-landing:exit-codes` — A landing exits by what it did](#skill-landingexit-codes--a-landing-exits-by-what-it-did)
    - [Scenario: The disk refuses a write](#scenario-the-disk-refuses-a-write)

<!--TOC-->

## Purpose

These rules govern how the embedded agent skills of the `exobrain` binary land where an agent discovers them, and how the user learns that a landing is old. `exobrain skill install` and `exobrain skill uninstall` change a landing. Most other commands compare the host landing with the binary. This spec owns the two scopes, the landing record, what a run changes and keeps, the exit codes, and the line about an old host landing. `SPEC-cli.md` owns the skills that the binary carries, the verbs that print them, and the output streams. `programming/agent-integration/skills-follow-the-install-scope.md` states the practice for every tool that ships skills, and these rules follow it. `tools/claude-code/skills.md` and `tools/codex/skills.md` date the folders that each runtime reads.

## Requirements

### `skill-landing:the-caller-names-the-scope` — The caller names the scope

`exobrain skill install` and `exobrain skill uninstall` MUST take `--scope host` or `--scope project`, and MUST exit 2 without it. The binary never guesses the scope.

- `--scope project` is for a binary that a project pins. The target is the root of the git work tree that holds the working folder. `install` takes the name of each skill to land, and exits 2 with no name. A skill that must stay out of a project then reaches it only when a call names it.
- `--scope host` is for a binary that the host installs. The target is the home. `install` lands every skill, and exits 2 with a name.

A work tree whose root is the home is no project, so `--scope project` exits 2 there.

#### Scenario: A call names no scope

- GIVEN a project that pins `exobrain`, on a host that also installs it
- WHEN an agent runs `exobrain skill install exobrain-hooks-setup`
- THEN the command exits 2 and writes nothing, in the project and in the home

Verify: `cargo nextest run -E 'test(skill_landing_the_caller_names_the_scope)'`

### `skill-landing:installs-plain-copies` — install lands plain copies in both skill folders

`exobrain skill install` MUST write each file of each skill, byte for byte, as a plain file under `.claude/skills/<name>/` and under `.agents/skills/<name>/` of the target. A landing in one scope changes no file of the other scope. A second run of the same binary changes no file.

At the project scope, a run also moves every skill that is landed there already, because the record holds one version. The output names each skill that moved although the call did not name it. Before the first change, the command prints the target and each file that it will write or delete.

#### Scenario: A project lands its second skill after a pin move

- GIVEN a project whose record names an older version and the skill `exobrain-hooks-setup`
- WHEN the project runs `exobrain skill install --scope project` with the name of another skill
- THEN both skills hold the bytes of the running binary, and the output names `exobrain-hooks-setup` as also moved

Verify: `cargo nextest run -E 'test(skill_landing_installs_plain_copies)'`

### `skill-landing:the-record-attributes-each-file` — A record attributes each landed file

Each landing MUST keep one JSON record with `schema` 1, the `version` of the binary, and under `skills` the name of each skill with each of its files and their SHA-256 digests. A file path is relative to the target.

| Scope   | Record                                                       |
| ------- | ------------------------------------------------------------ |
| project | `.exobrain/skills.json`, which the project commits           |
| host    | `${XDG_STATE_HOME:-$HOME/.local/state}/exobrain/skills.json` |

At the host scope, a run also brings the list of created files up to date, as [`SPEC-uninstall.md`](./SPEC-uninstall.md) states.

A landed file carries no version stamp. The module `landing` of the crate reads a landing without a change to it. It compares each file with the digests of the record and with the embedded skills, and it names each skill that both scopes hold. A record that does not parse, or that has another schema, stops every run before it changes a file.

#### Scenario: A person edits a landed file

- GIVEN a landing whose record holds the digest of a `SKILL.md`
- WHEN a person changes one word of that file
- THEN the digest no longer matches, and the inspection reports the file as edited and every other file as current

Verify: `cargo nextest run -E 'test(skill_landing_records) + test(skill_landing_refuses_an_unreadable_record)'`

### `skill-landing:moves-only-its-own-files` — install moves only the files that are its own

A file is the binary's own when its digest is one that the record holds for its path. `exobrain skill install` MUST treat each file by that test:

| File                                                        | What the run does                           |
| ----------------------------------------------------------- | ------------------------------------------- |
| Its own, and the binary carries other bytes                 | Replaces it                                 |
| Its own, and the binary no longer carries it                | Deletes it                                  |
| In the record, and absent from the disk                     | Writes it, where the binary carries it      |
| Edited                                                      | Reports it, and keeps it and its entry      |
| In a skill folder that the run lands, and not in the record | Names it, stops, and changes no file at all |

An edited file keeps its entry in the record, also when the binary no longer carries the file. Without the entry, the skill folder holds a file that no record lists, and every later landing stops. When its owner deletes the file, the next run drops the entry or writes the current file.

A folder that has the name of a skill, and that no record lists, stops the landing whatever its bytes are. No flag replaces it.

A record of a newer version stops `install`. The message names both versions and two ways on: the newer binary, or `exobrain skill uninstall` and then `install` with the older one.

#### Scenario: A host goes back to an older exobrain

- GIVEN a host landing that a newer `exobrain` wrote, and a host that now runs an older one
- WHEN `exobrain skill install --scope host` runs
- THEN it exits 2 and changes nothing, and `exobrain skill uninstall --scope host` followed by the same `install` lands the skills of the older version

Verify: `cargo nextest run -E 'test(skill_landing_moves_only_its_own_files)'`

### `skill-landing:repairs-a-stopped-run` — The next run repairs a stopped one

A run MUST leave no state that the next run cannot repair. Before the first write, the run lists the digest of each file that it is about to write in `skills.pending.json`, beside the record. It writes each file whole, through a temporary file and a rename. It writes the record last, and then removes the pending file. A digest in the pending file counts as the binary's own, so the next run attributes what a stopped run left, at any version. `uninstall` reads the pending file too.

One run at a time changes a target. A run holds a lock on the target folder, which the kernel releases when the process ends, and a second run exits 2.

#### Scenario: A first landing stops after three files

- GIVEN a project with no record, where a run stopped after it wrote three files
- WHEN the same command runs again
- THEN it finishes the landing and writes the record, and does not take the three files for the work of a person

Verify: `cargo nextest run -E 'test(skill_landing_repairs_a_stopped_run) + test(skill_landing_runs_one_at_a_time)'`

### `skill-landing:stays-in-its-target` — A run changes nothing outside its target

A run MUST change no file outside its target and its record folder, except the uninstall script that `uninstall:the-script-comes-from-the-template` adds at the host scope:

- A skill folder or a project record folder that a symbolic link takes out of the target stops the run. A link that stays in the target passes, such as `.claude/skills` as a link to `.agents/skills`.
- A run follows no link inside the folder of a skill. A linked file or folder there counts as unlisted or edited.
- A path of the record that is not a file in a skill folder of the target stops the run, because a cloned project can hold any record.

#### Scenario: A cloned project links its skill folder to the home

- GIVEN a cloned project whose `.claude/skills` is a link to a folder of the home
- WHEN `exobrain skill install --scope project` runs there
- THEN it exits 2, names the link, and writes nothing in either place

Verify: `cargo nextest run -E 'test(skill_landing_stays_in_its_target)'`

### `skill-landing:uninstalls-only-its-own-files` — uninstall removes only the files that are its own

`exobrain skill uninstall` MUST delete each file that the record lists and nobody edited, then each skill folder that this leaves empty, and then the record. It keeps and names each edited file, and it keeps each file that the record does not list. A target with no landing exits 0. `uninstall` accepts the record of a newer version, because the digests alone decide what it deletes.

#### Scenario: A person keeps notes beside a landed skill

- GIVEN a landed skill folder that also holds `notes.md` of a person
- WHEN `exobrain skill uninstall` runs in that scope
- THEN the landed files are gone, and `notes.md` stays

Verify: `cargo nextest run -E 'test(skill_landing_uninstalls_only_its_own_files)'`

### `skill-landing:warns-about-the-other-scope` — A skill in both scopes gets a warning

When `exobrain skill install` lands a skill that the other scope holds too, it MUST print one warning on stderr for that skill, with the other scope and its folder. The warning does not change the exit code. At the host scope, the other scope is the project of the working folder, where there is one.

#### Scenario: The host holds an older copy

- GIVEN a home that holds `exobrain-hooks-setup`
- WHEN a project lands the skill at its own pin
- THEN the landing succeeds, and the warning says that Claude Code reads the copy of the host

Verify: `cargo nextest run -E 'test(skill_landing_warns_about_the_other_scope)'`

### `skill-landing:names-an-old-host-landing` — A command names a host landing older than the binary

When the record of the host scope names an older version than the running binary, each command MUST print this one line on stderr, before its own output:

```text
exobrain: the skills in the home are from exobrain <record>, and this is <binary>; if the host runs <binary>, run `exobrain skill install --scope host`
```

The line has a condition, because the binary cannot know who installed it. A project can pin a newer binary than the host runs, and the skills of the host follow the binary of the host.

The line changes no file, no exit code, and nothing on stdout. No record, the same version, and a newer version print nothing. A record that does not parse prints nothing here either, because `exobrain doctor` and the next landing report it. An old landing in a project gets no line, because the change that moves the pin also moves its skills.

These commands print no line in any state:

- `skill install`, `skill uninstall`, and `uninstall`, because they change the landing themselves.
- Each command of `git-save`. `git-save run` stands behind each git call.
- Each command with `--json`, because an error is then one object on stderr. `doctor --json` still reports each landed file that differs from the binary.
- `store-guard --daily`, because it prints nothing where it finds nothing. The `.envrc` of a project can run `outdated` beside it, which prints the line.
- `completion` and `man`, because a shell can load the script at each start.
- `deny-scan`, because stderr names only what the scan skipped or could not read.

#### Scenario: The host updates exobrain and not its skills

- GIVEN a host landing that exobrain 4.0.0 wrote, and a host that now runs 4.1.0
- WHEN a person runs `exobrain doctor`
- THEN stderr holds the one line with both versions, stdout holds the report, and the exit code is the one of the doctor

Verify: `cargo nextest run -E 'test(skill_landing_names_an_old_host_landing)'`

### `skill-landing:exit-codes` — A landing exits by what it did

`exobrain skill install` and `exobrain skill uninstall` MUST exit with one of these codes:

- 0 when the run did all of its work
- 1 when the run did its work and kept at least one edited file
- 2 when the run stopped

A run that exits 2 changed no skill file, or it names each skill file that it changed.

#### Scenario: The disk refuses a write

- GIVEN a project whose `.claude/skills` is read-only
- WHEN a landing writes the files under `.agents/skills` and then fails at the first one under `.claude/skills`
- THEN it exits 2, names each file that it wrote, and says that the same command repairs the landing

Verify: `cargo nextest run -E 'test(skill_landing)'`
