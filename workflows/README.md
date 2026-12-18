# Workflows

Workflow notes that span languages and tools.

- [trunk-based-development.md](./trunk-based-development.md): one permanent branch, short-lived branches, and the two release styles.
- [development-tools-workflow.md](./development-tools-workflow.md): the three-role project convention, with the Nix devShell environment, the dependency manager, and the task runner.
- [mise.md](./mise.md): the `mise` version manager.
- [claude-self-debug-loop.md](./claude-self-debug-loop.md): a self-debugging loop for Claude.
- [git-native-review.md](./git-native-review.md): protected landing with no pull request: the ticket holds the approval of the exact candidate SHA, and a Gitolite hook reads it and fails closed.
- [gitolite-signed-approval-review.md](./gitolite-signed-approval-review.md): the alternative profile: the reviewer signs the approval in Git with an SSH key, and no tracker sits in the landing path.
- [check-classification.md](./check-classification.md): three axes for a check: where it runs, cheap or expensive, and its semantic kind.
- [git-documentation-and-search.md](./git-documentation-and-search.md): documentation as Markdown in Git, and search with `git grep`, ripgrep, `git log -S` and `-G`, and fzf.
- [git-release-distribution.md](./git-release-distribution.md): annotated tags as releases, a protected publishing pipeline, and Rust distribution through crates.io and cargo-binstall.

## See also

- [tech/tools/git/rebase-workflow.md](../tools/git/rebase-workflow.md): the rebase mechanics that the trunk loop depends on.
