---
digest-of: programming/project-bootstrap
last-synced: 2026-12-30
token-estimate: 1500
---

# AGENTS

## Scope

This tree covers the setup that runs once per project, in any language. It takes an empty repository to a scaffolded baseline that the quality gates guard, ready for feature work. The setup covers these parts:

- repository creation
- foundations
- governance docs
- the dev environment
- quality gates
- CI
- a security baseline

This tree is the source of truth for what a new project must have and in what order. The `project-bootstrap-spec/` binding of each language overlays it with concrete tooling.

## Key Points

- Setup descends three layers, and each layer owns a disjoint set of facts:
  - The general layer is this tree, the spine that every language shares.
  - The language layer is `languages/<lang>/project-bootstrap-spec/`. It holds the ecosystem choices that overlay the spine and never restate it.
  - The implementation-kind layer is the `<kind>.md` files. They order the bootstrap of a CLI, a library, or a service, and they delegate the detailed how to existing specs.
- Each fact has one owner and one source of truth. Each step lives in exactly one place. Other layers link to it and never duplicate it. A document references a tool that owns its own shelf and does not copy it.
- Bootstrap runs once, when the project is created. It goes from the repository to the foundations to the gates. It ends at a scaffolded baseline that the quality gates guard, ready for feature work.
- The runbook is the spine. `runbook.md` lists what to do in 8 ordered steps. The chapters explain why each step exists. The language and kind bindings are overlays.
- Chapters 00 to 06 cover these topics:
  - 00 bootstrap model: the once-per-project phase and the three-layer model.
  - 01 repository foundation: `.gitignore`, the SPDX `LICENSE`, and the `README` skeleton. A public project adds `CONTRIBUTING.md` and the `SECURITY.md` that `rk` writes.
  - 02 governance and docs: the rules in `AGENTS.md`, `CLAUDE.md` with the one line `@AGENTS.md`, and the documentation setup, which `sdd` owns. A directory needs a `README.md` only where its file names do not explain themselves.
  - 03 local dev environment: the Nix devShell and `.envrc`, the owner of each dependency, the host requirements, Rust builds, build output cleanup, and `.editorconfig`.
  - 04 quality gates: the formatter, the linter, git hooks in two stages, the hook scopes, the reference hook sets, the hook exception classes, generated files, and the task runner.
    - `../testing/check-classification.md` classifies each test, linter, or other check by place, cost, and kind.
  - 05 CI: the hook stages repeated in the devshell, each step selected by stage and group, and the CI-only checks. Each job has a `timeout-minutes`, and a new push cancels only the run of a pull request.
  - 06 security baseline: secrets hygiene with short-lived tokens and rotation by overlap, the protected trunk of a project that agents push to, the vulnerability alerts of the forge, dependency audit, and the OpenSSF Scorecard.
- A tool is installed where it is used. A project holds a tool that it uses as a dev dependency, and the host holds a tool that a host tool uses. A tool with both uses is installed in both places, and each copy serves its own use.
- Inside one project, each dependency has one owner, the most specific file that declares it natively. The owners run in this order:
  1. The manifest of the stack: `pyproject.toml` with `uv.lock`, a PEP 723 block, `Cargo.toml`, or `package.json`.
  2. `.pre-commit-config.yaml`, for each hook tool that the hook runner can build.
  3. The devshell, for the toolchains, the task runner, and what no owner above can declare.
  4. The host, for the base tools, the git hook runner prek, the `exobrain` CLI, the Rust compile cache kache, the ELF loader, and the credentialed tools.
- The hook configuration owns a tool that only a hook uses, a linter or a type checker included. No devshell holds a hook runner. A flake holds no language library. Python uses uv. A hook that keeps `language: system` carries an `# owner:` comment with one of six classes.
- prek is the only hook runner. A project copies the reference hook sets of its stacks from `hook-sets/`, and pins each repository that it shares with a set at the `rev` of its exobrain-tech tag. The hook `hook-revisions` checks the pins, and `exobrain hooks sync` moves them. The set `cspell` replaces typos in a repository with pt-BR prose, and `programming/best-practices/spell-check.md` states the convention by repository language. The skill `exobrain-hooks-setup`, which `exobrain skill show exobrain-hooks-setup` prints, sets a project up from the sets. The `committed.toml` of `hook-sets/` holds the 50/72 convention for commit messages: a header aims for 50 characters, and every line stays at or under 72, for the commits after a project lands it.
- A project uses a host tool by name and lists it once in `host-requirements.toml`. An entry carries a Cargo version requirement where the project needs one, or `"*"` for a tool that checks its own version. A call site runs `exobrain host-check <tools>` where it needs them:
  - once at the top of a `justfile`
  - at the top of a recipe or script that alone uses a tool
  - in a dev target of a `Makefile`
- A Rust project builds through the kache of the host. Its `.envrc` sets `RUSTC_WRAPPER=kache`, so CI, which enters the devshell without direnv, builds without it. `examples/rust.envrc` is the whole file. Each worktree keeps its own build folder. The dev profile keeps line tables for the project's crates and no debug information for dependencies. The kache daemon and a weekly `kache clean --stale 14d` delete old output, and `exobrain store-guard --daily` warns about a build folder over 10 GB of exclusive bytes.
- `COMPARISON-dev-tool-features.md` names each feature of a dev environment, the native command of mise, asdf, devbox, a Nix flake, and prek for it, and each gap. A project uses the native command. The `exobrain` CLI fills only a gap that the document names, as an opt-in helper. `flake-edit update <input>` moves the tag pin of a flake input.
- Nothing checks on shell entry, and nothing falls back. The README links the file. A shipped application checks its runtime tools in its own code.
- The commit stage runs the fast checks, and the push stage runs the costly ones. Together they run every CI check except a CI-only hook, and the push stage does not rerun the commit stage. A hook whose result can change with no change in the files that it names takes `always_run: true`, such as a vulnerability audit or a test suite. The `rust` set runs the unit tests at commit and the other tests at push. A project with GitHub Actions takes `actionlint` and `zizmor` from the `common` set. A project that ships skills takes the example `shipped-skill-names`. CI repeats the stages in the devshell. A CI job that calls `exobrain` installs the CLI of the tag that the project pins. A prek group declares each hook that runs in one runtime: `local-only` for a hook that CI cannot run, and `ci-only`, on the `manual` stage, for a hook that only CI runs. Its comment states the reason. Each CI step names its stage and its group filter, and no committed file sets `SKIP`. A CI-only check needs a reason other than a long runtime. The contributor guide repeats each reason, and names the report-only and scheduled jobs. A private project has no contributor guide, and keeps each reason in the comments of its configuration.
- A generator runs natively, and the project configures it only as its tool documents. Every hook that rewrites or judges a generated file excludes it in the tool's own configuration. A lock file, a release changelog, and the `SECURITY.md` that `rk` writes are generated files. The reading hooks keep the file: the parser, the secret scan, and the link check. A file that a person edits after generation belongs to the project, and so does a marked region.

## Maintenance Notes

- This digest is generated. Regenerate it whenever the knowledge of the shelf changes. Update `last-synced` and `token-estimate` when you regenerate it. Add no guidance that the sources lack.
- Language bindings and implementation-kind files live under `languages/<lang>/`. Maintain them apart from this general spine.
- The current source files do not conflict.
