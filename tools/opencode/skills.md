# OpenCode skills adapter

Verified 2026-12-14 against <https://opencode.ai/docs/skills/>.

OpenCode's differences from the portable baseline in [agent-integration — Skills](../../programming/agent-integration/skills.md).

## Discovery roots and precedence

OpenCode searches these sources by default.

| Scope                 | Sources                                |
| --------------------- | -------------------------------------- |
| Global                | `~/.config/opencode/skills`            |
| Global compatibility  | `~/.claude/skills`, `~/.agents/skills` |
| Project               | `.opencode/skills`                     |
| Project compatibility | `.claude/skills`, `.agents/skills`     |

A project source is searched in the working directory and in every directory above it, up to the filesystem root. The `skills` array of any `opencode.json` or `opencode.jsonc` adds a local directory or an HTTP catalog, and every configuration file adds its entries. A connected OpenCode Console workspace can also share skills.

Skills are selected by ID, and the source registered later answers. The sources register from lower to higher precedence.

1. The built-in skills.
2. `.claude/skills`, the global one first, then from the farthest ancestor toward the working directory.
3. `.agents/skills`, in the same order.
4. `~/.config/opencode/skills`.
5. The project `.opencode/skills`, from the farthest ancestor toward the working directory.
6. The `skills` entries of the configuration, in configuration priority and array order.

Reading another vendor's root and the standard root alongside its own is this runtime's own choice, and it is what lets one installed package serve several runtimes here without a link.

## The package forms

A source holds two forms. A Markdown file at the source root, as `skills/review.md`, is one skill. A file named exactly `SKILL.md` is one skill at any depth below the root, down to six directories, so a grouping directory such as `skills/teams/` is free. OpenCode does not search inside a directory that holds `SKILL.md`, and it skips hidden entries and `node_modules`.

## Fields beyond the specification

| Field                          | What it does                                                     |
| ------------------------------ | ---------------------------------------------------------------- |
| `metadata.opencode/autoinvoke` | `false` removes the skill from the model's list                  |
| `disable-model-invocation`     | `true` has the same effect, and `opencode/autoinvoke` wins a tie |

A skill removed from the list stays registered, and an explicit load by ID still works. `license` and `compatibility` are accepted and not interpreted. `allowed-tools` is not among the fields read, so the permission model below is the whole of what governs a skill here.

## Identity is derived from the path

The file path sets the skill ID: the file name of a root-level Markdown file, or the name of the directory that holds `SKILL.md`. `teams/release/SKILL.md` is `release`. IDs are exact and case-sensitive. Frontmatter `name` is a display label, and it defaults to the ID.

OpenCode recommends the specification's name pattern, `^[a-z0-9]+(-[a-z0-9]+)*$`, and enforces none of it: not the pattern, not the 1 to 64 characters, not the match between `name` and the directory, and no description length.

## Activation

At each model step, OpenCode lists each permitted skill that has a description and is not removed by `opencode/autoinvoke`, with its ID, name, and description. The model loads a skill by calling the `skill` tool with the exact ID, as `{ "id": "git-release" }`. A person loads one with `@skill-id` in the prompt.

A load adds the body without its frontmatter, the skill's base directory, and up to ten supporting file paths for a `SKILL.md` skill. A supporting file is read only when the skill directs it.

## The permission model

Permissions are an ordered list of rules in `opencode.json`, each with the action `skill`, a resource pattern over skill IDs such as `internal-*`, and an effect. The last matching rule wins.

| Effect  | What it does                                        |
| ------- | --------------------------------------------------- |
| `allow` | Advertises the skill and loads it with no approval  |
| `ask`   | Advertises the skill and asks before it loads       |
| `deny`  | Hides the skill from the model and rejects the load |

The same rules under `agents.<id>.permissions` apply to one agent, and they run after every top-level rule. A managed policy with the action `skill.use` and the effect `deny` removes a skill for every agent, and no user or project rule allows it back.

An MCP server that offers skills adds each one as `<server>:<skill>`, loaded with no prompt by default. Each such skill is also checked as `<id>@sha256:<hash>`, so a rule over `*@sha256:*` with the effect `ask` asks again for each new version.

## Exceptions to the baseline

- The skill ID comes from the path, and `name` is a label that need not match the directory.
- The specification's name pattern and length limits are recommended and not checked.
- `name` and `description` are optional, and a skill with no description is never advertised to the model.
- A root-level Markdown file without its own directory is a skill, which no other runtime reads.

## See also

- [agent-integration — Skills](../../programming/agent-integration/skills.md) — the baseline this adapter deviates from.
- [agent-integration — Skill distribution](../../programming/agent-integration/skill-distribution.md) — why reading another runtime's root matters to a project shipping one package.
