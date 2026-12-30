# A Git Safeguard for Coding Agents

A coding agent works faster when it can use git freely, but some git commands destroy work. A git safeguard saves the work before such a command runs. `exobrain git-save` does that, and this page states which git rules an agent then no longer needs.

## The rule for the agent

Never discard work that nothing holds. Commit before a discard, with a safeguard or without one.

- On its own branch, an agent can amend, rebase, and add commits. It never rewrites [the trunk](../../workflows/trunk-based-development.md#the-trunk) or [a shared branch](../../tools/git/rebase-workflow.md#is-a-pushed-branch-still-yours-to-rebase).
- [What git can give back](../../tools/git/what-git-can-give-back.md#what-each-command-loses) states what each command loses.
- To delete a branch, follow [Cleanup](../../tools/git/feature-lifecycle.md#delete-the-branch-after-a-squash-merge).
- To prove that a test fails without its fix, use [the fault trial](../testing/fault-trial.md).

## The recommendation

A list of forbidden git commands also stops safe work. Another form of the same command passes it, in [Claude Code](../../tools/claude-code/hooks-and-command-rules.md#what-a-deny-rule-matches) and in [Codex](../../tools/codex/hooks-and-command-rules.md#what-a-command-rule-matches). A save before the command protects better:

1. Switch the automatic save on with `exobrain git-save setup --folder <path>`, where `<path>` holds your projects. The skill `exobrain-git-save-setup` guides you.
2. Prove it in a session of the agent, in the project, because its `PATH` can differ from the one of your shell. `exobrain git-save config` must say `automatic-save on` and `git script`. `exobrain git-save run --dry-run -- reset --hard` must say `saves before git reset`. If one of them says something else, change no rule.
3. Remove each rule against a git command that a [built-in rule](../../_docs/specs/SPEC-automatic-save.md#automatic-saverules-name-the-commands--rules-name-the-commands-that-save) of `exobrain git-save` names, except for the forms in the table below. If a `!` line of your user file switches the save off for a command, keep its rule. Some losses stay. `worktree remove`, `switch`, and `checkout` can delete or replace a file that git ignores, with no warning. [What a save holds](#what-a-save-holds) names the other parts that no save gives back.
4. Keep each rule of the table below.
5. Leave a rule that neither list names as it is.

You own the configuration of your agent. This page recommends, and an agent changes a rule only after your yes.

### The rules to keep

No save holds these losses:

| What is lost                       | The commands                                                                                                     |
| ---------------------------------- | ---------------------------------------------------------------------------------------------------------------- |
| Ignored files                      | `git clean -x`, `git clean -X`                                                                                   |
| Nested repositories                | `git clean -ff`, by the [documentation of git](https://git-scm.com/docs/git-clean). This page has no test of it. |
| Commits that only the reflog names | `git reflog expire`, `git gc --prune`, `git prune`                                                               |
| The state of a remote              | A force push, `git push --delete`, `git push --mirror`                                                           |
| The git folder itself              | A command that deletes `.git`, such as `rm -rf`                                                                  |

Short options stand in a group too, such as `-fdx`. If the agent matches only the first words of a command, keep the rule against the whole `git clean`.

## What happens at a command

A script named `git` stands in front of git on the `PATH`, so it needs no hook of the agent. It refuses no command. If a save fails, git does not run, and the exit code is 2.

`exobrain git-save run --help` names each way past the script, such as another `git` of a development shell. There, run `exobrain git-save create && <command>`.

## What a save holds

A save holds each file that git would track, in every worktree, and the stash entries, the branches, and the tags. It does not hold these parts:

- An ignored file. The user owns it and its backup.
- The work inside a submodule or another nested repository. Commit it there, also before a command with `--recurse-submodules`.
- A staged version that differs from its file.

The user decides when `exobrain git-save prune` deletes old saves.

## Where the saves live

The saves of a project live in a git repository of their own, in the state folder of the user. `exobrain git-save path` prints it. No push of the project sends a save. The place has these limits:

- An agent can read and delete the saves of other projects.
- Each project needs a full copy of its git data, because [a store that borrows objects can lose a save](../../tools/git/what-git-can-give-back.md#saves-that-borrow-objects).
- After a project moves, `--of <old path>` finds its saves.
- Use the saves only from the side that wrote them. If another program or user can change them, run no git and no `exobrain git-save` there. [The reason](#run-git-inside-the-jail) is the one of an untrusted repository.

## Find and restore a save

```bash
exobrain git-save list                  # the saves, the newest first
exobrain git-save view <id>             # what one holds
exobrain git-save diff <id>             # how the present files differ from it
exobrain git-save restore <id> <path>   # take a file back
```

`restore` saves the present work first. It also gives back a stash entry, a branch, or a tag, as `exobrain git-save restore --help` states.

## Run git inside the jail

A jail limits the files and programs that an agent can reach. Git can start programs that a repository names, so it is [not safe to run git in an untrusted repository](https://git-scm.com/docs/git#_security). A project that a jailed agent can write is such a repository. There, each person and program must run git inside the jail, because even a plain `git status` outside it carries the risk.

## A guardrail, not a security boundary

A safeguard protects against a mistake, not against an agent that works around it. [The authorization boundary](./authorization-boundary.md) states what a request permits.
