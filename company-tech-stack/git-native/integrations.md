# Integrations

These contracts are proposals to validate, not running integrations. Each company keeps its configuration and integration code in its private infrastructure repository, with automated tests and explicit service accounts.

## Git and tickets

Git over SSH stays the repository interface. cgit gives a private read-only browser that follows the visibility of each repository. A Tailscale network policy alone does not give per-repository visibility. Enforce cgit authorization through a trusted proxy or separate authorized views. Test every route, snapshots, raw objects and clone endpoints included.

YouTrack is the authority for ticket, review and approval state. Every branch starts from a ticket: the ticket comes first, and the branch name derives from its ID. Agents and integrations reach tickets through the REST API of YouTrack, behind the approved credential gateway. A thin wrapper can expose list, view, create, update, comment and transition commands. No Git REST server is needed.

At landing, the trusted server-side gate of Gitolite runs these steps:

1. It authenticates the actor and checks the target ref.
2. It derives the issue from the branch and reads the approval record of that issue.
3. It validates the exact candidate commit and the required CI results.
4. It rejects an unauthorized or stale change.

[Git-native review](../../workflows/git-native-review.md) holds the detailed invariants. Test the refusal on a failed ticket API, a stale approval, a failing build, a force push, a direct push, a tag write and an administrative bypass. The gate runs in a supported Gitolite hook or authorization extension. It never overwrites the hooks that Gitolite manages. YouTrack is a hard dependency of landing: when its API is unavailable, the gate refuses, and landing waits.

## Concourse and tickets

Example: a developer pushes the branch `ENG-123-add-search`. A Git resource detects the branch version and records its immutable commit. The pipeline extracts and validates the issue ID, runs the checks and builds an auditable result. When a job fails, a failure hook or a notification task posts a comment on the issue and updates a dedicated CI field in YouTrack. The update carries the repository, the SHA, the pipeline, job and build identity, the URL and the result. The service account holds only the issue permissions it needs. A user receives the notification through YouTrack subscriptions and workflow policy.

A rebuild or a retry keys its update by company, repository, SHA, pipeline and build ID. A late old job must not replace the status of a newer candidate. A missing or ambiguous issue ID is a mapping error, never permission to update another ticket. A YouTrack outage leads to a retry or to an alert. For a mandatory gate, missing trustworthy evidence is a failure.

## Secrets and execution

A trusted runtime receives its bootstrap configuration from SOPS through sops-nix, with tightly scoped file ownership. OpenBao issues runtime secrets by service identity and policy. The Vault-compatible credential manager of Concourse is a candidate integration. Test the exact OpenBao version, authentication method, mount path, KV version, secret interpolation, credential lifetime and failure behavior. A runtime that can obtain a sensitive credential is privileged, even where the UI hides the value from a user.

Each trusted worker has separate policies to read and publish the cache and to reach object storage. A candidate build gets no release or deploy credentials. A dedicated protected pipeline publishes artifacts and releases. A heavy build goes to a scoped API with immutable inputs, capped resources, timeouts, verified results and cleanup. Durable outputs live in object storage, not on worker disks.

## Identity and network

Tailscale handles reachability and device admission. Keycloak supplies application identity where an application supports it. Keycloak can broker an external identity, and Tailscale supports custom OIDC under specific provider and account conditions. Confirm the current plan and the signup and bootstrap path before enabling it. Each application keeps its own roles and permission mappings. Gitolite authorizes SSH keys on its own. Git, issue updates, CI, monitoring, deployment and publishing each use their own service account. Offline recovery paths cover a failure of Keycloak or Tailscale.

## Release and deploy

A protected tag starts a release pipeline only after the required checks pass. The pipeline builds in a pinned environment and verifies the digest. It publishes binaries and checksums to the object storage of the company. Where a Rust project is authorized for it, the pipeline publishes its source package to crates.io. For cargo-binstall, package metadata or another configured discovery source names the supported binary archive URLs. cgit presents each tag and its annotation, with artifact links where they are stable. No new release web application runs at the start.

A separate deployment identity reconciles reviewed OpenTofu and NixOS changes. A deployment names an artifact digest and a release identity, never a mutable tag. Health checks, rollback criteria, database schema compatibility and audit receipts belong to the deployment pipeline.

## Operations

Alloy or another collector sends service metrics, logs and audit events to the telemetry of the company. Repository, issue, candidate, build and deployment IDs correlate them. External uptime probes and independent alert delivery detect an outage of the main server. Backups hold application-consistent data and encrypted configuration on independent storage. The recovery credentials and restore procedures stay reachable outside the failed chain of dependencies.
