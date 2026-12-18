# Nix binary caches

Nix builds each derivation into a store path, input-addressed or content-addressed. A binary cache serves built store paths and their metadata, so another trusted Nix client substitutes the built result instead of building it again.

A cache is not a source repository and not a catalog of release artifacts. The inputs and versions stay in the pinned Nix configuration of the project. A cache is an optimization. When the dependencies are available, Nix can rebuild any object that the cache lacks.

## Deployment alternatives

- Public upstream cache: serves the public packages that its builds cover.
- Native private cache: the Nix binary cache format on a file, HTTP, or supported S3 backend. A trusted builder publishes signed results, and the cache serves the metadata and NAR archives to authorized clients.
- Managed Nix cache, such as Cachix or another cache service: less configuration and access management, in exchange for a subscription, a service dependency, and a data policy.
- Self-hosted cache service, such as Harmonia: serves an existing Nix store, and adds availability and maintenance work.

A private S3-compatible store is a practical backend candidate. Verify the exact Nix version, the URL options, the credentials, the endpoint compatibility, and the serving mode. Native S3 support in Nix does not prove that every custom S3 endpoint works. An HTTPS frontend can serve the cache objects. Keep the read authorization of clients apart from the authorization to sign and publish.

## Lifecycle

A trusted build produces store outputs. The signing runtime holds the private key and signs them. The native Nix copy mechanism uploads the outputs to the cache. Developers and CI configure the authorized substituter and its trusted public key.

Verify each of these behaviors on a cold client:

- It fetches a signed, known path.
- It rejects an invalid signature.
- It falls back to a local build when the cache lacks an object.
- Its reader credentials cannot publish or overwrite an object.

Cache retention keeps every closure that a recovery needs.

## Separation

A cache can hold sensitive build outputs, store paths, and metadata. Give each company its own cache and policy. An untrusted job never publishes signed results and never reads the outputs of another organization.

## Sources

- [Nix reference manual](https://nix.dev/manual/nix/latest/)
- [nix copy](https://nix.dev/manual/nix/latest/command-ref/new-cli/nix3-copy)
- [Cachix](https://docs.cachix.org/)
- [Harmonia](https://github.com/nix-community/harmonia)
- [Object storage](../../infra/storage/object-storage.md)
