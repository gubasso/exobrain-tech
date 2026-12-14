# Claude Code instruction-file adapter

Verified 2026-12-14 against <https://code.claude.com/docs/en/memory>.

Claude Code's instruction-file facts, against the portable rules in [agent-integration — Instruction files](../../programming/agent-integration/instruction-files.md).

## Which files Claude Code reads

`CLAUDE.md` first, and `AGENTS.md` where no `CLAUDE.md` claims the project. A repository that keeps its instructions in `AGENTS.md` for other runtimes needs no `CLAUDE.md` at all on a version that reads `AGENTS.md` directly. Where the repository also carries Claude-specific content, a `CLAUDE.md` imports the shared file with `@AGENTS.md` and adds that content below the import.

| Scope          | Location                                                                         |
| -------------- | -------------------------------------------------------------------------------- |
| Managed policy | `/etc/claude-code/CLAUDE.md` on Linux, or the `claudeMd` key in managed settings |
| User           | `~/.claude/CLAUDE.md`                                                            |
| Project        | `./CLAUDE.md` or `./.claude/CLAUDE.md`                                           |
| Local          | `./CLAUDE.local.md`, ignored by version control                                  |

They concatenate rather than override, in that order, so a project instruction is read after a user one. A managed policy file cannot be excluded.

## When `AGENTS.md` loads

The setting Project instructions decides, and its default is `claude-md-or-agents-md`. Under the default, a `CLAUDE.md`, `.claude/CLAUDE.md`, or `CLAUDE.local.md` in the working directory or above it suppresses every `AGENTS.md`. The user file, the managed file, and `.claude/rules/` do not count, and keep loading beside `AGENTS.md`.

| Value                     | What loads                                                                  |
| ------------------------- | --------------------------------------------------------------------------- |
| `claude-md-or-agents-md`  | The `CLAUDE.md` files, or the `AGENTS.md` files where no `CLAUDE.md` counts |
| `claude-md-and-agents-md` | Both, with each directory's `AGENTS.md` after its `CLAUDE.md`, never twice  |
| `claude-md`               | The `CLAUDE.md` files only                                                  |
| `managed-only`            | The managed file and auto memory at launch                                  |

Where `AGENTS.md` loads, the launch reads `AGENTS.md` and `.claude/AGENTS.md` in the working directory and every directory above it. A subdirectory's `AGENTS.md` loads when Claude reads a file there and that subdirectory has no `CLAUDE.md` of its own. Imports expand inside it. `AGENTS.local.md`, `AGENTS.override.md`, and `.agents/` are never read. An added directory's `AGENTS.md` does not load, and an external import inside `AGENTS.md` loads only where the project already approved external imports.

The settings file key is `instructionFiles` under `pluginConfigs` for `cc-plugin-agents-md@builtin`, and only the user, `--settings`, and managed layers honor it. Native reading needs v2.1.277 or later. On an older version, or with that built-in plugin disabled, only `CLAUDE.md` loads, and the `@AGENTS.md` import is the bridge.

## What loads eagerly and what loads lazily

The working directory and every directory above it are read at launch, except the filesystem root. A `CLAUDE.md` in a subdirectory below the working directory is discovered but held back, and enters context when Claude reads, writes, or edits a file in that subdirectory. A `cat` or `head` of a single file counts as a read. Inside one directory, `CLAUDE.local.md` is appended after `CLAUDE.md`. A block-level HTML comment is stripped before the file reaches context.

Ordering runs from the filesystem root down, so the file closest to where the session started is read last.

`--add-dir` adds a directory's files without its instructions. `CLAUDE_CODE_ADDITIONAL_DIRECTORIES_CLAUDE_MD=1` loads those too.

## Imports are eager wherever they sit

`@path/to/file` expands into context alongside the file that names it, at the moment that file loads. A root import therefore saves nothing; a nested file's import loads only when the nested file does.

A relative path resolves against the importing file, never the working directory, so a nested `docs/x/CLAUDE.md` names its sibling as `@AGENTS.md`. Imports recurse to four hops. An `@` inside a code span or a fenced block is text rather than an import.

An import in a project file that resolves outside the working directory is external, and the first one prompts for approval. A declined prompt disables external imports for that project and does not return. An import in a user-scope file, such as `~/.claude/CLAUDE.md`, loads with no prompt. A path with a space escapes each space with a backslash.

## Path-scoped rules are the lazy mechanism

`.claude/rules/*.md` is discovered recursively. A rule with no `paths` frontmatter loads at launch, with the same weight as `.claude/CLAUDE.md`. A rule carrying `paths` globs loads only when Claude reads a file that matches one.

```markdown
---
paths:
  - "src/api/**/*.ts"
---
```

`~/.claude/rules/` holds the same shape for every project on the machine, and loads before the project's own. A project rule's globs resolve against the directory that holds its `.claude` folder, and a user rule's globs against the primary working directory. `paths` is the only field a rule reads. A symlinked rule whose target is outside the working directory counts as an external import.

## Size

The documented target is under 200 lines per file. A file over 4 MiB is skipped whole. A file that loads at launch over 40,000 characters, with a 200K context window, raises a startup warning. A file that loads on demand over the per-file limit reaches Claude only up to the limit, with a note to read the rest. The limit is 40,000 characters with a 200K window and 150,000 or 200,000 with a 1M window, by model. Splitting into imports organizes the text without reducing what a session pays for; scoping a rule to a path is what reduces it.

## Survival across compaction

A project-root `CLAUDE.md` is re-read from disk and re-injected after compaction. A nested file and a path-scoped rule return only when Claude next reads a file they apply to.

## See also

- [agent-integration — Instruction files](../../programming/agent-integration/instruction-files.md) — what the root file carries whatever the vendor.
- [skills](./skills.md) — the same vendor's skill facts, and where a procedure goes instead of here.
