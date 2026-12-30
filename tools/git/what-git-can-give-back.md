# What Git Can Give Back

Some git commands destroy work that git holds nowhere else. This page states what each command loses, how long git keeps the rest, and how to get it back. Each test is of 2026-12-28 with git 2.56.1, in a throwaway repository.

Two facts decide most cases:

- Git can give back only what it stored. `git add`, `git commit`, and `git stash push` store content. An edit that none of them saw exists only in the file.
- Stored content that nothing points to is loose: no branch, tag, reflog, or index names it. `git fsck` finds it until `git gc` removes it.

## What each command loses

| Command                                                    | What is lost                                                                                                      | Source                                                                                                                                        |
| ---------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------- |
| `git restore <path>`, `git checkout -- <path>`             | The unstaged edits. The staged version replaces the file.                                                         | [git restore](https://git-scm.com/docs/git-restore)                                                                                           |
| `git restore --staged <path>`                              | The staged version leaves the index and becomes loose. The file stays as it is.                                   | [git restore](https://git-scm.com/docs/git-restore)                                                                                           |
| `git checkout <commit> -- <path>`                          | The unstaged edits, with exit 0 and no warning. An untracked file at that path too.                               | Test                                                                                                                                          |
| `git reset --hard`                                         | The uncommitted changes of tracked files. It can overwrite untracked files.                                       | [git reset](https://git-scm.com/docs/git-reset)                                                                                               |
| `git switch --discard-changes`, `git checkout -f <branch>` | The uncommitted changes of tracked files. `git checkout -f` also throws away untracked files that are in the way. | [git switch](https://git-scm.com/docs/git-switch), [git checkout](https://git-scm.com/docs/git-checkout)                                      |
| `git switch <branch>`                                      | An ignored file, where the other branch tracks a file at the same path. Git gives no warning.                     | Test                                                                                                                                          |
| `git merge --abort`, `git rebase --abort`                  | The solution of the conflict. The commits stay.                                                                   | [git merge](https://git-scm.com/docs/git-merge), [git rebase](https://git-scm.com/docs/git-rebase)                                            |
| `git rm -f <path>`                                         | The uncommitted edits, together with the file.                                                                    | Test                                                                                                                                          |
| `git clean -f`                                             | The untracked files. With `-x`, the ignored files too.                                                            | [git clean](https://git-scm.com/docs/git-clean)                                                                                               |
| `git stash drop`, `git stash clear`                        | The stash entry becomes loose.                                                                                    | [git stash](https://git-scm.com/docs/git-stash)                                                                                               |
| `git commit --amend`, `git rebase`                         | Nothing at once. The old commits stay in the reflog.                                                              | Test                                                                                                                                          |
| `git branch -D <branch>`                                   | The name of the branch and its reflog.                                                                            | [git branch](https://git-scm.com/docs/git-branch)                                                                                             |
| `git worktree remove <path>`                               | The ignored files, with no warning, and the `HEAD` reflog of that worktree.                                       | Test                                                                                                                                          |
| `git worktree remove --force <path>`                       | The uncommitted and untracked files too.                                                                          | [git worktree](https://git-scm.com/docs/git-worktree)                                                                                         |
| `git submodule update --force`                             | The uncommitted changes inside the submodule.                                                                     | [git submodule](https://git-scm.com/docs/git-submodule)                                                                                       |
| `git reflog expire`, `git gc --prune=now`, `git prune`     | The entries or the loose objects, before their normal limit.                                                      | [git reflog](https://git-scm.com/docs/git-reflog), [git gc](https://git-scm.com/docs/git-gc), [git prune](https://git-scm.com/docs/git-prune) |

### Ignored files are easy to miss

`git worktree remove` stops at an untracked file, but not at an ignored one. In the test, a worktree that held only an ignored `.env` went away with exit 0 and no message.

`git status --short --ignored` prints an ignored folder as one line and hides the files in it. Add `-uall` to see each file:

```console
$ git status --short --ignored
!! build/
$ git status --short --ignored -uall
!! build/.env
```

## What git keeps, and for how long

A reflog is the local list of the positions that a ref had. `git gc` removes the old entries of a reflog, and then the loose objects that are old enough. Many everyday commands start it on their own when the repository grows ([git gc](https://git-scm.com/docs/git-gc)).

| Content                                                                           | Default limit                                           | Setting                      |
| --------------------------------------------------------------------------------- | ------------------------------------------------------- | ---------------------------- |
| A commit that a branch, a tag, or another ref reaches                             | None                                                    | None                         |
| A reflog entry that the present tip reaches                                       | 90 days                                                 | `gc.reflogExpire`            |
| A reflog entry that the present tip does not reach, as after an amend or a rebase | 30 days                                                 | `gc.reflogExpireUnreachable` |
| A stash entry                                                                     | None: entries of 120 days survived `git gc` in the test | `gc.refs/stash.reflogExpire` |
| A loose object                                                                    | 2 weeks                                                 | `gc.pruneExpire`             |

The 2 weeks count from the last write of the object, not from the moment when it became loose. In the test, one `git gc` removed an expired reflog entry and its commit of 120 days together.

The reflog does not help in these cases:

- The work was never in a commit.
- The branch is deleted, and no present worktree had it checked out. The reflog of the branch goes with the branch, so only a `HEAD` reflog can still name the commit.
- The worktree is removed. Its `HEAD` reflog goes with it. In the test, a commit on a detached `HEAD` there was loose at once.
- The clone is new. A reflog is local, and no push or clone copies it.

## How to get work back

Before you try, stop every command that writes to the repository. Do not run `git gc`.

| State of the work                          | How to get it back                                                                                         |
| ------------------------------------------ | ---------------------------------------------------------------------------------------------------------- |
| Unstaged                                   | Git has no copy. Look in the editor history or a backup.                                                   |
| Staged, then replaced or dropped           | Find the loose blob with `git fsck --lost-found`.                                                          |
| Untracked or ignored                       | Git has no copy, unless `git stash push -u` or `-a` stored it.                                             |
| Committed, then amended or rebased         | Find the old commit with `git reflog`.                                                                     |
| Stashed, then dropped                      | Find the loose commit with `git fsck`, then store it again.                                                |
| On a deleted branch                        | Use the commit that `git branch` printed as `(was <commit>)`, or look in `git reflog`, then in `git fsck`. |
| On a branch of a removed worktree          | Nothing is lost. All worktrees share the branches.                                                         |
| On a detached `HEAD` of a removed worktree | Find the loose commit with `git fsck`.                                                                     |

A blob has no file name. `git fsck --lost-found` writes the content of each loose blob to `.git/lost-found/other/`, so search there for a line that you remember:

```bash
git fsck --lost-found
grep -rl '<a line of the lost file>' .git/lost-found/other/
```

For a commit, look first and then give it a branch:

```bash
git reflog                          # the positions of HEAD in this worktree
git fsck --no-reflogs | grep commit # the loose commits, and those that only a reflog names
git show <commit>
git branch rescue <commit>
```

A dropped stash is a commit too. Put it back on the list with `git stash store -m '<message>' <commit>`.

## What keeps a commit for good

A program that stores saves in a repository of its own needs a rule that `git gc` obeys. The test stored each save as a commit in a bare repository and made it 120 days old. Then it ran `git gc`.

| What holds the save                                                                           | After `git gc`                                       |
| --------------------------------------------------------------------------------------------- | ---------------------------------------------------- |
| A ref of its own, such as `refs/saves/<name>`, with the default settings                      | Kept                                                 |
| Only an old reflog entry, with the default settings                                           | Gone                                                 |
| Only an old reflog entry, with `gc.reflogExpire=never`                                        | Gone, because the 30-day limit still applies         |
| Only an old reflog entry, with `gc.reflogExpire=never` and `gc.reflogExpireUnreachable=never` | Kept                                                 |
| Nothing, with `gc.pruneExpire=never`                                                          | Kept, but only `git fsck` finds it                   |
| Nothing, with `gc.auto=0`                                                                     | Kept by `git gc --auto`, gone after a plain `git gc` |

So give each save a ref of its own. It needs no setting, and a changed configuration does not end it. The manual says the same: `git gc` keeps everything that a ref in `refs/` reaches ([git gc](https://git-scm.com/docs/git-gc)). A reflog is a weak place for a second reason: a bare repository writes none by default ([git config](https://git-scm.com/docs/git-config), `core.logAllRefUpdates`).

A ref outside `refs/heads/` has one more use. `git rebase --update-refs` moves each branch that points to a rebased commit, and a backup branch moves with it. In the test, a backup branch lost the old tip that way, and `refs/saved/<branch>` kept it.

### Saves that borrow objects

A repository can borrow the objects of another one through `objects/info/alternates`. `git clone --shared` and `git clone --reference` set this up. The lender does not know which objects the borrower needs, so its `git gc` can remove them ([git clone](https://git-scm.com/docs/git-clone)).

In the test, a store held a ref to a commit of a project and borrowed its objects. The project amended that commit, and its `git gc` removed the old one after the limits passed. The store then failed with `invalid sha1 pointer`, although its own ref was still there. A second store that got the commit with `git fetch` had its own copy and still held the file.

## Related

- [rebase-workflow.md](./rebase-workflow.md#recovering-with-reflog): the recipe to undo a bad rebase
- [feature-lifecycle.md](./feature-lifecycle.md#cleanup): the deletion of a branch after a squash merge
- [A git safeguard](../../programming/agent-integration/git-safeguard.md#the-recommendation): the save that runs before such a command, and the git rules that a coding agent then no longer needs
