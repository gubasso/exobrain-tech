# Codex

Codex's own facts, as dated adapters to the portable rules in [agent-integration](../../programming/agent-integration/README.md). A rule that holds for any agent runtime lives there, not here.

- [hooks-and-command-rules](./hooks-and-command-rules.md) — which hook events see a command before it runs, what a failed hook does, which commands pass a command rule, and why a commit is the only restore point of the CLI.
- [instruction-files](./instruction-files.md) — which file Codex reads, how the chain is built, and the size at which it stops reading.
- [sandbox](./sandbox.md) — the permission profile, how a sandboxed command reaches a loopback gateway through the network proxy, the deny forms that stop the sandbox, and the write paths of a commit from a linked worktree.
- [skills](./skills.md) — the discovery roots, the frontmatter Codex reads, and how a skill is selected.
