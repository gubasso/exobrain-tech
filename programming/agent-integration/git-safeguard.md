# A Git Safeguard for Coding Agents

A coding agent works faster when it can use git freely, but some git commands destroy work. A git safeguard is a program that sees each git command of the agent before it runs. It saves the work first, and then it lets the command run.

## The rule for the agent

Never discard work that nothing holds. Commit before a discard, with a safeguard or without one.

- On its own branch, an agent can amend, rebase, and add commits. It never rewrites [the trunk](../../workflows/trunk-based-development.md#the-trunk) or [a shared branch](../../tools/git/rebase-workflow.md#is-a-pushed-branch-still-yours-to-rebase).
- [What git can give back](../../tools/git/what-git-can-give-back.md#what-each-command-loses) states what each command loses.
- To delete a branch, follow [Cleanup](../../tools/git/feature-lifecycle.md#delete-the-branch-after-a-squash-merge).
- To prove that a test fails without its fix, use [the fault trial](../testing/fault-trial.md).

## The three answers to a command

| Answer                 | When                                                     |
| ---------------------- | -------------------------------------------------------- |
| Run it                 | The command loses no work                                |
| Save, then run it      | The command discards work that a save holds              |
| Refuse it, and say why | The save failed, or the command rewrites a shared branch |

### A failed save is a refusal

The safeguard turns each of its own errors into a refusal. It also has its own time limit, shorter than the timeout of the hook, and refuses the command when that limit passes.

A crash of the hook itself is different: by default, the command then runs. Claude Code has [a setting that blocks it](../../tools/claude-code/hooks-and-command-rules.md#timeout-and-failure). The documentation of Codex [names none](../../tools/codex/hooks-and-command-rules.md#timeout-and-failure).

## What a save holds

A save holds the changed tracked files, and the untracked files that git does not ignore. It also holds a dropped stash and the tip of a deleted branch.

Ignored files are out of scope: the user owns them and their backup. Work inside a submodule is not in the save of the parent project, so commit it there.

## Where the saves live

The saves live outside the repository, in the state folder of the program, for example `~/.local/state/<program>/saves/`. So no push sends a save, and each agent can find and restore one. The place has three costs:

- An agent can read and delete the saves of other projects.
- Each project needs a full copy of its git data, because [a store that borrows objects can lose a save](../../tools/git/what-git-can-give-back.md#saves-that-borrow-objects).
- A project that moves to another folder needs a way to find its saves again.

Saves made inside a jail and saves made outside it live in two separate folders, for example `saves/` and `saves-unjailed/`. No jail shows the second one, because a program outside a jail must not trust files that a jailed agent can change. [Run git inside the jail](#run-git-inside-the-jail) states what a jail is.

A save goes to a shared folder only if each reader can read the source anyway. It records only the name of the command, because an argument can hold a token.

Each save has [a ref of its own](../../tools/git/what-git-can-give-back.md#what-keeps-a-commit-for-good), so `git gc` never removes it. The user owns the clean-up.

## Find and restore a save

These commands worked in a test of 2026-12-28 with git 2.56.1:

```bash
git ls-remote <store> 'refs/saves/*'         # list the saves
git fetch <store> refs/saves/<name>          # get one, and change no file
git diff --stat HEAD FETCH_HEAD              # see what it holds
git restore --source=FETCH_HEAD -- <path>    # take a file back
```

The last command overwrites the present file. If that file holds newer work, commit it first.

## Run git inside the jail

A jail limits the files and programs that an agent can reach. Git can start programs that a repository names, so it is [not safe to run git in an untrusted repository](https://git-scm.com/docs/git#_security). A project that a jailed agent can write is such a repository. There, each person and program must run git inside the jail, because even a plain `git status` outside it carries the risk.

## A guardrail, not a security boundary

A hook reads only the text of a command, so a script or an alias can pass it. A safeguard protects against a mistake, not against an agent that works around it. [The authorization boundary](./authorization-boundary.md) states what a request permits.
