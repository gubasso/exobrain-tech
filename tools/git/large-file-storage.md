# Large-file storage with Git

Git stores source text and its history efficiently. Very large binary objects, or binary objects that change often, inflate the clone size and the history. External content storage keeps a reference in Git and moves the content into a separate lifecycle.

| Option       | Strength                                                                                         | Limitation                                                                       |
| ------------ | ------------------------------------------------------------------------------------------------ | -------------------------------------------------------------------------------- |
| git-annex    | Metadata in Git, explicit content placement, several remotes, replication policies, offline work | More commands and remote concepts, and content availability needs its own checks |
| Git LFS      | Familiar forge support and a pointer workflow                                                    | An LFS server and protocol, quotas, and a storage dependency                     |
| DVC          | Data and model versions, ML pipelines, reproducibility                                           | Metadata and workflow conventions beyond Git                                     |
| Ordinary Git | No extra tools for ordinary files                                                                | Large binary history and costly clones                                           |

git-annex stores content by key. It tracks where each piece of content is available, apart from ordinary commit replication. A clone can read the metadata without fetching all the large bytes. The commands `git annex get`, `copy`, and `whereis`, and the integrity checks, make data availability a deliberate act. Choose copy policies and remote encryption from the threat model and the durability requirements. A pointer in Git does not prove that the data still exists.

Object storage special remotes and independent backup copies add durability. Test the exact request signing of the S3-compatible endpoint, the encryption, the multipart behavior, and the recovery. For an agent, use the [git-annex gateway](./git-annex-through-a-gateway.md), so the credentials and the crypt key stay outside the agent runtime. That page owns the observed evidence. An observed S3 signature error has no confirmed cause, and the gateway stays in place.

[DVC](../dvc.md) holds the setup notes for DVC. [Object storage](../../infra/storage/object-storage.md) covers the storage services behind a special remote.

## Sources

- [git-annex](https://git-annex.branchable.com/)
- [S3 special remote](https://git-annex.branchable.com/special_remotes/S3/)
- [Git LFS](https://git-lfs.com/)
- [DVC documentation](https://dvc.org/doc)
