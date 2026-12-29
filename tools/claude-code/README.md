# Claude Code

Claude Code's own facts, as dated adapters to the portable rules in [agent-integration](../../programming/agent-integration/README.md). A rule that holds for any agent runtime lives there, not here.

- [hooks-and-command-rules](./hooks-and-command-rules.md) — which hook events see a command before it runs, what a failed hook does, which commands pass a deny rule, and what a checkpoint does not restore.
- [memory-file-loading](./memory-file-loading.md) — which instruction files load, which load eagerly, how an import resolves, and how a path-scoped rule loads instead.
- [sandbox](./sandbox.md) — how a sandboxed command reaches the network and a loopback gateway on Linux, which Unix sockets stay open, how a credential mask works, and the known Linux issues.
- [skills](./skills.md) — the discovery roots and their precedence, the fields Claude Code adds to the specification, and the turn-scoped permission grants.
