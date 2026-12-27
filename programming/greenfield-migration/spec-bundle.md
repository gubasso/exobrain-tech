# Spec Bundle

The spec bundle is the written statement of behavior that the new project is built from. The spec writer writes it in the sdd instance of the clean-room workspace, from the source project and the decisions of the operator. Every later role reads the bundle and never the source. [`templates/spec-bundle.md`](./templates/spec-bundle.md) is its skeleton.

## What the bundle holds

- Goals: what the program is for, in one paragraph.
- Non-goals: what the program never does.
- A feature inventory: one line per feature, at the level of a resource, a function, or a top-level API. It holds each feature that the operator kept, changed, or added, and says nothing of a dropped one.
- Behavior requirements in EARS form, each with its stable rule ID and its GIVEN/WHEN/THEN scenarios. EARS, the Easy Approach to Requirements Syntax, phrases each rule with one trigger and one response.
- The interface contracts of the public API line, one per interface, from `sdd template interface-contract`.

The bundle holds no implementation detail. It names no source identifier, no source path, no source file layout, and no old name. A requirement states what a caller sees, never how the program produces it. The spec writer states the contract of a callee before the contracts of its callers, because a fix to a callee contract otherwise breaks each caller spec.

The specs say what the program does. The plan of the build says how the build gets there. The plan refers to the specs, and the specs never refer to the plan.

The bundle uses the sdd conventions as they are. A requirement carries a `Verify:` line, a schema or a fixture sits in the `SPEC-<domain>/` companion folder of its spec, and the coverage markers `SATISFIES` and `VERIFIES <rule-id>` tie code and tests to rules in the new repository.

## The public API line

Anything that a user or a script parses is behavior. For a kept feature, the new project must match it:

- commands and flags
- exit codes
- file formats
- configuration keys
- environment variables
- machine output, such as JSON on stdout
- error codes

Prose for humans is free. A help text, a log line, or an error sentence can change, unless a script parses it. An item that does not fit the idioms of the new stack can change too, for example a flag spelling that the CLI conventions of the new stack forbid. The bundle then states the new form as the only form.

## The new name

The new project takes a new name, and the new name wins over the old form of every name-bearing item:

- the binary name
- a configuration path
- an environment variable prefix
- a file extension or a magic string that carries the name

The bundle states each item only in its new form. The old form lives in the name map of the workspace, [`templates/name-map.md`](./templates/name-map.md), which the spec auditor uses for the source run. The name map never enters the bundle or the new repository.

## No migration marks

No item is marked as changed, redesigned, new, or kept. The bundle states every feature and every API as a plain feature that was always there. The new project never learns that it comes from a migration, and never learns which feature existed before. Its decision records hold only its own choices, as the records of a fresh project do.

The decision of each feature, kept, changed, dropped, or added, lives only in the parity map of the workspace. The bundle never carries one.

## Worked scenario

The operator keeps the `list` command of the source. The source `jotter` reads `JOTTER_DIR` and writes notes as files with a `.jot` extension. Its `list` command prints one line per note, and a script of its users parses that line.

1. The spec writer reads `jotter list` and its output.
2. The spec writer writes this requirement in the bundle:

   ```markdown
   ### `notes:list-prints-one-line-per-note` — List prints one line per note

   WHEN the user runs `notewell list`, the program MUST print one line per note, as `<id>\t<title>`, sorted by id.

   #### Scenario: Two notes exist

   - GIVEN `NOTEWELL_DIR` holds the notes `1.note` and `2.note`
   - WHEN the user runs `notewell list`
   - THEN stdout holds two lines, `1\t<title>` and `2\t<title>`, and the exit code is 0
   ```

3. The spec writer adds three rows to the name map: `jotter` to `notewell`, `JOTTER_DIR` to `NOTEWELL_DIR`, and `.jot` to `.note`.
4. The spec auditor reads the requirement. It names no bash function, no source path, and no old name, and it states the line format that the script parses. The auditor accepts it.

## References

- [EARS](https://alistairmavin.com/ears/), the requirement syntax.
- [Tests and the source run](./tests-and-the-source-run.md) states how the name map drives the source run.
