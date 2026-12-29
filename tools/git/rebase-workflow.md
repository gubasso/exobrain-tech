# Git Rebase Workflow

A step-by-step guide for keeping a linear history on a trunk, using rebase. The branching model this runs is [trunk-based development](../../workflows/trunk-based-development.md).

---

## Branch Structure

```text
master          ← the trunk: the only permanent branch, always releasable
  ├── feat/*    ← new functionality
  ├── fix/*     ← bug fixes
  └── chore/*   ← refactors, CI, docs, dependencies
```

### Rules

- `master` is the trunk and the only shared branch — never rebase it.
- `feat/*`, `fix/*`, `chore/*` are short-lived personal branches — rebase freely, and delete them at the merge.
- Every commit on `master` compiles, passes tests, and can be released.
- The trunk is written through squash-merged pull requests only, so one pull request is one commit.

### Is a pushed branch still yours to rebase?

The common guides disagree:

- [GitHub](https://docs.github.com/en/get-started/using-git/about-git-rebase) calls it bad practice to rebase commits that you already pushed.
- [Atlassian](https://www.atlassian.com/git/tutorials/merging-vs-rebasing) allows it on a private branch, and stops at the pull request, because other people then look at the commits.
- [Pro Git](https://git-scm.com/book/en/v2/Git-Branching-Rebasing) allows it while nobody else based commits on yours. Its closing advice is stricter: never rebase what you pushed.
- [GitLab](https://docs.gitlab.com/topics/git/git_rebase/) documents the force push after such a rebase, and advises against it on a shared branch.

This page follows the Pro Git condition. Rebase your own topic branch, pushed or not, also while its pull request is open. Never rebase the trunk or a branch that another person builds on. The harm of a rebase falls on people who hold the old commits, and nobody else builds on a short-lived branch with one author. The squash merge then replaces its commits with one new commit.

---

## The Workflow

### 1. Start a feature branch

Always branch from the latest `master`.

```bash
git checkout master
git pull origin master
git checkout -b feat/auth
```

```text
master:         A --- B --- C
                             \
feat/auth:                    (empty, starts here)
```

### 2. Work on your feature

Make commits as you go. Don't worry about perfect commit messages yet.

```bash
# ... write code ...
git add -A
git commit -m "setup auth module skeleton"

# ... write more code ...
git add -A
git commit -m "add login endpoint"

# ... write more code ...
git add -A
git commit -m "add token refresh logic"
```

```text
master:         A --- B --- C
                             \
feat/auth:                    F --- G --- H
```

Push your branch to remote regularly (backup + visibility):

```bash
git push origin feat/auth
```

### 3. Meanwhile, the trunk moves forward

Other people land their work on `master`. Your branch falls behind.

```text
master:         A --- B --- C --- D --- E
                             \
feat/auth:                    F --- G --- H    (based on old C)
```

### 4. Clean up your commits (interactive rebase)

Before opening a PR, clean up messy commits. This is optional but recommended.

```bash
git rebase -i HEAD~3    # interactive rebase last 3 commits
```

Your editor opens:

```text
pick F  setup auth module skeleton
pick G  add login endpoint
pick H  add token refresh logic
```

Options for each line:

```text
pick   = keep the commit as-is
reword = keep the commit, change the message
squash = merge into previous commit, combine messages
fixup  = merge into previous commit, discard this message
drop   = delete the commit entirely
```

Example — squash a WIP commit into the previous one:

```text
pick   F  setup auth module skeleton
fixup  G  wip stuff                      ← fold into F, discard message
pick   H  add token refresh logic
```

Result: 2 clean commits instead of 3.

Save and close the editor. Git replays the commits with your changes.

To fix an earlier commit, record the fix as a `fixup!` commit. `--autosquash` then folds it into its target, with no editor when you leave out `-i`:

```bash
git add <file>
git commit --fixup=<commit>
git rebase --autosquash origin/master
```

**Interactive rebase cheat sheet:**

```text
Available actions (replace "pick" with):

  pick   (p)  Keep commit as-is
  reword (r)  Keep commit, edit message
  edit   (e)  Pause to amend the commit
  squash (s)  Meld into previous commit, combine messages
  fixup  (f)  Meld into previous commit, discard this message
  drop   (d)  Remove the commit entirely
  (reorder)   Move lines up/down to reorder commits

Commits are listed oldest → newest (top to bottom),
opposite of git log.
```

Common patterns:

```text
# Squash all into one commit
pick   a1b2c3 setup auth module
squash d4e5f6 wip auth stuff
squash g7h8i9 fix auth typo

# Fix a bad commit message
reword a1b2c3 bad message here       ← editor opens to rewrite
pick   d4e5f6 add login endpoint
pick   g7h8i9 add token refresh

# Drop a commit you don't want
pick   a1b2c3 setup auth module
drop   d4e5f6 debug garbage           ← gone from history
pick   g7h8i9 add token refresh

# Reorder commits (just move the lines)
pick   g7h8i9 add token refresh       ← was third, now first
pick   a1b2c3 setup auth module       ← was first, now second
```

### 5. Rebase onto the latest trunk

Bring your branch up to date with `master` without creating merge commits.

```bash
git fetch origin
git rebase origin/master
```

`git pull --rebase origin master` does both in one command.

The reflog keeps the old tip for a limited time. To keep it for longer, save it before the rebase:

```bash
git update-ref refs/saved/feat/auth feat/auth ''
```

The empty last argument makes git refuse when a save of that name exists. Then choose another name, such as `refs/saved/feat/auth-2`. GitLab uses a backup branch for this. With `--update-refs` or `rebase.updateRefs=true`, a rebase moves such a branch along with yours, so [the save lives outside `refs/heads/`](./what-git-can-give-back.md#what-keeps-a-commit-for-good).

What happens internally:

```text
Step 1: Git removes your commits temporarily

  master:         A --- B --- C --- D --- E
  patches on the table: [F] [H]

Step 2: Points your branch to the tip of the trunk

  feat/auth:      A --- B --- C --- D --- E

Step 3: Replays your commits one by one

  feat/auth:      A --- B --- C --- D --- E --- F'
  feat/auth:      A --- B --- C --- D --- E --- F' --- H'

Done:

  master:         A --- B --- C --- D --- E
                                           \
  feat/auth:                                F' --- H'
```

### 6. Resolve conflicts (if any)

If a replayed commit touches the same lines that changed on `master`, git stops and asks you to resolve.

```bash
# Git tells you which file conflicts
git status

# Open the file, look for conflict markers (shown indented here):
    <<<<<<< HEAD
    the code from master
    =======
    your code from the commit being replayed
    >>>>>>> F: setup auth module skeleton

# Fix it: pick one side, combine both, or rewrite entirely
# Then:
git add <fixed-file>
git rebase --continue     # continue replaying remaining commits
```

If you get lost or break something, you can cancel the rebase. `git rebase --abort` puts the branch and its original commits back. It also deletes, with no prompt, every edit that you made to a tracked file during the rebase and did not commit, such as the solution of the current conflict. If you want to keep a solution, copy the file out of the repository first.

```bash
git rebase --abort        # restore the branch, drop the conflict solutions
```

A solution that `git rebase --continue` already committed leaves the branch too. Its commit stays in `git reflog` until git expires the entry.

Two other commands leave the conflict:

- `git rebase --skip` drops the commit that conflicts from the branch, and your solution with it. Use it only when the trunk already holds that change.
- `git rebase --quit` ends the rebase and keeps the files as they are. The branch stays at its old tip, and `HEAD` stays detached at the last replayed commit.

### 7. Force-push your rebased branch

Rebase rewrites commit hashes (F became F', H became H'). The remote still has the old hashes, so a normal push is rejected.

```bash
git push --force-with-lease --force-if-includes origin feat/auth
```

Use it only on your own topic branch, never on the trunk or a shared branch.

What each option does ([git push](https://git-scm.com/docs/git-push)):

- `--force` overwrites the remote unconditionally.
- `--force-with-lease` stops when the remote branch is not where your last fetch saw it. A fetch in the background, such as the one of an editor, defeats it. The fetch moves `origin/feat/auth` to a commit that you never looked at, and the lease then passes.
- `--force-if-includes` closes that gap. It stops when your branch never included the commit that `origin/feat/auth` names.

`--force-with-lease` alone stays valid where nothing fetches in the background.

`--force` or `-f` on the same line turns off the checks of the lease, so never combine them. `--force-if-includes` does nothing without `--force-with-lease`, or with a lease that names a commit, as in `--force-with-lease=<branch>:<commit>`.

### 8. Open a Pull Request

Open a PR from `feat/auth` → `master` on GitHub/GitLab.

At this point your PR shows a clean diff against the latest `master` with no merge commits and no conflicts.

Code review happens here.

### 9. Squash-merge onto the trunk

After approval and a green check, merge from the forge with squash as the merge method. The whole branch lands as one commit, and the pull request's title becomes that commit's message — which is why the title, not the branch name, is the line that follows the commit convention.

Result:

```text
master:  A --- B --- C --- D --- E --- I
                                       └─ the branch, as one commit
```

The trunk takes no direct push, so there is no local `git merge` step here. Rebasing in step 5 is what made this squash a clean fast-forward of one commit.

### 10. Delete the branch

The forge deletes the remote branch when the merge lands. Clean up locally:

```bash
git checkout master
git pull origin master
git branch -D feat/auth
```

`-D` deletes the branch with no look at its merge. [Cleanup](./feature-lifecycle.md#cleanup) states why `-d` refuses here, and what to do before `-D`.

---

## Releasing

A release ships the trunk's tip; nothing merges down to a second permanent branch. The two release styles, and when an older line earns a `release/<major>.<minor>` branch, are in [trunk-based development](../../workflows/trunk-based-development.md).

---

## Conflict Scenario — Full Example

You're working on `feat/auth`. A teammate lands `fix/login-bug` on `master`, touching the same file you edited.

```text
master:         A --- B --- C --- D (teammate's fix, touches auth.py)
                             \
feat/auth:                    F --- G (your work, also touches auth.py)
```

You rebase:

```bash
git fetch origin
git rebase origin/master
```

Git starts replaying. Commit `F` conflicts:

```text
CONFLICT (content): Merge conflict in src/auth.py
error: could not apply F... setup auth module
hint: Resolve all conflicts manually, mark them as resolved with
hint: "git add" then run "git rebase --continue"
```

Fix it:

```bash
vim src/auth.py                   # resolve the conflict markers
git add src/auth.py
git rebase --continue             # git now replays G
```

If `G` also conflicts, repeat. If not, rebase finishes:

```text
master:         A --- B --- C --- D
                                   \
feat/auth:                          F' --- G'
```

Push and open PR:

```bash
git push origin feat/auth --force-with-lease
```

---

## Multiple Rebases

A branch that lives more than a few hours is rebased more than once. Each time the trunk moves forward:

```bash
git fetch origin
git rebase origin/master
# resolve conflicts if any
git push origin feat/auth --force-with-lease
```

Rebase at least daily. A branch that needs more than that is a branch that should have been smaller.

---

## Quick Reference

```text
START:
  git checkout master && git pull origin master
  git checkout -b feat/my-thing

WORK:
  git add -A && git commit -m "feat: description"
  git push origin feat/my-thing

CLEAN UP (optional):
  git rebase -i HEAD~N

REBASE ONTO THE TRUNK:
  git fetch origin
  git rebase origin/master
  # fix conflicts: edit file → git add → git rebase --continue
  # abort if stuck (drops your conflict solutions): git rebase --abort
  git push origin feat/my-thing --force-with-lease

LAND (after PR approval):
  squash-merge from the forge; the PR title becomes the commit message

CLEANUP:
  git checkout master && git pull origin master
  git branch -D feat/my-thing   # prove the merge or save the tip first
```

---

## Common Mistakes

**Rebasing the trunk:** Never `git rebase` on `master`. Everyone pulls from it, and rebase rewrites history, which breaks every other local copy.

**Forgetting to fetch before rebase:** Always `git fetch origin` first. Without it you rebase onto your local (stale) copy of the trunk, not the actual latest.

**Using `--force` instead of `--force-with-lease`:** `--force` blindly overwrites. `--force-with-lease` checks first. Always use `--force-with-lease`.

**Rebasing with uncommitted changes:** Stash or commit before rebasing. Rebase won't start with a dirty working tree.

```bash
git stash
git rebase origin/master
git stash pop
```

**Panicking during conflict resolution:** `git rebase --abort` puts the branch and its commits back where they were before the rebase. It drops the conflict solutions of that rebase, and the next rebase stops at the same conflicts. Before you abort, copy each solved file that you want to keep out of the repository.

---

## Syncing a Fork from Upstream

The workflow above assumes a single shared repository. When you work against a **fork** of an upstream project, the mainline branch is not integrated locally — instead it mirrors the upstream project and is only ever fast-forwarded. Feature branches are still rebased on top of it exactly as above.

Here `master` is not your trunk to write — it mirrors the upstream project's default branch, kept byte-for-byte identical to `upstream/master` and never diverged locally. Your work lives on branches rebased on top of it and reaches the upstream project through a pull request.

### Remotes & branches

| Remote     | Branch        | Role                                  |
| ---------- | ------------- | ------------------------------------- |
| `upstream` | `master`      | Source of truth (original repo)       |
| `origin`   | `master`      | Your fork                             |
| local      | `master`      | Always identical to `upstream/master` |
| local      | `feat/export` | Your work, rebased on top of `master` |

### Cheatsheet

```bash
# A) Sync master: upstream → local → origin (fast-forward only)
git fetch --all
git switch master
git merge --ff-only upstream/master
git push origin master

# B) Rebase feature branch onto updated master
git switch feat/export
git rebase master

# C) Clean up commits before pushing (optional but recommended)
git rebase -i master          # squash, fixup, reorder

# D) Push feature branch
git push origin feat/export                    # first time
git push --force-with-lease origin feat/export # after any rebase (history rewritten)
```

### Recommended global config

```bash
git config --global pull.ff only          # pull only fast-forwards; never creates merge commits
git config --global rebase.autostash true # auto stash/unstash dirty tree around rebases
git config --global fetch.prune true      # remove stale origin/* refs on every fetch

# Set master to track upstream/master
git switch master
git branch --set-upstream-to=upstream/master
```

Useful checks:

```bash
git config --list --show-origin   # all effective config and where it comes from
git config --get pull.ff          # current pull strategy
git branch -vv                    # branches + tracking info + ahead/behind
```

### How it works

**Starting state.** Upstream moved ahead. Your feature branch is based on an older `master`.

```text
upstream/master:   A─B─C─D─E
local master:      A─B─C
origin/master:     A─B─C
feat/export:           └─f1─f2   (based on C)
```

**Step A — Sync master (fast-forward only).** `git merge --ff-only upstream/master` slides the `master` pointer forward. If local `master` has diverged (has commits not in upstream), the command **fails** — this protects the rule that `master` stays identical to upstream.

```text
upstream/master:   A─B─C─D─E
local master:      A─B─C─D─E   ✓ moved forward
origin/master:     A─B─C─D─E   (after git push)
feat/export:           └─f1─f2   (still on old C)
```

**Step B — Rebase feature onto master.** `git rebase master` replays `f1` and `f2` on top of `E`, producing new commits `f1'` and `f2'` (same diffs, new SHAs).

```text
upstream/master:   A─B─C─D─E
local master:      A─B─C─D─E
feat/export:                  └─f1'─f2'
```

**Step C — Clean up commits (interactive rebase).** Before pushing, squash or reorder commits so the branch tells a clean story:

```bash
git rebase -i master     # opens editor with all commits since master
git rebase -i HEAD~3     # alternatively, edit only the last 3 commits
```

Common actions in the editor: `pick`, `squash` / `s`, `fixup` / `f`, `reword` / `r`, `drop` / `d`.

**Step D — Push the rebased branch.** Since the commit history was rewritten (new SHAs), a regular push is rejected if the branch was already pushed. `--force-with-lease` overwrites the remote **only if** nobody else pushed to it in the meantime — safer than `--force`.

```text
origin/feat/export:           └─f1'─f2'
local  feat/export:           └─f1'─f2'
```

**Result: fully linear history.**

```text
A─B─C─D─E─f1'─f2'
```

No merge commits. Clean `git log`.

---

## Recovering with reflog

### Undo a bad rebase

`reflog` records every position HEAD was at, including before the rebase started. [What Git Can Give Back](./what-git-can-give-back.md#what-git-keeps-and-for-how-long) states how long an entry stays, and when the reflog does not help.

`git reset --hard` deletes the uncommitted changes of tracked files, staged or not, with no prompt. The reflog does not hold them. Run `git status` first. If it lists changes, run `git stash push -u`, and run `git stash pop` after the reset. Stash before you read the reflog, because the stash adds an entry and shifts the index.

```bash
git status                  # must show a clean working tree
git reflog                  # find the SHA labeled before the rebase
git reset --hard HEAD@{3}   # replace 3 with the correct index
```

### Accidentally committed on master

`git reset --hard` deletes the uncommitted changes of tracked files here too, and `git switch` carries them over to `master`. If `git status` lists changes, commit them on `fix/rescue` before you switch back.

```bash
git switch -c fix/rescue          # save your commits on a new branch first
git status                        # must show a clean working tree before you go on
git switch master
git reset --hard upstream/master  # restore master to upstream state exactly
```

---

## Stacked Branches with `git rebase --onto`

If `feat/b` is based on `feat/a` (not on `master`), and you rebase `feat/a`, use `--onto` to re-root `feat/b`:

```bash
git rebase --onto master old-feat-a-tip feat/b
```

Where `old-feat-a-tip` is the SHA of the last commit of `feat/a` _before_ it was rebased. Without `--onto`, `feat/b` will still point to the old `feat/a` commits.

To move the whole stack in one rebase, start from its top branch. `--update-refs` moves each lower branch that points to a rebased commit, except one that a worktree has checked out:

```bash
git switch feat/b
git rebase --update-refs origin/master
```

Stacking is a cost, not a feature: two branches that must land in order keep work off the trunk for longer than one short-lived branch should live. Prefer splitting the work so each piece lands on its own.

---

## `merge --ff-only` vs `rebase` on master

| Scenario                                     | `merge --ff-only`             | `rebase`                                  |
| -------------------------------------------- | ----------------------------- | ----------------------------------------- |
| master is behind upstream (no local commits) | Fast-forwards. Same result.   | Fast-forwards. Same result.               |
| master has diverged (local commits exist)    | **Refuses.** Nothing changes. | Replays local commits on top of upstream. |

Always use `--ff-only` on master — you never want local commits there. Use `rebase` on feature branches to keep history linear.
</content>
</invoke>
