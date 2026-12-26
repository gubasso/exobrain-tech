# Tests and the Source Run

The acceptance tests and the static checks of the new project are new, and they live in the new repository. A fresh test-writer session lands them before the first build slice. Builders read them as their TDD target. Before the build starts, the spec auditor runs them once against the source program, to catch a wrong bundle.

## The tests rule

Nobody reuses, ports, or mirrors a test of the source project, not even one to one. Every test is new:

- It is written in the language of the new stack. A bash source with a Rust target gets Rust tests.
- It comes from the English text of the spec bundle only.
- It checks high-level behavior and APIs only, at the public API line of [Spec bundle](./spec-bundle.md).
- It names the sdd rule ID that it checks, with a `VERIFIES <rule-id>` marker.

The test writer is a fresh session that never read the source. Its brief points only at the bundle and at the stack sheet.

No test captures output on the source side. A golden master or an HTTP recording of the source program would carry the source into the new repository. The snapshot tools, such as insta or ApprovalTests, still serve tests that the new project writes from the bundle.

## Tests as the TDD target

The test writer lands the tests in the new repository before the first build slice. They fail at first, because no code exists. Each builder takes one feature slice and writes code until the tests of that slice pass.

Builders never change the tests. For each slice, the diff of the test folder between the slice base and the slice head must be empty. The reviewer enforces this rule by reading that diff, and no hook does it. A test that a builder finds wrong goes back to the test writer through the reviewer.

## One setting for the program under test

The tests take the program under test from one generic setting, which the new project also uses for its own runs. A black-box CLI test reads the binary path from an environment variable, with the build output as its default. An HTTP test reads the base URL the same way.

The setting names nothing of the source. It is the plain switch that any project offers to run its tests against an installed build.

## The source run

The spec auditor runs the new black-box tests against the source program before the build:

1. The auditor sets the one setting from the workspace, so that it points at the source program.
2. Where the source program carries an old name, the auditor applies the name map in the workspace, for example with a wrapper script that maps each new name to its old form.
3. The auditor runs the tests. A test that fails on the source program means a wrong bundle, or a wrong test.
4. The bundle and its tests change before the build starts, and the auditor runs again.

The auditor only runs the source program. It reads nothing across into the new repository, and nothing of the name map or of the source run enters the bundle or the new repository.

## An optional mutation run

A mutation run proves that a suite catches a fault. A mutation tool changes the program at one point, and a good suite fails on that change. [TestSuiteBench](https://arxiv.org/abs/2610.13065) found that agent suites written from specs are weak, so the mutation run is worth its cost on a large bundle.

- On the new project, a mutation tool of its stack runs on the new code: cargo-mutants for Rust, mutmut for Python, Stryker for JavaScript, or PIT for Java.
- In the workspace, the spec auditor can run a mutation run on the source program, beside the source run. A surviving mutant names a behavior that no test checks, and the test writer adds a test from the bundle.

## No differential run during the build

A differential run, as in Diffy or Scientist, runs the source and the new build on the same input and compares the output. The handbook runs none during the build. A builder who sees source output learns the source, and the build stops being clean. The source run of the auditor, before the build, is the only run of the source program.

## Worked scenario

The new project `notewell` is a Rust CLI. Its tests read the binary from `NOTEWELL_BIN`, with `target/debug/notewell` as the default.

1. The test writer reads the rule `notes:list-prints-one-line-per-note` and writes a test with assert_cmd that runs `notewell list` on two notes and expects two lines.
2. The spec auditor writes a wrapper `notewell` in the workspace that sets `JOTTER_DIR` from `NOTEWELL_DIR` and runs `jotter "$@"`.
3. The auditor runs the suite against the source:

   ```sh
   NOTEWELL_BIN="$PWD/bin/notewell" cargo test --manifest-path ../notewell/Cargo.toml --test cli
   ```

4. One test fails. The source sorts the notes by title, not by id. The bundle was wrong, so the spec writer fixes the rule, the test writer fixes the test, and the run passes.
5. The build starts with a bundle that matches the program.

## References

- [Roles](./roles.md) states what each role reads and writes.
- [Testing](../testing/README.md) holds the general testing shelf.
