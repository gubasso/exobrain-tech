# Git QA

## Download changes to another branch

I am at master branch and run: git fetch origin feat/auth:feat/auth

---

The command you ran (`git fetch origin feat/auth:feat/auth`) fetches the `feat/auth` branch from the remote repository (in this case, `origin`) and updates (or creates) a local branch called `feat/auth` to match the remote one. Here’s a breakdown of the command:

- `git fetch`: Fetches changes from the remote repository without modifying your working directory or active branch.
- `origin`: Refers to the remote repository, which by default is often named `origin`.
- `feat/auth:feat/auth`: The syntax `remote_branch:local_branch`. This means you are fetching the `feat/auth` branch from `origin` and updating or creating a local branch called `feat/auth`. Since you're currently on the `master` branch, this will not affect your current branch. The fetched branch will be available in your local repository but won't be checked out or merged into `master` unless you explicitly switch to it or merge it.

To check out the branch you just fetched:

```bash
git checkout feat/auth
```

Merging it into `master` locally is not how work reaches the trunk — the branch lands through a squash-merged pull request. Fetching it like this is for reading or reviewing it.

## Get the diff from the start of a branch

To get the diff from the start of a branch in Git, you can use the following command:

```bash
git diff $(git merge-base --fork-point <branch_name>)..<branch_name>
```

Here's how it works:

1. `git merge-base --fork-point <branch_name>`: This finds the point where the branch diverged from its upstream (i.e., where the branch started).

2. `git diff <starting_point>..<branch_name>`: This command then shows the difference between the starting point (where the branch started) and the current state of the branch.

If you're already on the branch, you can simplify it to:

```bash
git diff $(git merge-base --fork-point HEAD)
```

This will show you all the changes from the start of the branch to your current working state.

Let me know if you need further clarification or assistance!

## Revert only one file to a past commit

To revert a single file to a previous commit in Git, follow these steps:

1. Find the hash of the commit that holds the version of the file you want:

   ```bash
   git log -- [file_name]
   ```

2. Look for uncommitted work in the file. `git checkout [commit_hash] -- [file_name]` overwrites that work with no prompt. If this command prints a line, commit or copy the work first:

   ```bash
   git status --short --ignored -- [file_name]
   ```

3. Take the file from that commit. The command replaces the file in the working directory and stages it, so no `git add` is necessary:

   ```bash
   git checkout [commit_hash] -- [file_name]
   ```

4. Commit the change:

   ```bash
   git commit -m "Revert [file_name] to a previous version from [commit_hash]"
   ```

### Summary of Commands

```bash
git log -- [file_name]
git status --short --ignored -- [file_name]
git checkout [commit_hash] -- [file_name]
git commit -m "Revert [file_name] to a previous version from [commit_hash]"
```

## what does git commit --no-verify do

The `--no-verify` option of `git commit` bypasses two hooks: `pre-commit` and `commit-msg`. The other hooks of the commit, such as `prepare-commit-msg` and `post-commit`, still run. The `pre-push` hook belongs to `git push`, so this option does not affect it. The [git commit](https://git-scm.com/docs/git-commit) and [githooks](https://git-scm.com/docs/githooks) pages define this behavior.

The commit then holds content that no hook checked. If a hook fails, read its output, fix the cause, and commit again.
