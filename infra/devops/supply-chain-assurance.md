# Supply chain assurance

Build integrity starts with reviewed source, pinned dependencies, and explicit environments. Use the native update and audit tools of each language, and schedule them in CI where needed. An agent can propose updates. It cannot approve them, and it cannot change the trusted gates that judge its change.

## Scans and inventories

Use dependency lock files, verified inputs, relevant security scans, and SBOM generation. Trivy is one candidate for scans of repositories, filesystems, containers, and vulnerabilities, depending on the project type. Define the severity policy, the exceptions, their owners, and their expiry deliberately. A vulnerability scanner alone does not establish security.

## Signatures and provenance

A release pipeline can publish digests, signatures, and provenance. Git supports signed commits and tags. Cosign is a candidate for signing and verifying compatible artifacts and container images. Keep the release signing and publication keys in trusted runtimes, with a restricted identity and an approval step. Verify at consumption or at deployment.

Each record answers its own question:

- An SBOM states which dependencies are present.
- Provenance describes how an artifact was built.
- A signature binds an identity to data under its trust policy.

SLSA is a framework for supply chain provenance and build integrity. Claim a SLSA level only after you check every applicable requirement. Adoption of a tool does not imply a level.

## Sources

- [Trivy](https://trivy.dev/latest/docs/)
- [Sigstore Cosign](https://docs.sigstore.dev/cosign/)
- [SLSA](https://slsa.dev/)
- [Quality gates](../../programming/project-bootstrap/04-quality-gates.md)
