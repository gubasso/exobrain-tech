# Gitolite signed-approval review

This review profile for Gitolite keeps the approval of the reviewer in Git. The reviewer signs an approval for the exact candidate commit with an SSH key. A Gitolite hook verifies that signature before it updates a protected ref. No ticket tracker or other service sits in the landing path. A stack adopts this profile explicitly. It is an alternative to the approval that the tracker holds in [Git-native review](./git-native-review.md).

## Approval record

- The reviewer records the approval on the exact candidate SHA. The record is a signed annotated tag in a reserved namespace, such as `refs/tags/approved/<sha>`, or a signed note under a reserved notes ref.
- The record names the candidate SHA, the target ref, the reviewer, and the ticket ID where a tracker exists.
- Git signs with the SSH key of the reviewer (`gpg.format=ssh`). The server holds an `allowed_signers` file that maps each reviewer identity to its keys. The private Gitolite configuration of the company owns that file.
- A ticket tracker can mirror the approval for visibility. The mirror is never the authority.

## Enforcement contract

- A Gitolite hook on the supported extension path verifies the signature of the approval against `allowed_signers`, with `git verify-tag`, or with `ssh-keygen -Y verify` for a note.
- The approved SHA equals the new object ID of the update, and the target ref matches the record.
- The reviewer differs from the pushing author, unless an explicit exception policy exists.
- Only authorized reviewers can write to the approval namespace. Nobody rewrites or deletes an approval record outside an audited administrative path.
- The required CI evidence for the same SHA stays a separate check, as in [Git-native review](./git-native-review.md).
- Revocation removes a key from `allowed_signers`, or adds a signed revocation record. The hook then rejects the approvals of the revoked key.

## Trade-offs

Landing depends only on Git and the signing keys, so a tracker outage does not block it. The approval travels with the repository and survives a change of tracker. In exchange, each reviewer manages a signing key, and the server keeps `allowed_signers` current. The tracker alone no longer shows the authoritative state.

## Test matrix

Test each case, and verify that no ref changes on failure:

- a valid approval and a missing approval
- a signature by an unknown or a revoked key
- a self-approval
- an approval for another SHA or another ref
- a forged record that a non-reviewer pushes
- a deleted record
- a moved trunk and simultaneous landings

## Sources

- [git-tag](https://git-scm.com/docs/git-tag)
- [git-notes](https://git-scm.com/docs/git-notes)
- [git-config, `gpg.ssh.allowedSignersFile`](https://git-scm.com/docs/git-config#Documentation/git-config.txt-gpgsshallowedSignersFile)
- [ssh-keygen](https://man.openbsd.org/ssh-keygen)
- [SSH commit signing](../tools/git/git-commit-signing-with-ssh-git-commit-s-cheatsheet.md)
- [Gitolite](../tools/git/gitolite.md)
