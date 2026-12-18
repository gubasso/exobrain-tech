# Storage

Durable storage services for the data that outlives a host: artifacts, backups, large-file content, and caches. Git large objects and Nix caches keep their own native formats on top of these services: see [large-file storage with Git](../../tools/git/large-file-storage.md) and [Nix binary caches](../../tools/nix/binary-cache.md).

- [Object storage](./object-storage.md): S3-compatible services with R2, B2, and AWS S3 compared, feature-by-feature compatibility tests, bucket separation per use, retention locks, and the cost model.
