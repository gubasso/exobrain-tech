# Stack Sheet: <new project>

The stack sheet names the tech stack and the structure of the new project. The operator and the build lead agree on it, and the build lead writes it. Each role that writes or judges the new repository reads it beside the specs. Each line links one exobrain-tech shelf that the stack uses, as `$EXOBRAIN_TECH/<path>`, and states what the new project takes from it.

## Stack

- Language: <language>, by `$EXOBRAIN_TECH/languages/<language>/`.
- Implementation kind: <CLI, library, or service>, by `$EXOBRAIN_TECH/languages/<language>/project-bootstrap-spec/<kind>.md`.

## Structure

- <A part of the new project, such as a crate, a module, or a service>: <what it owns>.

## Shelves

- `$EXOBRAIN_TECH/programming/project-bootstrap/runbook.md`: the scaffold of the new repository.
- `$EXOBRAIN_TECH/languages/<language>/project-bootstrap-spec/`: the toolchain, the layout, and the quality gates of the language.
- `$EXOBRAIN_TECH/programming/cli-design/`: the conventions of the command-line interface, for a CLI.
- `$EXOBRAIN_TECH/company-tech-stack/<stack>/`: the reference stack, where the project joins one.
- `$EXOBRAIN_TECH/programming/testing/check-classification.md`: where each test, linter, and other check of the new project runs, and what it costs.

## Program under test

- Setting: `<NEW_PROJECT>_BIN`, the path of the program that the black-box tests run.
- Default: <the build output of the stack, such as `target/debug/<new-project>`>.
- Command of the acceptance tests: `<command>`, in the hooks and CI from the scaffold on.
- Command of the source run: `<command>`, with the flag that also runs the marked tests, such as `--run-ignored all`.
- Mark of a test of unbuilt work: `<the native mark of the test runner, such as #[ignore = "<reason>"]>`.
- Test folder: `<tests/>`, where a builder only removes the marks of its slice.
