# Backup and recovery design

Back up the authoritative state of each application with a method that fits its data model. Replication and caches are not backups. A snapshot or a storage lock alone does not prove that the data restores.

## What to protect

| Service                | Authoritative state                                                                                                                          |
| ---------------------- | -------------------------------------------------------------------------------------------------------------------------------------------- |
| Gitolite               | Bare repositories, refs, the admin repository and configuration, hooks and policies, and a documented recovery of SSH keys and host identity |
| YouTrack               | A supported application backup or export: issue data, workflows, user and project configuration, and the required attachments                |
| Concourse              | PostgreSQL, pipeline definitions, configuration, identities, and the durable outputs that matter. Worker scratch space is disposable         |
| Keycloak               | The supported database and state, the configuration, keys, and recovery access. A realm export alone does not cover all live state           |
| OpenBao                | A supported storage snapshot, the seal and recovery mechanism, and the policy and auth configuration                                         |
| SOPS and age           | The encrypted files and the recipient recovery keys, protected apart from them                                                               |
| Human vault            | A supported encrypted backup or export, and a verified recovery procedure                                                                    |
| Infrastructure as code | The private Git repository and the encrypted state, recovery credentials included                                                            |
| Object store           | Artifacts, annex content, and release and backup metadata. A cache can be rebuilt                                                            |

Keep the unseal and recovery material of OpenBao independent of the runtime dependencies that can fail with it.

## Restic and independent storage

[restic](./restic-backups.md) is an encrypted backup tool with repository integrity checks, snapshots, retention, and support for many backends. Use it for file data and application-consistent exports. Coordinate databases through supported consistent dumps, provider snapshots, or point-in-time recovery. An uncoordinated filesystem copy of a running database does not restore reliably.

An S3-compatible destination provides inexpensive managed storage. Where feasible, separate the identities that write, maintain, and recover backups. Replicate critical data, or back it up independently, to a distinct provider or account. Verify client compatibility, retention locks, deletion permissions, and restore behavior. Keep some recovery credentials outside the primary identity and secrets systems.

## Recovery objectives and restore tests

Set an explicit recovery point objective and recovery time objective for each important service. Monitor backup age and failures. Restore into a disposable authorized environment at a regular interval. Verify the files, the consistency of the database and the application, and the time to recover.

Test recovery from each of these failures:

- a lost server
- lost object storage credentials
- an unavailable identity provider

Record the date of the last verified restore.

## Sources

- [Backup notes](./backups.md)
- [restic](./restic-backups.md)
- [restic documentation](https://restic.readthedocs.io/)
- [Object storage](../storage/object-storage.md)
