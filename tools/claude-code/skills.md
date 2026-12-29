# Claude Code skills adapter

Verified 2026-12-14 against <https://code.claude.com/docs/en/skills>.

Claude Code's differences from the portable baseline in [agent-integration: Skills](../../programming/agent-integration/skills.md). The baseline is the conforming package the Agent Skills specification defines; everything below is this vendor's addition to it or exception from it.

## Discovery roots and precedence

| Root       | Path                                                       | Loads                                              |
| ---------- | ---------------------------------------------------------- | -------------------------------------------------- |
| Enterprise | `.claude/skills/<name>/SKILL.md` under managed settings    | At session start, for every user of the deployment |
| Personal   | `~/.claude/skills/<name>/SKILL.md`                         | At session start                                   |
| Project    | `.claude/skills/<name>/SKILL.md` at the repository root    | At session start                                   |
| Nested     | `<subdir>/.claude/skills/<name>/SKILL.md`                  | On first file access inside that subdirectory      |
| Additional | `.claude/skills/<name>/SKILL.md` under an `--add-dir` path | At session start, for that session only            |
| Plugin     | `<plugin>/skills/<name>/SKILL.md`                          | When the plugin loads                              |
| Account    | Skills enabled for the claude.ai account                   | In a session signed in with that account           |
| MCP server | Skills that a connected MCP server provides                | When the server connects                           |

The personal and the project roots, read again 2026-12-27 at the same page, are `~/.claude/skills/<name>/SKILL.md` and `.claude/skills/<name>/SKILL.md`. The project root counts from the folder where the session starts and from each parent up to the repository root. In a linked git worktree with no `.claude/skills` at its root, version 2.1.277 and later load the project skills of the main checkout.

The variable `CLAUDE_CONFIG_DIR` moves the personal configuration folder, whose default is `~/.claude`. The skills page does not name the variable. A session that has it set reads its personal skills from `$CLAUDE_CONFIG_DIR/skills/` and not from `~/.claude/skills/`. A run of version 2.1.358 on 2026-12-27 confirmed it: with the variable on an empty folder, the session listed no skill of `~/.claude/skills/`. A host that sets it must link that folder to `~/.claude/skills/`, or the session misses each skill that a tool lands there. Read 2026-12-27 at <https://code.claude.com/docs/en/env-vars> and <https://code.claude.com/docs/en/claude-directory>.

Precedence on a name collision runs "Enterprise over personal, and personal over project", so a personal copy answers before the project copy. A skill at any of those roots replaces a bundled command of the same name, but not its aliases. A project-root package wins over a nested one, and both stay loaded because the nested one answers to a qualified name. A skill in an added directory and a plugin skill also stay loaded under a prefixed name. A synced account skill yields its short name to any other command and keeps the full name `anthropic-skills:<name>`.

## Fields beyond the specification

The specification's `name`, `description`, `license`, `compatibility`, `metadata`, and the experimental `allowed-tools` are accepted as written, and Claude Code acts on none of `license`, `compatibility`, and `metadata`. Claude Code adds the following, and a package that uses one is a package only Claude Code reads in full.

| Field                            | What it does                                                                |
| -------------------------------- | --------------------------------------------------------------------------- |
| `when_to_use`                    | Extra trigger text, appended to `description` in the listing                |
| `argument-hint`                  | Autocomplete hint for the slash-command form                                |
| `arguments`                      | Named positional arguments, substituted as `$name` in the body              |
| `disable-model-invocation`       | `true` removes the skill from the model's context; only a person invokes it |
| `user-invocable`                 | `false` hides the skill from the slash menu; only the model invokes it      |
| `disallowed-tools`               | Tools removed from the pool while the skill is active                       |
| `model`, `effort`                | Per-skill overrides of the session's model and effort level                 |
| `context`, `agent`, `background` | `context: fork` runs the body as an isolated subagent's whole prompt        |
| `hooks`                          | Hooks registered when the skill invokes, for the rest of the session        |
| `paths`                          | Globs that limit automatic invocation to matching files                     |
| `shell`                          | `bash` or `powershell`, for the dynamic injection below                     |

## Identity is derived from both

For a personal or project package, frontmatter `name` sets the command, unless another command already uses that name, and the directory name also invokes the skill. A nested package that collides with a root one answers to its subdirectory path with `:` as the separator, as `/apps/web:deploy`. A plugin package is prefixed with the plugin's name. Name matching ignores case, spacing, and invisible characters.

`synced` is reserved as a directory name. `anthropic-skills`, and every name that starts with `anthropic-skills:`, is reserved for skills synced from the account, and a package with such a name outside a plugin does not load. A name that holds `<`, `>`, a control character, or an invisible character is refused.

## Activation and reload

