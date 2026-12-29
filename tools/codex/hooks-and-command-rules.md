# Codex hooks and command rules

This page states how a hook and a command rule of Codex act on a shell command before it runs, and which commands pass them. It also states what Codex offers to restore a file.

## Version and date

codex-cli 0.167.0 on Linux, tested on 2026-12-28 and 2026-12-29. The documentation pages and the source of the tag `rust-v0.167.0` were read on 2026-12-28.

Each fact below names its evidence. "The documentation states" marks a fact from the vendor pages. "The source shows" marks a fact from the code of the tag. "The test showed" marks a result on that version. A later release can change it.

## The events before a command

`codex features list` of 0.167.0 lists `hooks` as stable and on by default. The documentation states that two [hook events](https://learn.chatgpt.com/docs/hooks) see a shell command before it runs:

| Event               | Runs                                                          | Can block |
| ------------------- | ------------------------------------------------------------- | --------- |
| `PreToolUse`        | Before a shell command, a patch, an MCP call, or a local tool | Yes       |
| `PermissionRequest` | When Codex is about to ask for approval, and never otherwise  | Yes       |

A shell command matches as `Bash`. Codex skips a hook that is new or changed, such as one with another `timeout`, until the user trusts it in `/hooks`. Managed hooks need no such review.

The test showed that `codex exec` skips an untrusted hook, runs the command, ends with 0, and prints nothing about the hook. The test covers only `approval: never` with `sandbox: danger-full-access`.

## What the hook reads

The documentation states that a command hook reads one JSON object on stdin. For a `PreToolUse` call of Bash, these fields matter to a guard:

- `tool_input.command` holds the command.
- `cwd` holds the working directory of the session.
- `permission_mode` holds the current permission mode.

## What the hook answers

The documentation states these answers of a `PreToolUse` hook:

| Answer                                            | Effect                                                |
| ------------------------------------------------- | ----------------------------------------------------- |
| Exit 2 with a reason on stderr                    | Blocks the call                                       |
| Exit 0 with no output                             | The call continues                                    |
| `permissionDecision: "deny"` with a reason        | Blocks the call                                       |
| `permissionDecision: "allow"` with `updatedInput` | Runs the rewritten call                               |
| `additionalContext`                               | Adds text to the context of the model                 |
| `permissionDecision: "ask"`, or `continue: false` | Not supported. The hook fails, and the call continues |

`permissionDecision`, `updatedInput`, and `additionalContext` go inside `hookSpecificOutput`. A `PermissionRequest` hook answers with a `decision` whose `behavior` is `allow` or `deny`. There, any `deny` wins.

[The source](https://github.com/openai/codex/blob/rust-v0.167.0/codex-rs/hooks/src/events/pre_tool_use.rs) shows that exit 2 with an empty stderr does not block. Codex marks that hook as failed, and the call continues.

The test showed that the model does not see the stderr of a hook that exits with 0 or 1. To tell the model something without a block, exit 0 and return `additionalContext`.

## Timeout and failure

The documentation states a default timeout of 600 seconds for these two events. The `timeout` field changes it.

The source shows that a failed `PreToolUse` hook does not block the call. A timeout, a start error, invalid JSON, and an exit code other than 0 or 2 each count as a failure. The documentation names no field that makes a failure block. A background hook, with `async: true`, cannot block.

A hook that saves work before a git command needs its own answer to a failure, as [a git safeguard](../../programming/agent-integration/git-safeguard.md#a-failed-save-is-a-refusal) states.

## What a command rule matches

The documentation states that [rules](https://learn.chatgpt.com/docs/agent-configuration/rules) are experimental and control which commands run outside the sandbox. A `prefix_rule` holds a `pattern` and a `decision`: `allow`, `prompt`, or `forbidden`. The most restrictive match wins. [The source](https://github.com/openai/codex/blob/rust-v0.167.0/codex-rs/core/src/exec_policy.rs) shows that a `forbidden` match refuses the command, whether or not it asks to leave the sandbox.

A pattern matches the first arguments of a command, one by one. It has no wildcard. The test showed that `"*"` in a pattern matches only a literal `*`.

Codex runs a command as a script of a shell, such as `bash -lc "<script>"`. The documentation states that Codex splits the script into commands only when it holds plain words, joined by `&&`, `||`, `;`, or a pipe. Any other script stays one command that starts with `bash`.

The table uses a rule that forbids `["git", "clean"]`. A test marked "check" is a run of `codex execpolicy check`, which only evaluates a rule file.

| Form                                                 | Result  | Evidence                |
| ---------------------------------------------------- | ------- | ----------------------- |
| `git clean -fd`                                      | Refused | Documentation and check |
| `git clean -fd` after `cd x &&`                      | Refused | Documentation and test  |
| `/usr/bin/git clean -fd`                             | Refused | Source and check        |
| `git -C <path> clean -fd`, `git -c a=b clean -fd`    | Passes  | Check                   |
| After `env`, `command`, or `timeout`                 | Passes  | Check                   |
| In a loop or in `$(...)`                             | Passes  | Documentation and test  |
| With a redirection, a variable assignment, or a glob | Passes  | Documentation           |
| `bash -c 'git clean -fd'` inside the script          | Passes  | Source and test         |
| A git alias that runs `clean`                        | Passes  | Test                    |

A form that passes the rule still meets the sandbox and the approval policy. An option before the matched word also passes: the check showed that a rule on `["git", "reset", "--hard"]` misses `git reset -q --hard`.

`codex execpolicy check` does not split a script, so give it the inner command and not `bash -lc "..."`. It resolves an absolute program path only with `--resolve-host-executables`. A session always does, as the source shows.

## The limits that the vendor states

The documentation says of tool hooks: "Treat tool hooks as a useful guardrail, not a complete enforcement boundary." It names these gaps:

- Some specialized tool paths can opt out of the hooks.
- `write_stdin` sends input to a running command and does not run `PreToolUse` again. So a command typed into an open shell passes the hook.
- A hosted tool, such as `WebSearch`, does not run the hooks.

The [sandbox](./sandbox.md) limits the files and the network, whatever the command text says.

## No checkpoint in the CLI

Codex CLI has no command that restores files to an earlier point. `codex features list` of 0.167.0 lists `undo` as removed, and the [list of slash commands](https://learn.chatgpt.com/docs/developer-commands?surface=cli) holds no such command. An edit of an earlier message forks the chat, and the documentation names no change to the files.

The [security page](https://learn.chatgpt.com/docs/agent-approvals-security) gives the protection instead: "Commit frequently so you can roll back in small increments."

## References

- [Hooks](https://learn.chatgpt.com/docs/hooks)
- [Rules](https://learn.chatgpt.com/docs/agent-configuration/rules)
- [Agent approvals and security](https://learn.chatgpt.com/docs/agent-approvals-security)
