---
name: exobrain-dev-secrets
description: Helps a user land the development secrets practice of exobrain-tech, where a secret goes only to the one command that needs it and never into the shell. Sets up the host with a place for personal values, a loader for plain values, and a secret tool, adds a short instruction to the user-level file of Claude Code and Codex, and takes secret loading out of the committed files of one project. Use when asked where a development secret, a deploy token, or an API key goes, to take secrets out of the shell, direnv, or an .envrc, to give a secret to one command, or to tell coding agents how to treat secrets. Triggers include development secrets, secrets in direnv, direnvrc, sops exec-env, secret wrapper, and personal values.
license: MIT
compatibility: Needs the exobrain CLI, and git with a checkout of exobrain-tech or gh with network access. Changes user-level files, or their source in a configuration manager, and the committed files of the project that it runs in, each one after a yes.
---

# exobrain-dev-secrets

Help the user land one practice: an environment loader loads tools and plain values, and a secret goes only to the one command that needs it. `exobrain skill show exobrain-dev-secrets --file <path>` prints each file named here that is not on disk.

## Sources

Read each source at the tag `v<version>`, where `<version>` comes from `exobrain --version`, and never at another revision. With a checkout, run `git -C "$EXOBRAIN_TECH" show <tag>:<path>`. Otherwise run `gh api "repos/gubasso/exobrain-tech/contents/<path>?ref=<tag>" -H 'Accept: application/vnd.github.raw'`.

- `$EXOBRAIN_TECH/infra/secrets-management/development-secrets.md`: the owner page. It holds the practice, the designs, the tools with their command forms, and an example of a layout.
- `$EXOBRAIN_TECH/infra/secrets-management/templates/direnv-sops/README.md`: one setup for direnv and sops. Its `direnvrc.sh`, in the same folder, picks the file of plain values by project.
- `$EXOBRAIN_TECH/programming/agent-integration/credential-gateways.md`: how a coding agent reaches a service that needs a credential.

Read the owner page first. If the tag does not hold it, stop, and tell the user: "The release <tag> of exobrain-tech has no page development-secrets.md, so this skill has no source to follow. It needs a newer release of the exobrain CLI." Never read the page at another revision or from memory instead.

## Rules

1. Never read, print, or decrypt a secret, and never open a file of values or a key file. Work with the names of variables.
2. Before you open a configuration file of the user, ask whether it holds a secret value. If it does, the user moves the secret first, or makes the edit alone.
3. Never start a command through a secret wrapper, also not on an order. The user runs it in a terminal outside the agent session.
4. Show each change, with the path of the file, and wait for a yes. The order that started the run is not that yes.
5. Run `readlink -f` on a file of the user before you change it. A result under `/nix/store/` means that a configuration manager owns the file. Ask for its source, change the source, and never the link. The user activates it.

## Tasks

Run the tasks that the user asks for, in this order. Without a choice, offer all three.

1. `host`: `references/host.md`.
2. `agents`: `references/agents.md`.
3. `project`: `references/project.md`, inside the checkout of one project.

## Report

```text
Tag: <tag>
Choices: <place>; <loader>; <secret tool>, or "not asked"
Changed: <each file, and what changed>
Declined: <each change that the user refused, or none>
Still the user's: <each command or step>
Limit: an instruction for an agent is no boundary against a process that can reach the key or the unlocked store.
```
