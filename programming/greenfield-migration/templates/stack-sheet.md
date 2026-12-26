# Stack Sheet: <new project>

The stack sheet names the tech stack of the new project. Every role after the spec writer reads it beside the spec bundle. Each line links one exobrain-tech shelf that the stack uses, as `$EXOBRAIN_TECH/<path>`, and states what the new project takes from it.

## Stack

- Language: <language>, by `$EXOBRAIN_TECH/languages/<language>/`.
- Implementation kind: <CLI, library, or service>, by `$EXOBRAIN_TECH/languages/<language>/project-bootstrap-spec/<kind>.md`.

## Shelves

- `$EXOBRAIN_TECH/programming/project-bootstrap/runbook.md`: the scaffold of the new repository.
- `$EXOBRAIN_TECH/languages/<language>/project-bootstrap-spec/`: the toolchain, the layout, and the quality gates of the language.
- `$EXOBRAIN_TECH/programming/cli-design/`: the conventions of the command-line interface, for a CLI.
- `$EXOBRAIN_TECH/company-tech-stack/<stack>/`: the reference stack, where the project joins one.
- `$EXOBRAIN_TECH/workflows/check-classification.md`: where each check of the new project runs.

## Program under test

- Setting: `<NEW_PROJECT>_BIN`, the path of the program that the black-box tests run.
- Default: <the build output of the stack, such as `target/debug/<new-project>`>.
- Test folder: `<tests/>`, which no builder changes.
