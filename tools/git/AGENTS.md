---
digest-of: tools/git
last-synced: 2026-12-28
token-estimate: 700
---

# AGENTS

## Scope

Git command references and workflow notes. Top-level material covers day-to-day commands, branching, diffs, and repository administration. Subtrees cover workflow-specific runbooks.

## Key Points

- Commands: Practical command snippets for checkout, branching, merge handling, and conflict recovery.
- Branching: Feature-lifecycle notes and related command sequences for local and remote branch work. The example vocabulary is shared across the bucket: `master` is the trunk and `origin` the remote, and a branch a worked example names takes one of the two short-lived forms, `<type>/<slug>` or `<issue-id>-<slug>`. A command whose subject is the mechanic rather than the scenario writes its branch as an angle-bracket slot, so no reader copies a placeholder as a name. The model itself lives in [trunk-based development](../../workflows/trunk-based-development.md).
- Lost work: git gives back only what it stored. Unstaged, untracked, and ignored files have no copy, and `git worktree remove` deletes ignored files with no warning. Only a ref keeps a commit through `git gc` with the default settings, so a save of a branch tip is a ref under `refs/saved/`. The deletion of a branch after a squash merge needs a proof of the merge or such a save.
- Administration: GitHub, Gitolite, and GitLab repository management notes.
- Hosting models: Gitolite with ordinary Git against an integrated forge, one capability at a time. Native Git covers repository operations, and each service API owns its own metadata. gRPC earns its place only for a separate service with real RPC needs.
- cgit: a read-only browser behind a private network, with a per-repository visibility filter, because network access grants no repository access. Each route is tested with an authorized and an unauthorized identity.
- Large files: git-annex, Git LFS, DVC, and plain Git compared. A pointer in Git does not prove that the content exists. Agents reach annex remotes only through the gateway page, which owns the probe evidence.
- Authentication: `gh` and `glab` auth runbooks: check status, keyring token storage, and HTTPS git credential-helper setup.
- Agent identity: on GitHub a GitHub App with a one-hour installation token, and on GitLab.com Free a group service account invited as Developer. Each page dates its forge facts, names the plan, ruleset, and role rules that keep the agent off the trunk and the release refs, and marks its open point.
- Storage gateway: git-annex reaches an encrypted remote through an rclone gateway that holds the credential and the crypt key. The page separates documented facts from dated probe results, and keeps the S3 signature failure as an unproven hypothesis.
- Workflows: Rebase and origin-state runbooks for repeatable branch operations, plus the `git-remote-gcrypt` recipe for a forge that stores only ciphertext.
- Comparison material: Diffs and command examples complement the workflow guides.

## Maintenance Notes

- Workflow runbooks are summarized here because they do not have a separate digest.
