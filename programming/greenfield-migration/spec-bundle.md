# Spec Bundle

The spec bundle is the written statement of behavior that the new project is built from. The spec writer writes it in the sdd instance of the clean-room workspace, from the source project and the decisions of the operator. Every later role reads the bundle and never the source. [`templates/`](./templates/README.md#the-spec-templates) holds the skeleton of each part.

## What the bundle holds

- Behavior requirements in EARS form, each with its stable rule ID and its GIVEN/WHEN/THEN scenarios. EARS, the Easy Approach to Requirements Syntax, phrases each rule with one trigger and one response.
- The interface contracts of the public API line, one per domain that has a public interface.
- The goals: the outcomes that a user sees.
- The non-goals: what the program never does.
- One feature inventory for the whole program: one line per feature, at the level of a resource, a function, or a top-level API. It holds each feature that the operator kept, changed, or added, and says nothing of a dropped one. Each line names the rule IDs of its feature.

Each part has its own file under `_docs/specs/`:

| File                                  | Holds                                                                                    |
| ------------------------------------- | ---------------------------------------------------------------------------------------- |
| `SPEC-<domain>.md`                    | The purpose and the requirements of one domain                                           |
| `SPEC-<domain>/interface-contract.md` | The interface contract of that domain, from `sdd template interface-contract`            |
| `SPEC-program.md`                     | The purpose and the requirements that hold for the whole program, such as its exit codes |
| `SPEC-program/overview.md`            | The goals, the non-goals, and the feature inventory of the program                       |

The hooks of sdd hold a spec to two sections, `## Purpose` and `## Requirements`, and reject any other section except `## Unenforced`. The goals, the inventory, and the contracts are therefore companion files. A spec takes the `## Unenforced` table only when no command decides a rule, or a part of it.

The overview holds no rule. A goal or a non-goal that a test can check becomes a requirement too. The rule IDs of the inventory change in the same commit as the specs.

The bundle holds no implementation detail. It names no source identifier, no source path, no source file layout, and no old name. A requirement states what a caller sees, never how the program produces it. The spec writer states the contract of a callee before the contracts of its callers, because a fix to a callee contract otherwise breaks each caller spec.

### The facts of an outside program in a contract

A fact of an outside program that the product calls is no implementation detail. It says what that program accepts and returns, never how the source uses it. [Contamination](./contamination.md#the-facts-of-an-outside-program) says when a contract must hold the facts, and when the build side reads the documentation of the program instead.

The skeleton of sdd has no section for these facts, so the spec writer adds `## Outside programs` to the contract. Each `Rule` cell names the rule that needs the program:

```markdown
## Outside programs

| Program | Facts                | Rule                                |
| ------- | -------------------- | ----------------------------------- |
| `git`   | Public documentation | `history:log-shows-the-last-change` |
| `<cmd>` | Every fact is below  | `sync:sync-sends-each-changed-note` |

### `<cmd>`

This contract holds every fact of `<cmd>` that the product needs.

- `<cmd> push <file>` accepts one file. It prints one JSON object with the key `id`, and exits 0.
- It exits 3 when the server refuses the file.
```

The specs say what the program does. The plan of the build says how the build gets there. The plan refers to the specs, and the specs never refer to the plan.

The bundle uses the sdd conventions as they are. A requirement carries a `Verify:` line, a schema or a fixture sits beside the interface contract in the `SPEC-<domain>/` companion folder, and the coverage markers `SATISFIES` and `VERIFIES <rule-id>` tie code and tests to rules in the new repository.

A contract that holds every fact gives no reason for it, and the reason stands in no file that the build side reads. The spec auditor accepts such a contract only when the facts are complete.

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
2. The spec writer writes this requirement in `SPEC-notes.md`:

   ```markdown
   ### `notes:list-prints-one-line-per-note` — List prints one line per note

   WHEN the user runs `notewell list`, the program MUST print one line per note, as `<id>\t<title>`, sorted by id.

   #### Scenario: Two notes exist

   - GIVEN `NOTEWELL_DIR` holds the notes `1.note` and `2.note`
   - WHEN the user runs `notewell list`
   - THEN stdout holds two lines, `1\t<title>` and `2\t<title>`, and the exit code is 0
   ```

3. The spec writer adds the row `List the notes` to the feature inventory in `SPEC-program/overview.md`, with the rule ID `notes:list-prints-one-line-per-note`.
4. The spec writer adds three rows to the name map: `jotter` to `notewell`, `JOTTER_DIR` to `NOTEWELL_DIR`, and `.jot` to `.note`.
5. The spec auditor reads the requirement. It names no bash function, no source path, and no old name, and it states the line format that the script parses. The auditor accepts it.

## References

- [EARS](https://alistairmavin.com/ears/), the requirement syntax.
- [Tests and the source run](./tests-and-the-source-run.md) states how the name map drives the source run.
