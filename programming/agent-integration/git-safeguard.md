# A Git Safeguard for Coding Agents

A coding agent works faster when it can use git freely, but some git commands destroy work. A git safeguard is a program that sees each command of the agent before it runs. It saves the work first, and then it lets the command run.

This chapter states the rule for the agent, then the convention for any such program. It covers only the loss of work. What a request permits is the subject of [the authorization boundary](./authorization-boundary.md), and a safeguard permits nothing new.

Each test on this page is of 2026-12-28 with git 2.56.1 on Linux, in throwaway repositories.

## The rule for the agent

Never discard work that nothing holds. Commit before a discard. This rule holds with a safeguard and without one, because no safeguard saves everything.

- On its own branch, an agent can amend, rebase, and add commits. Nobody rewrites [the trunk](../../workflows/trunk-based-development.md#the-trunk) or a shared branch. [Is a pushed branch still yours to rebase?](../../tools/git/rebase-workflow.md#is-a-pushed-branch-still-yours-to-rebase) gives the test for a shared one.
- Before a command that discards work, look up [what it loses](../../tools/git/what-git-can-give-back.md#what-each-command-loses).
- Before you delete a branch, follow [Cleanup](../../tools/git/feature-lifecycle.md#delete-the-branch-after-a-squash-merge).
- To prove that a test fails without its fix, use [the fault trial](../testing/fault-trial.md). It loses nothing.

### Before you remove a worktree

`git worktree remove` [deletes ignored files with no warning](../../tools/git/what-git-can-give-back.md#ignored-files-are-easy-to-miss). An ignored `.env` can be the only copy. So look first:

1. List the ignored files:

   ```bash
   git -C <worktree> status --short --ignored
   ```

2. An ignored folder is one line in that list. Look into each folder that a build does not make again. `-uall` lists each file.
3. Ask the user about each ignored file that you cannot make again.
4. Remove the worktree only after the answers.

## The three answers to a command

| Answer                 | When                                                                                                                   |
| ---------------------- | ---------------------------------------------------------------------------------------------------------------------- |
| Run it                 | The command loses nothing, or git keeps what it replaces, as after an amend                                            |
| Save, then run it      | The command discards work that a save can hold                                                                         |
| Refuse it, and say why | The save failed, the command deletes an unsaved file that looks like a secret, or the command rewrites a shared branch |

A list of forbidden commands alone is worse in both directions. It stops safe work, and a script or an alias passes it.

### A failed save is a refusal

If the save fails, the safeguard refuses the command and says why. The agent can then commit the work or ask the user.

The agent runtime does not give this for free. A safeguard usually runs as a hook, and by default a hook that fails or times out does not block the command. So the program owns the rule:

- It turns each of its own errors into a refusal with a reason.
- It has a time limit of its own, shorter than the timeout of the hook. When the limit passes, it refuses the command.

A crash of the hook itself stays open, unless the runtime has a setting for it:

| Runtime     | A setting that makes a failed hook block                                                                                           |
| ----------- | ---------------------------------------------------------------------------------------------------------------------------------- |
| Claude Code | [`"onFailure": "block"`](../../tools/claude-code/hooks-and-command-rules.md#timeout-and-failure). Set it.                          |
| Codex       | [The documentation names none](../../tools/codex/hooks-and-command-rules.md#timeout-and-failure), so a crash lets the command run. |

### A file that looks like a secret

A save leaves out an untracked or ignored file that looks like a secret, as [the lists](#what-a-save-leaves-out) state. If a command deletes such a file and no save holds it, the safeguard refuses the command. An ignored `.env` at `git worktree remove` is one case. The answer names the file and never shows its content.

## What a save holds

A save holds everything that the command can lose, except what a list names. That includes:

- tracked files with their uncommitted changes,
- new files that git does not follow yet,
- a stash that the command drops,
- the tip of a branch that the command deletes.

Two kinds of work stay outside a save. An ignored file enters it only through [a line of the user](#what-a-save-leaves-out). Work inside a submodule never enters it: in the test, the save of the parent project held only the commit id of the submodule. Commit that work in the submodule.

A save records the time, the project, and the name of the command, such as `git reset`. It does not record the whole command, because an argument can hold a token.

## Where the saves live

The saves live outside the repository, in the state folder of the program that makes them. For example, that can be `~/.local/state/<program>/saves/`. A subfolder there is open to each agent for reading and writing. The secrets of the program lie beside it, and the agents cannot see them.

| Reason or cost | What it means                                                                                                                       |
| -------------- | ----------------------------------------------------------------------------------------------------------------------------------- |
| Reason         | No push can send a save, because no save is in the repository.                                                                      |
| Reason         | An agent finds and restores a save by itself.                                                                                       |
| Cost           | An agent can read and delete the saves of other projects. Accept this only for [agents with one common view](#who-can-read-a-save). |
| Cost           | Each project needs one full copy of its git data.                                                                                   |
| Cost           | A project that moves to another folder needs a way to find its saves again.                                                         |

The full copy is necessary. A store that only borrows the objects of the project [can lose a save](../../tools/git/what-git-can-give-back.md#saves-that-borrow-objects) after an ordinary `git gc`.

### Find and restore a save

The safeguard tells the agent the place and the name of each save that it makes. Each save is a commit with a ref of its own. In the test, these commands listed the saves and brought back a changed file and an untracked one:

```bash
git ls-remote <store> 'refs/saves/*'          # list the saves
git fetch <store> refs/saves/<name>           # get one, and change no file
git diff --stat HEAD FETCH_HEAD               # see what it holds
git show FETCH_HEAD:<path>                    # read one file
git restore --source=FETCH_HEAD -- <path>     # take it back
```

The last command overwrites the present file. If that file holds newer work, commit it first.

### How long a save stays

The user owns the clean-up. A safeguard does not have to delete saves, and git must not expire them. A ref of its own [keeps a save through `git gc`](../../tools/git/what-git-can-give-back.md#what-keeps-a-commit-for-good) with no setting. A reflog entry alone does not.

## What a save leaves out

A list names only what a save leaves out, never what it holds. A gap in a list then costs space or shows a file, but loses no work. Each list has the syntax of [gitignore](https://git-scm.com/docs/gitignore), where a line with `!` makes an exception.

| List                            | What it does                                                                                                     |
| ------------------------------- | ---------------------------------------------------------------------------------------------------------------- |
| The default of the program      | Leaves out untracked files that look like a secret. It has exceptions of its own, such as `!.env.example`.       |
| The ignore files of the project | Leave out what the project ignores. A `!` line here undoes only a line of the project, never one of the default. |
| The list of the user            | Wins over both. Only a `!` line here brings a secret or an ignored file into a save.                             |

A cloned repository brings its own ignore files. Its author must not decide that your secret goes into a save. So evaluate the default and the project list separately, and leave a file out if either one says so. In the test, one combined list failed: a `!` line of the project came last and brought the `.env` back.

The gitignore syntax has one trap. A `!` line for a file [has no effect while its folder is excluded](https://git-scm.com/docs/gitignore). The user must bring the folder back too.

Above all lists stands one rule: a file that the configuration of the program hides from agents is never saved. No list changes that, because a save would show the agent the hidden file.

## Who can read a save

A shared folder shows each reader everything that any save holds. So a save goes there only if each reader can read the source anyway. [Credential gateways](./credential-gateways.md) states why an agent must hold no credential, and a save is one more place to find one.

- The save of a repository that the agents do not see goes to a private folder.
- A save that some agent must not read stays out of the shared folder. If agents have different views, one folder for each group is an example of a solution.
- A file that the user hides later stays readable in an old save, until the user deletes that save.

### A project can point to another folder

A safeguard saves only what lies in the project itself. A project can name other places, and git follows some of them:

| Case                                                                          | Result of the test                                                                                                                                       |
| ----------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------- |
| [`core.worktree`](https://git-scm.com/docs/git-config) names a private folder | The save held the private files. With `--work-tree=<project>`, it held only the project.                                                                 |
| A symbolic link in the project names a private folder                         | Git saved the link and not its target. A program that copies files itself and follows links reads the target.                                            |
| The `.git` file or the `.git` folder points to a private repository           | The commits of the private repository were in reach of the save. `git worktree list` did not list the project.                                           |
| Links inside `.git` name the refs and objects of a private repository         | The save held the private commits, and `git worktree list` looked normal.                                                                                |
| A [linked worktree](https://git-scm.com/docs/git-worktree)                    | Normal, although its git data lies outside its folder. Its save worked, and `git worktree list` listed it. It ignored a `core.worktree` of the main one. |
| A [submodule](https://git-scm.com/docs/gitsubmodules)                         | Git itself sets `core.worktree` there, so the setting alone proves no bad intent.                                                                        |

So give git the project folder as the work tree, and never take it from the configuration. No test of a path in this table finds each case. A save that runs [in the jail of the agent](#run-git-where-the-agent-runs) needs none: it can read only what the agent can read. In the test, such a jail refused the save with the planted links and still saved a linked worktree.

## The saves are not trusted

Git starts programs that a repository names in its configuration, its attributes, or its hooks. The git manual says that it is [not safe to run git in an untrusted `.git` folder](https://git-scm.com/docs/git#_security).

An agent often runs in a jail, a limit on the files and programs that a process can reach. The agent can write into the shared folder and into the project. If a safeguard outside the jail runs git in one of them, git can start a program of the agent outside the jail. So the convention is: a safeguard outside the jail never lets git start a program that such a folder names.

### Why a list of switches falls short

The tests used a harmless program that only wrote a marker file. Git started it during ordinary save commands, even during `git status`:

| Kind of program                                                             | Started by                         | What turned it off, and what stayed open                                                                                                                                  |
| --------------------------------------------------------------------------- | ---------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| [File system monitor](https://git-scm.com/docs/git-config)                  | `status`, `add`, `stash`, `commit` | `core.fsmonitor=false`                                                                                                                                                    |
| [Filter of an attribute](https://git-scm.com/docs/gitattributes#_filter)    | The same, and `restore`            | Open: `--attr-source` with an empty tree stops `.gitattributes`, but not `$GIT_DIR/info/attributes`. An empty command for the filter works only for a name that you know. |
| [Hook in a folder](https://git-scm.com/docs/githooks)                       | The same, and `update-ref`         | `core.hooksPath=/dev/null`. `--no-verify` is not enough.                                                                                                                  |
| [Hook in the configuration](https://git-scm.com/docs/git-hook)              | The same, and `update-ref`         | Open: `core.hooksPath` does not stop it. `hook.<event>.enabled=false` does, but only for each event that you name.                                                        |
| [Signing program](https://git-scm.com/docs/git-config)                      | `commit`                           | `commit.gpgSign=false`                                                                                                                                                    |
| [External diff and text conversion](https://git-scm.com/docs/gitattributes) | `diff`                             | `--no-ext-diff` and `--no-textconv`                                                                                                                                       |
| [Fetch of a missing object](https://git-scm.com/docs/git)                   | `stash`, `diff`                    | `GIT_NO_LAZY_FETCH=1`                                                                                                                                                     |
| [Command that lists borrowed refs](https://git-scm.com/docs/git-config)     | `fetch` into a store that borrows  | A harmless value for `core.alternateRefsCommand`                                                                                                                          |

Turning off only the system and user configuration stopped none of the kinds that the test tried. This table is not complete, and nothing here proves that any list is. A new git version can add a kind. The agent can also change the configuration between a look and the next command. So use the switches as a second layer.

### Run git where the agent runs

The first choice is a save that runs in the same jail as the agent. Git can then still start a program, but that program gets nothing that the agent does not have. In the test with bubblewrap 0.13.1, the program started and was not able to write its marker outside the jail. This way needs no list of kinds.

### Keep the repository out of reach

If the save must run outside the jail, git uses a repository that only the safeguard can write. The project is only the work tree, so git never reads the configuration or the hooks of the project. Three conditions came from the tests:

- Use a fresh index for each save. The first `git add` started none of the armed programs. A second one with the same index went into a submodule and started programs of that submodule.
- Get commits with `git fetch` through a `file://` address. The other side is then [`git upload-pack`](https://git-scm.com/docs/git-upload-pack#_security), which tries to avoid dangerous configuration. It started none of the armed programs. The git manual warns that some risk stays.
- Put the save into the shared folder as a file, for example with [`git bundle`](https://git-scm.com/docs/git-bundle). A push into a repository there started its hooks. The write must also refuse a symbolic link: a planted one made git overwrite a file outside the folder.

This way does not answer [the folder question](#a-project-can-point-to-another-folder). The safeguard can still read more than the agent.

## A guardrail, not a security boundary

A hook reads the text of a command. A script, an alias, or another program can run git with no such text. The pages on [Claude Code](../../tools/claude-code/hooks-and-command-rules.md) and [Codex](../../tools/codex/hooks-and-command-rules.md) state which forms pass and what each vendor says about it.

A safeguard protects against a mistake, not against an agent that works around it. The jail limits what an agent can reach. The forge protects [the trunk](./authorization-boundary.md#the-forge-bounds-the-agent-identity). The commit remains the first protection of the work.
