# Task: agents

Tell the user first: [an instruction is no boundary](https://code.claude.com/docs/en/memory). It shapes what an agent does and blocks nothing. For a service that needs a credential, `$EXOBRAIN_TECH/programming/agent-integration/credential-gateways.md` states the design that keeps the credential away from the agent.

1. Find the user-level file of each agent that the user has. For another agent, take the file from its documentation.
   - Claude Code: [`~/.claude/CLAUDE.md`](https://code.claude.com/docs/en/memory), or `CLAUDE.md` in `$CLAUDE_CONFIG_DIR`. In Home Manager, [`programs.claude-code.context`](https://github.com/nix-community/home-manager/blob/master/modules/programs/claude-code/default.nix).
   - Codex: [`~/.codex/AGENTS.md`](https://learn.chatgpt.com/docs/agent-configuration/agents-md), or the same file in `$CODEX_HOME`. An `AGENTS.override.md` with content there replaces it. In Home Manager, [`programs.codex.context`](https://github.com/nix-community/home-manager/blob/master/modules/programs/codex/default.nix).
2. Add this text at the end of the file, word for word. Two agents can share one real file, which gets the text once.

   ```markdown
   A tool that loads the environment of a project automatically loads tools and plain values, never a secret. This principle holds for every such loader and every secret tool. The names here are only examples.

   - Loaders and their files: direnv with `.envrc`, mise with `mise.toml`, devenv with `devenv.nix`, shadowenv with `.shadowenv.d/`, and autoenv with `.env`.
   - In such a file, never write a secret, a command that decrypts or fetches one, or a private path of a user. Document only the names of the variables that the project reads.
   - A secret goes only to the one command that needs it, for example through `sops exec-env`, `fnox exec`, `secretspec run`, or `op run`. If your work needs such a command, ask the user to run it.
   ```

3. The user starts a new session of each agent, because an agent reads the file at its start.
