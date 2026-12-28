# Conventions

## Company and project boundaries

Each company owns a private infrastructure repository, a company-wide documentation repository, its project repositories and its operational accounts. The company-wide documentation repository holds Markdown policies, business processes, conventions, architectural choices and organizational documentation. Each project owns its technical documentation and its own configuration. Sensitive procedures stay in authorized private repositories. A company reuses published specifications by reference and copies no code or artifact from another company.

## Project setup

The default development environment is a Nix devShell or a flake, and direnv activates it. The two roles are independent, and a project can replace either one, for example with mise or asdf for the environment. Each project records its alternatives and its reproducible bootstrap commands. No single toolset binds every language or project.

Each project uses its native package managers, lock files, build tools and test commands, with a clear owner for each dependency. [Project bootstrap](../../programming/project-bootstrap/README.md) and [development tools](../../workflows/development-tools-workflow.md) hold the general practice, and each project adapts it.

## Checks

Each project runs prek with hooks that it owns and check commands that it can reuse. Every check carries three labels:

- Place: local, CI, or both.
- Cost: exactly one of cheap and expensive.
- Semantic kind: unit test, integration test, end-to-end test, lint, formatting, type check, security scan, or another explicit name.

A developer can bypass a local hook, so protected landing relies on trusted server authorization and on CI. A cheap check runs at pre-commit, and an expensive or network-heavy check runs at pre-push. CI repeats both stages, except for a hook that a [hook scope](../../programming/project-bootstrap/04-quality-gates.md#hook-scopes) limits to one runtime. The cost of a semantic kind differs from project to project. [Tests, linters, and other checks](../../programming/testing/check-classification.md) holds the model.

## Git and releases

Work lands through short-lived branches on a protected trunk, under native review. Every branch starts from a ticket: open the ticket first, then name the branch from its ID with a scheme that the project defines, for example `ENG-123-add-search`. A reviewer other than the author records an explicit approval in YouTrack. Native Git, cgit and YouTrack present the diff and the checks. The exact candidate stays the same through authorization, CI and landing, and a changed candidate runs everything again. [Git-native review](../../workflows/git-native-review.md) holds the workflow.

Releases use conventional release metadata and protected annotated tags. Each project chooses its release automation and keeps its release policy and the constraints of its external publishers. The tag annotation and cgit form the first release catalog.

## Search and documentation

Read and search plain text with `git grep`, `rg`, `fzf`, `git log`, `git show` and `git blame`. Company clones stay with authorized users. A web documentation UI can render the Markdown sources, and it never becomes a second place to edit them.

## Agent use

Agents use the same versioned instructions, checks, authorized interfaces and receipts as humans. Each agent run covers one company and one task. An agent never gets an unrestricted service token, root access or the power to approve its own change. A human, or a policy that a human delegated explicitly, controls each consequential change.

## Project lifecycle

At bootstrap, a project gets:

- its owners and their access
- documented dependencies, environment and checks
- a connected issue project and CI
- defined release and deployment responsibilities.

Templates for new projects stay conventions and specifications that suit the company.

At archive, a project goes through these steps:

1. Revoke the write and publication rights of the project.
2. Retire its CI and its unused infrastructure.
3. Keep the authorized source, documentation, tags and required artifacts under the retention policy of the company.
4. Test a restore.
5. Reconcile its costs.

Shared infrastructure stays until a check of the other active projects shows that none of them uses it.
