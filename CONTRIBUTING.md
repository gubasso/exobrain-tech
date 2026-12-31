# Contributing

[`AGENTS.md`](./AGENTS.md) holds the rules of this repository, for people and for coding agents. [`_docs/specs/`](./_docs/specs/) holds what binds in each domain. Read the specs of the domain that you change.

If you have no push right, open an issue first, and describe the change. To report a vulnerability, follow [`SECURITY.md`](./SECURITY.md), and open no public issue.

## Setup

Install the [host requirements](./README.md#host-requirements) first. Then run these commands in your clone:

```bash
direnv allow
prek install
```

`direnv allow` loads the devshell of `flake.nix`, which holds every other tool. In a shell without direnv, put `nix develop --command` before a command. `prek install` installs the git hooks of every stage that `.pre-commit-config.yaml` names.

## Checks

The git hooks are the gate. The fast checks run at each commit, and the costly ones run at each push.

- `just lint` runs both hook stages over all files.
- `just test` runs the tests of the scripts, the templates, and the Rust workspace.
- `just check` formats the files, and then runs both.

## Checks that run in one place only

CI repeats both hook stages in its job `test`, and its job `dist-plan` repeats the hook of the same name. These are the exceptions:

- `lychee-system` runs only on a developer host, because outside sites block or delay a CI runner.
- `direnvrc-template` runs only on a developer host, because a CI runner has no direnv.
- `dist-build` runs only in CI, because it builds the release archive of every target.
- `pr-commits` runs only in CI, because it judges the commits of a pull request.

No CI job is report-only, and none runs on a schedule.

## The workflow of a change

`master` is the trunk and the only permanent branch. No pull request carries the work. A maintainer lands each branch in this way:

1. Open a branch `<type>/<slug>` in its own worktree with `rk worktree add <type>/<slug> --apply`.
2. Commit with a scoped [Conventional Commit](https://www.conventionalcommits.org/en/v1.0.0/), such as `docs(testing): name the owner of a test`. The version and the changelog come from these messages.
3. Preview the integration in the main checkout with `rk integrate <type>/<slug>`.
4. Run the same command with `--apply`. It rebases the branch onto the trunk.
5. Push the trunk.

The release automation then opens the release pull request. `rk method --list` names the chapters on releases.

## Generated files

Do not edit a generated file by hand. Change the configuration of its tool, and run the tool again. The rule [`project-platform:hooks-exclude-generated-files`](./_docs/specs/SPEC-project-platform.md) lists each generated file with its tool.
