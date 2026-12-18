# S3-compatible object storage

Object storage holds blobs behind an object API, not a POSIX filesystem. It is a managed primitive for build artifacts, backups, large-file remotes, and binary caches. Each use has its own retention, identity, integrity, and availability needs.

## R2 and B2

Cloudflare R2 offers a documented S3-compatible API. Its billing model separates storage from request classes, and it describes its own terms for egress bandwidth. Retention classes and retrieval terms affect the total. Read the current terms, tax, minimum billing, and the cost of connected services before you estimate production spend.

Backblaze B2 offers an S3-compatible API with a different model for storage and egress. Its terms describe storage, transactions, and egress allowances. B2 serves as an alternative storage provider, or as a second independent backup destination. Verify the current allowance calculation, overage, partner arrangements, retention and lock support, and account limits. An egress allowance is not unlimited retrieval.

AWS S3 is the native service of the API. It is the benchmark for feature coverage, regions, lifecycle controls, and permissions. A self-managed deployment compatible with MinIO trades managed fees for disks, replication, availability, backups, and upgrades. For low maintenance, managed storage is usually the simpler default.

## Compatibility

S3 compatibility holds feature by feature. Test each operation that a use requires:

- list, get, and put
- multipart requests
- request signing, a custom endpoint, and path addressing
- retention and deletion behavior
- client retries

IAM, lock modes, metadata semantics, and versioning differ between providers.

## Separation and retention

Use separate buckets, or strictly isolated access policies, for the cache, annex content, releases, and backups. Grant readers and writers only the permissions they need. Keep signing keys and administrative or delete credentials away from untrusted jobs. Define immutable artifact names, retention, checksum verification, and independent backup protection. R2 bucket locks and B2 object lock policies strengthen retention where supported. Verify their behavior under an administrative credential and during recovery.

## Cost model

The monthly cost is stored GB-months, plus request classes, plus egress and retrieval, plus any service overhead. Model typical usage and worst-case CI or cache traffic. Include minimum retention, concurrent jobs, cleanup of failed multipart uploads, and restore traffic. Enforce lifecycle rules that match the restore and release requirements.

## Sources

- [R2 billing terms](https://developers.cloudflare.com/r2/pricing/) (consulted 2026-12-17)
- [R2 S3 API](https://developers.cloudflare.com/r2/get-started/s3/) (consulted 2026-12-17)
- [R2 bucket locks](https://developers.cloudflare.com/r2/buckets/bucket-locks/) (consulted 2026-12-17)
- [R2 compatibility](https://developers.cloudflare.com/r2/api/s3/api/)
- [Backblaze B2 billing terms](https://www.backblaze.com/cloud-storage/pricing) (consulted 2026-12-17)
- [B2 S3 compatibility](https://www.backblaze.com/docs/cloud-storage-s3-compatible-api)
- [AWS S3](https://docs.aws.amazon.com/s3/)
