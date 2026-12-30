# 02 — Governance & docs

The documents that tell humans and agents how to work in the repo, and how decisions are recorded. Seed these early so conventions are set before the code grows around them.

## `AGENTS.md` and `CLAUDE.md` (agent instructions)

The root `AGENTS.md` holds the rules of the repository for coding agents: scope, conventions, what is canonical, and any hard rules. `CLAUDE.md` holds only the line `@AGENTS.md`, so each agent reads the same rules. Write the rules so that an agent can work correctly from the repository alone. The two files of this repository are an example.

## The root file and the digests

The root instruction file is hand-authored rules and routing, and a per-directory digest is a second shape generated from the subtree it maps. What each one carries, and why conflating them costs a project the place its conventions live, is [agent-integration — Instruction files](../agent-integration/instruction-files.md).

When you adopt the digest, fix its schema up front: required frontmatter (`digest-of`, `last-synced`, `token-estimate`) and stable body headings, regenerated from sources rather than hand-edited. The digest keeps no index of the directory; the filesystem owns what exists, and a checked-in file list drifts on the next add or rename.

## Documentation setup

`sdd` owns the setup of the documentation: the specs, the decision records, their templates, and their gates. `sdd docs` lists its topics, and `sdd method <chapter>` prints one chapter of its method. For a new project, use the skill `sdd-setup`, which `sdd skill show sdd-setup` prints.

## README-as-index discipline

A directory needs a `README.md` where its file names do not explain themselves, and needs none where they carry a kind prefix, such as `SPEC-` or `ADR-` (`docs-foundations:a-document-directory-explains-itself`, a rule of `sdd`). The `README.md` is the index of its directory: it defines what the area is for and what belongs in it, and routes by meaning. It may name the files under it, but not merely to list them. This keeps navigation deterministic and prevents the drift that duplication causes. This shelf's [hub README](./README.md) is an example.

## When a tool writes these files for you

A tool that seeds governance documents into a project owns what it wrote and nothing else, and how that ownership is recorded, previewed, and upgraded is [agent-integration — Disposable staging and direct landing](../agent-integration/disposable-staging-and-direct-landing.md). This shelf routes the step. It states no rule about the record, the ownership classes, or what happens on a later run.
