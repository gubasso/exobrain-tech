# Program Specification

## Purpose

Rules that hold for the whole of `<new-project>`: <the shared subjects, such as the exit codes, the machine output, and the errors>. The goals, the non-goals, and the feature inventory are in [the overview](./SPEC-program/overview.md).

## Requirements

### `program:<rule-slug>` — <Rule title, as a statement>

When <trigger>, the program MUST <response>.

<A link to `SPEC-program/interface-contract.md`, where that contract states the exact form.>

#### Scenario: <A concrete case>

- GIVEN <a starting state>
- WHEN <the caller acts>
- THEN <what the caller sees: output, exit code, or file>

Verify: <the command that checks the rule in the new repository>
