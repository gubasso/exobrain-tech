# Claude Code hooks and command rules

This page states how a hook and a deny rule of Claude Code act on a shell command before it runs, and which commands pass them. It also states what a checkpoint does not restore.

## Version and date

Claude Code 2.1.358 on Linux, tested on 2026-12-28 and 2026-12-29. The documentation pages under the references were read on 2026-12-28.

Each fact below names its evidence. "The documentation states" marks a fact from the vendor pages. "The test showed" marks a result on that version. A later release can change it.

## The events before a command

The documentation states that these [hook events](https://code.claude.com/docs/en/hooks#hook-events) see a shell command before it runs:

| Event                  | Runs                                                              | Can block                             |
| ---------------------- | ----------------------------------------------------------------- | ------------------------------------- |
| `PreToolUse`           | Before each tool call, with or without a need for permission      | Yes                                   |
| `PermissionRequest`    | When Claude Code is about to ask for permission, or to auto-deny  | Yes, with a JSON decision, not exit 2 |
| `PreSkillShellCommand` | Before a command that a skill injects while it loads, on 2.1.332+ | Yes                                   |

`PreToolUse` does not fire for an injected command, so a guard needs both `PreToolUse` and `PreSkillShellCommand`. [The permission model of a skill](./skills.md#the-permission-model) states what an injected command is.

A `Bash` matcher also covers a command of the Monitor tool from 2.1.314 on. There the hook can deny or ask, but its `allow` and its `updatedInput` have no effect.

## What the hook reads

The documentation states that a command hook reads one JSON object on stdin. For a `PreToolUse` call of Bash, these fields matter to a guard:

- `tool_input.command` holds the full command text.
- `cwd` holds the working directory at the start of the hook.
- `permission_mode` holds the current permission mode.
- `agent_id` is present when the hook fires in a subagent.

The hook sees text and not the parsed command. The `if` field of a hook filters by permission rule syntax. The documentation calls that filter best-effort and points to the permission system for an enforced allow or deny.

## What the hook answers

The documentation states these answers of a `PreToolUse` hook:

| Answer                                   | Effect                                                                     |
| ---------------------------------------- | -------------------------------------------------------------------------- |
| Exit 2                                   | Blocks the call. Claude reads stderr as the reason.                        |
| Exit 0 with no output                    | No decision. The normal permission flow continues.                         |
| `permissionDecision: "deny"` with exit 0 | Blocks the call. Claude reads `permissionDecisionReason`.                  |
| `permissionDecision: "ask"`              | Prompts the user.                                                          |
| `permissionDecision: "allow"`            | Skips the prompt. A deny rule still blocks, and an ask rule still prompts. |
| `permissionDecision: "defer"`            | Ends the turn so that the call can resume later, only with `-p`.           |
| `updatedInput`                           | Replaces the whole tool input. The rules then judge the new input.         |
| `additionalContext`                      | Adds text to the context of Claude, next to the tool result.               |

The JSON fields go inside `hookSpecificOutput`. When several hooks answer, the order is `deny`, `defer`, `ask`, `allow`. A hook that exits 2 also wins over an allow rule.

The test showed that the model does not see the stderr of a hook that exits with 0, 1, 64, or 101. To tell the model something without a block, exit 0 and return `additionalContext`.

## The event for an injected command

The documentation states these facts of [`PreSkillShellCommand`](https://code.claude.com/docs/en/hooks#preskillshellcommand).

Its input holds the full command in `tool_input.command`, as for `PreToolUse`, and three fields of its own:

- `command_name` holds the name of the skill or command that loads.
- `command_source` holds its origin, such as `userSettings`, `projectSettings`, or `plugin`.
- `invoked_by` holds `user`, `claude`, or `other`.

The hook can only block. It runs after the permission check, and it cannot approve or change a command:

- Exit 2 and `permissionDecision: "deny"` block the command. The skill still loads, without the output of that command.
- `"ask"`, `"defer"`, and any `updatedInput` block it in the same way.
- `"allow"` equals no decision: the command runs, unless another hook blocks it.

Define the hook in a settings file or in a plugin. The hooks in the frontmatter of a skill do not cover its injected commands on its first load in a session, on a load inside a subagent, or in a forked skill.

## Timeout and failure

The documentation states that a command hook has a default [timeout](https://code.claude.com/docs/en/hooks#timeouts) of 600 seconds. The `timeout` field changes it.

A failed hook lets the command continue to the normal permission flow. These cases count as a failure:

- The script is missing or does not start.
- The hook exits with a code other than 0 or 2, and prints no valid JSON.
- The hook prints invalid JSON with exit 0.
- The hook reaches its timeout.

Set [`"onFailure": "block"`](https://code.claude.com/docs/en/hooks#block-the-action-when-a-hook-fails) to make each failure block the call. The field needs 2.1.295 or later. With it, every exit code other than 0 or 2 is a failure, even with valid JSON. It has no effect on a hook with `async` or `asyncRewake`, and an `async` hook cannot block.

A hook that saves work before a git command needs its own answer to a failure, as [a git safeguard](../../programming/agent-integration/git-safeguard.md#a-failed-save-is-a-refusal) states.

## What a deny rule matches

The documentation states that a [Bash rule](https://code.claude.com/docs/en/permissions#bash) matches the command text. A `*` matches any text, spaces included. The order is deny, ask, allow, so an allow rule makes no exception to a deny rule.

Before the match, Claude Code splits a compound command and removes known wrappers. The table uses the rule `Bash(git clean *)` in `deny`:

| Form                                                             | Result  | Evidence               |
| ---------------------------------------------------------------- | ------- | ---------------------- |
| `git clean -fd`, also after `cd x &&`                            | Refused | Documentation and test |
| In a `for` loop or in `$(...)`                                   | Refused | Documentation and test |
| After `timeout` or `command`                                     | Refused | Documentation and test |
| After `time`, `nice`, `nohup`, `stdbuf`, `builtin`, or `FOO=bar` | Refused | Documentation          |
| After `env`                                                      | Refused | Test                   |
| `git -C <path> clean -fd`, `git -c a=b clean -fd`                | Passes  | Documentation and test |
| `bash -c 'git clean -fd'`                                        | Passes  | Documentation and test |
| `/usr/bin/git clean -fd`                                         | Passes  | Documentation          |
| After a runner such as `direnv exec`, `npx`, or `docker exec`    | Passes  | Documentation          |
| A git alias that runs `clean`                                    | Passes  | Test                   |

A form that passes the rule still meets the other rules and the permission mode.

The test showed that a second rule with `git -*` before the verb refuses the forms with `-C` and `-c`. The pattern reads the whole command, so it can also refuse a commit message that holds the verb after `git -C <path>`. A pattern with the flag, such as `Bash(git -* clean -*)`, lets the message "clean the old files" pass.

## The limits that the vendor states

The documentation states that a deny rule "isn't a security boundary around the program". It names two complements:

- A `PreToolUse` hook inspects the full command text with your own logic.
- The [sandbox](./sandbox.md) limits the files and the network, whatever the command text says.

A hook has limits too. `disableAllHooks` in the settings turns off each hook that managed settings do not own. A mod, an extension that can approve a tool call, can approve a call that a hook blocked. The documentation describes the [setups where that holds](https://code.claude.com/docs/en/permissions#precedence-among-rules-hooks-and-mods).

## What a checkpoint does not restore

The documentation states that a checkpoint tracks the edits of the file tools of Claude, and `/rewind` restores them. These changes stay after a rewind:

- A file that only a Bash command changed. If a file tool edited the file earlier in the conversation, the rewind also undoes a later Bash change to it.
- An edit of most subagents, to a file that the main conversation did not edit.
- A tracked path that is a symlink or a hard link.

A restore can also discard a change that you or another session made to a tracked file after the checkpoint. The documentation says that a checkpoint is not a replacement for version control.

## References

- [Hooks reference](https://code.claude.com/docs/en/hooks)
- [Configure permissions](https://code.claude.com/docs/en/permissions)
- [Checkpointing](https://code.claude.com/docs/en/checkpointing)
- [Best practices](https://code.claude.com/docs/en/best-practices)
