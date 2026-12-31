# Task: test-writer

Land the acceptance tests and the static checks of the new repository, before the first build slice. Follow `$EXOBRAIN_TECH/programming/greenfield-migration/tests-and-the-source-run.md`.

## Reads

- The specs in `docs/specs/` of the new repository: `SPEC-program/overview.md` first, for the features that exist. Then each spec with its interface contract.
- `stack-sheet.md` of the workspace, and the exobrain-tech shelves that it links.
- The official public documentation and the help text of each outside program that a spec or an interface contract names, for facts only, by general rule 17 of the skill.

## Writes

- The acceptance tests and the static checks, in the test folder of the new repository.
- The line of this session in `read-log-build.md` of the workspace.

## Never touches

- The source project. Take no output of it as the expected result of a test.
- `accepted-limits.md` and `source-comparison.md` of the workspace, where they exist.
- `read-log-spec.md` of the workspace. It names the source.
- The parity map, the name map, the deny list, the plan of the build, and the code of the new repository.

## Execution

1. Write each test in the language of the new stack, from the English text of the specs only: a requirement, with the interface contract that it links. The overview holds no rule, so write no test from it. Only a fact of an outside program can come from its documentation. A rule whose `Verify:` line names a reviewer and no command gets no test. Never reuse, port, or mirror a test of another project.
2. Test high-level behavior and APIs only: run the program as a caller does, through its CLI or its HTTP interface. Test a protection also in the state where the program must create the thing that it protects, not only where that thing already exists. A test and its helpers touch only processes, files, and services that the test started or created. Never read the environment of another process, because it can hold a secret.
3. Follow `sdd method acceptance-tests` for the form of a test and its `VERIFIES` marker. Set the native mark of the test runner on each test that the program cannot pass yet, with its reason in the words of the specs. Only you set a mark, and the builder of the slice removes it.
4. Take the program under test from one generic setting, which the new project also uses for its own runs: an environment variable for the binary path, or the base URL, with the build output as its default. Name the setting in the new name. It names nothing else.
5. Write no golden master and no recording of another program. A snapshot tool serves only a test that the specs fully state.
6. Run the tests, with the flag that also runs the marked ones. Each one fails, because no feature code exists. A test that passes on an empty project checks nothing, so rewrite it.
7. Commit the tests to the new repository by its workflow.
8. If the runner returns a line of a test, reword the word that it names, or pick another name for the item on that line.
