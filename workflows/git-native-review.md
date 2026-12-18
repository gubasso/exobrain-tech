# Git-native review and landing

Git and an independent ticket tracker can implement protected landing with no pull request object of a forge. This is a workflow profile distinct from [trunk-based development](./trunk-based-development.md) with pull requests. A company adopts the profile explicitly.

## Responsibility

- Git stores the immutable commit objects, the branch refs, and the diff.
- The tracker stores the issue, the author, the approver, the explicit decision, and the candidate SHA.
- CI stores the required checks and their evidence, tied to the candidate commit and to the policy version.
- A server-side ref policy enforces the authorization of every protected update.
- A native CLI or a narrow wrapper can coordinate the workflow. It is not the trust boundary.

## Workflow

1. A contributor creates the issue first.
2. The contributor develops on a short-lived branch whose name derives from the issue ID, by project policy, and pushes the branch.
3. The contributor requests review: the issue links the branch, the diff against the trunk, and the candidate SHA.
4. A distinct authorized reviewer inspects the diff and the evidence, and approves that exact candidate.
5. The trusted integration records the identity of the approver, the timestamp, the approved SHA, and the scope.
6. CI runs against the exact landing candidate and exposes the required checks.
7. A landing actor or a trusted service performs the protected update.

Prefer a fast-forward to the tested SHA where the workflow allows it. If a rebase, squash, or merge creates a different SHA, the authorization and the required checks cover that result. A change of base can require new integration tests, also when the branch itself did not change.

## Enforcement contract

- Gitolite ACLs and a supported server extension or hook restrict the trunk and the release refs to authorized actors.
- The hook verifies the ref, the old and new object IDs, ancestry, the target, the identity, the issue association, and the required checks.
- The ticket project matches the repository. The approval is unrevoked and scoped to the exact candidate and the current policy. The author cannot approve their own change unless an explicit exception policy exists.
- Every check has trusted provenance and passed for the exact candidate. The hook rejects absent, stale, malformed, or unavailable evidence.
- The server blocks force pushes, unauthorized direct writes, unapproved tag creation, and unintended alternate paths. Admin recovery is explicit and audited.
- Git ref transactions make simultaneous landings atomic. Avoid a race between a check in one service and a merge in another. The one accepted update matches the validated old and new refs. When the approval state is external, document the remaining race, and use a receipt, a short validity, and an invalidation policy.
- Tracker and CI credentials stay out of user-controlled environments and out of hooks that a repository supplies.

## Approval held by the tracker

In this profile the tracker holds the approval. The gate reads the YouTrack API at receive time and fails closed, with a timeout and a deliberate emergency procedure. A tracker outage blocks landing by design. A trusted stored receipt of the approval and the checks is an alternative, at the cost of issuance, expiry, and revocation logic.

## Test matrix

Test each case, and verify that no ref changes on failure:

- an authorized fast-forward
- a denied self-approval by the author
- a wrong issue or project, a wrong SHA, a stale result
- a failing or absent check, a changed candidate, a moved trunk
- a tracker or CI outage, and a timeout
- an unauthorized force push and a tag update
- simultaneous landings

The audit evidence names the accepted candidate and the actor.

## Sources

- [Gitolite](../tools/git/gitolite.md)
- [YouTrack API and CLI](../tools/project-management/youtrack.md)
- [Concourse](../infra/devops/concourse.md)
- [Authorization boundary](../programming/agent-integration/authorization-boundary.md)
