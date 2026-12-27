# Codex skills adapter

Verified 2026-12-14 against <https://learn.chatgpt.com/docs/build-skills>.

Codex's differences from the portable baseline in [agent-integration: Skills](../../programming/agent-integration/skills.md).

## Discovery roots and precedence

| Scope      | Path                                                                             |
| ---------- | -------------------------------------------------------------------------------- |
| Repository | `.agents/skills`, in the working directory, each parent, and the repository root |
| User       | `$HOME/.agents/skills`                                                           |
| Admin      | `/etc/codex/skills`                                                              |
| System     | The skills bundled with Codex                                                    |

The repository and the user roots, read again 2026-12-27 at the same page, are `.agents/skills` and `$HOME/.agents/skills`. The page does not name `CODEX_HOME`, so that variable moves neither root.

The documentation states no precedence between these scopes. Two skills that share a name are not merged, and "both can appear in skill selectors". A name collision here surfaces as two entries, not as one entry that a precedence picks. Codex detects a change to a skill, and the documentation says to restart Codex when an update does not appear.

Codex reads the standard `.agents/skills` root and no root of its own, so a package placed there is reachable from any runtime that also reads it. Codex follows a symlinked skill folder to its target.

## Fields beyond the specification

None. Codex reads `name` and `description`, which the specification requires, and the frontmatter is the whole discovery contract. The documentation does not say what Codex does with a field that another vendor adds, and the specification states no rule for one.

Model and effort are session settings, chosen through the profile Codex launches with. A package that sets them in frontmatter carries a field Codex does not read, and the choice is not the package's to make here.

## Identity is derived from the frontmatter

The `name` field identifies the skill. The directory holding `SKILL.md` is an organizational path and nothing more, so a package may sit at any depth under a discovery root.

## Activation and reload

At session start Codex injects each discovered skill's name, description, and file path. The body is read from disk when the skill is selected.

By default the skill list takes "at most 2% of the model's context window, or 8,000 characters when the context window is unknown". `skills.max_context_tokens` sets another budget, up to 10,000 tokens. Over the budget, Codex shortens descriptions first, and for a large set it omits skills from the list with a warning. So the vendor says to "Front-load the key use case and trigger words so a host can still match the skill if descriptions are shortened." Read 2026-12-14 at <https://learn.chatgpt.com/docs/build-skills>.

A person selects a skill explicitly with `$<name>` or the `/skills` command in the CLI and the editor extension, or `@<name>` in ChatGPT. The model selects one implicitly when the request matches a description. `policy.allow_implicit_invocation: false` in `agents/openai.yaml` turns implicit selection off, which leaves the skill reachable by name alone.

Codex detects a changed skill without a restart. A change to `~/.codex/config.toml` needs one.

A `[[skills.config]]` entry in `~/.codex/config.toml` with `enabled = false` turns a skill off without deleting it. The entry names one selector: an absolute `path` to one `SKILL.md`, or a `name` that matches every skill of that name. Where several entries match, the last one wins. `[skills.bundled] enabled = false` in a trusted project's `.codex/config.toml` turns off the bundled system skills for that project.

## Authoring guidance

The skills guide, read 2026-12-14 at <https://learn.chatgpt.com/docs/build-skills>:

- "Keep each skill focused on one job."
- "Prefer instructions over scripts unless you need deterministic behavior or external tooling."
- "Write imperative steps with explicit inputs and outputs."

The vendor's skill-creator skill, read 2026-10-08 at <https://github.com/openai/skills/blob/main/skills/.system/skill-creator/SKILL.md>:

- "Always use imperative/infinitive form."
- "Information should live in either SKILL.md or references files, not both."
- A package holds no README, install guide, quick reference, or changelog.
- The body stays under 5,000 words, and a reference file over 100 lines opens with a table of contents.

The instruction-file chain has its own byte limit, stated in [instruction-files](./instruction-files.md). The portable sources beside these are in [agent-integration: Skill format evidence](../../programming/agent-integration/skill-format-evidence.md).

## The permission model

Codex ships no per-skill permission model. A script under `scripts/` runs under the workspace's own sandbox and approval settings, the same as any other command the session runs, so the boundary a skill operates inside is the session's rather than the package's.

## Exceptions to the baseline

- A package's directory name need not match `name`, and nesting under a discovery root is free. A package that relies on either is portable to Codex but not from it.
- A name collision resolves to two entries rather than one.

## See also

- [agent-integration: Skills](../../programming/agent-integration/skills.md): the baseline this adapter deviates from.
- [instruction-files](./instruction-files.md): the same vendor's instruction-file facts.
