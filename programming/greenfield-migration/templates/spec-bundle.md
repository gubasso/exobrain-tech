# <New project> Specification

Copy this skeleton into the sdd instance of the clean-room workspace, as one spec per domain. Every statement uses the new name and states behavior only: no source identifier, no source path, no old name, and no mark of what changed. [Spec bundle](../spec-bundle.md) owns the rules.

## Purpose

<One paragraph: what the program is for and who uses it.>

## Goals

- <A goal, as an outcome a user sees.>

## Non-goals

- <A thing the program never does.>

## Feature inventory

| Feature   | Kind                                   | Rules                  |
| --------- | -------------------------------------- | ---------------------- |
| <feature> | <resource, function, or top-level API> | `<domain>:<rule-slug>` |

## Requirements

### `<domain>:<rule-slug>` — <Rule title>

WHEN <trigger>, the program MUST <response>.

#### Scenario: <A concrete case>

- GIVEN <a starting state>
- WHEN <the caller acts>
- THEN <what the caller sees: output, exit code, or file>

Verify: <the command that checks the rule in the new repository>

## Interface contracts

One contract per public interface, in the companion folder `SPEC-<domain>/` of this spec. Print the skeleton of a contract with `sdd template interface-contract`. A contract covers each item of the public API line:

- commands and flags
- exit codes
- file formats
- configuration keys
- environment variables
- machine output
- error codes
