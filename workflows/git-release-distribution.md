# Git-native release distribution

Git tags can be the canonical version markers. An annotated tag carries a message, a target commit, and the identity of the tagger, and it can carry a signature. Git server authorization restricts who creates and rewrites tags. A tag is not an artifact upload, and it is not a deployed version.

## Release metadata

A first release can use an annotated tag with release notes, the target commit, and stable links to the published assets or to a manifest in object storage. A Git browser such as [cgit](../tools/git/cgit.md) lists tags and their annotations. Verify how the links render and who can see them. Keep public distribution assets apart from private assets and from storage credentials.

## Publishing

A protected release pipeline does these steps:

1. It consumes the approved source commit and version.
2. It builds in a pinned environment and checks the outputs.
3. It computes digests.
4. It publishes through authorized publisher identities.
5. It records receipts.

Use immutable per-version paths. A version never reappears with different bytes. A signed manifest can hold the version, the target, the SHA, the artifact URI, the platform, the digest, and an optional SBOM or provenance record. This format is a proposal, and it grows only when a need appears.

Release automation tools can implement this pipeline. Keep the release design independent of any one tool, and choose the tool per project. A tool built around a forge needs adapters for Gitolite, a ticket tracker, a CI system, and object storage. Claim no adapter before it exists.

## Rust source and binary distribution

`cargo publish` uploads a Rust source package and its metadata to crates.io, under the registry rules and a scoped publishing token. It does not upload binary artifacts. `cargo install` compiles a crate from source.

cargo-binstall fetches prebuilt binaries from the sources it supports. The common conventions are release assets on supported forges, package metadata with an artifact URL and an archive format, and supported fallback sources. Depending on configuration and availability, it falls back to a build from source.

For releases on generic object storage, configure the supported `package.metadata.binstall` conventions for the URL, the format, and the binary directory, with one archive per target, and test them. Verify the authentication and signature behavior of the deployed cargo-binstall version. Public crates.io metadata never points by accident to a private or unauthorized company artifact.

## Web projection and deferred decisions

A tag list and its annotations are enough for a simple release page. A rich release catalog needs structured machine-readable metadata, access control, platform filters, and asset links. Choose the canonical metadata source before you build the UI, and generate every presentation from it. Keep this problem apart from artifact storage and from registry publication.

## Sources

- [Git tag](https://git-scm.com/docs/git-tag)
- [Cargo publishing](https://doc.rust-lang.org/cargo/reference/publishing.html)
- [cargo-binstall](https://github.com/cargo-bins/cargo-binstall)
- [Supporting cargo-binstall, URL templates and archive formats](https://github.com/cargo-bins/cargo-binstall/blob/main/SUPPORT.md) (consulted 2026-12-17)
- [cgit](../tools/git/cgit.md)