Descriptions sit in context every turn; the body loads only when the skill invokes, and stays in context for the rest of the session. The body is not re-read on a later turn, so it carries standing instructions rather than one-time steps.

After compaction Claude Code re-attaches the most recent invocation of each skill and keeps the first 5,000 tokens of each, inside a combined budget of 25,000 tokens filled from the most recently invoked skill, so the most important instructions go near the top of `SKILL.md`. Read 2026-12-14 at <https://code.claude.com/docs/en/skills>.

The listing truncates `description` plus `when_to_use` at 1,536 characters, which is wider than the specification's 1,024-character cap on `description` alone. The listing's own budget scales at 1% of the model's context window. The settings `skillListingMaxDescChars` and `skillListingBudgetFraction` change the two limits. Read 2026-12-14 at the same page.

Changes under `~/.claude/skills/`, `.claude/skills/`, and any `--add-dir` path apply inside the running session, and `/reload-skills` loads a new skill that does not appear. A plugin's hooks, agents, and MCP configuration need `/reload-plugins`.

## Authoring guidance

The vendor's sizing and wording guidance, read 2026-12-14 at <https://code.claude.com/docs/en/skills>:

- Keep `SKILL.md` under 500 lines and move detailed reference material to separate files.
- "Once a skill loads, its content stays in context across turns, so every line is a recurring token cost. State what to do rather than narrating how or why."
- A rule that must hold every time moves into a hook, which runs on its event whether or not the skill is followed. The skill's own `hooks` field keeps it with the package. [Hooks and command rules](./hooks-and-command-rules.md) states what a hook on a command can block and when a failed hook lets it run.

The skill authoring best practices, read 2026-10-08 at <https://platform.claude.com/docs/en/agents-and-tools/agent-skills/best-practices>, add the following for Claude's skills in general.

- The description is written in third person. `name` and `description` carry no XML tags, and `name` carries neither "anthropic" nor "claude".
- Every reference file links directly from `SKILL.md`, one level deep, because Claude "might use commands like `head -100`" on a nested file. A reference file over 100 lines opens with a table of contents.

The portable sources behind both are in [agent-integration: Skill format evidence](../../programming/agent-integration/skill-format-evidence.md).

## The permission model

`allowed-tools` pre-approves tools for the turn the skill invokes on, and the grant clears at the next message. It grants and never restricts. `disallowed-tools` removes tools for the same window. Both accept Bash rules, as `Bash(git add *)`.

Invocation itself is governed by permission rules over `Skill(<name>)`. A deny rule also blocks the skill's aliases and a nested skill under its qualified name. An allow rule matches only the skill's own name and the name in the invocation. The setting `skillOverrides` hides a skill from the model, from the slash menu, or from both, without an edit to `SKILL.md`. A skill that an MCP server provides takes no `allowed-tools`, and its approval is a rule for its server.

The body may inject shell output before the model reads it, inline as `` !`command` `` or as a fenced `!` block. An injected command never prompts. A command that the permission rules do not allow, and that `allowed-tools` does not pre-approve, aborts the whole invocation. The setting `disableSkillShellExecution` turns injection off, and a skill that depends on it has to keep working when the injected text comes back empty.

## String substitution

`$ARGUMENTS`, `$ARGUMENTS[N]`, `$N`, and `$name` carry the invocation's arguments. `${CLAUDE_SKILL_DIR}` resolves to the directory holding `SKILL.md`, which is how a bundled script is named without depending on the working directory. `${CLAUDE_PROJECT_DIR}`, `${CLAUDE_SESSION_ID}`, and `${CLAUDE_EFFORT}` carry session state. In a plugin skill, `${CLAUDE_PLUGIN_ROOT}` and `${CLAUDE_PLUGIN_DATA}` name the plugin's directory and its persistent data directory. `${CLAUDE_SKILL_DIR}` and `${CLAUDE_PROJECT_DIR}` also resolve inside the Bash rules of `allowed-tools`.

## Exceptions to the baseline

- The specification requires `name` and `description`. Claude Code treats both as optional, falling back to the directory name and to the first non-empty line of the body.
- The specification derives identity from `name`, which must match the directory. Claude Code accepts a `name` that differs from the directory, and both invoke the skill.
- Outside Claude Code, only `name`, `description`, `license`, `compatibility`, `metadata`, and `allowed-tools` are read. A package that depends on any other field above is not portable.

## See also

- [agent-integration: Skills](../../programming/agent-integration/skills.md): the baseline this adapter deviates from.
- [agent-integration: Skill distribution](../../programming/agent-integration/skill-distribution.md): what the roots above are an instance of.
- [memory-file-loading](./memory-file-loading.md): the same vendor's instruction-file facts.
