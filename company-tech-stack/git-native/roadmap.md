# Open design work

The public stack describes the design. Each company plans and owns its implementation, the order in which it introduces each component included.

## Open design questions

- Choose the providers, the regions, the managed PostgreSQL offering and the service hosting by total cost, reliability, APIs, networking and recovery needs.
- Decide between self-managed and managed hosting for Keycloak and OpenBao.
- Establish the account ownership, billing, tailnet, identity, secrets bootstrap, recovery material, private infrastructure repository and documentation repository of each company.
- Establish the service versions, minimal resource sizing, backup design, recovery targets and operational responsibilities.
- Evaluate release-kit as release automation once it supports Gitolite. The stack and release-kit stay independent of each other.

## Evidence each integration needs before use

- Gitolite and cgit: visibility per repository, SSH and HTTP read restrictions, protected refs, and backup and restore.
- YouTrack: issue access from the CLI, ticket-first branch mapping, a recorded reviewer approval of an immutable candidate, and scoped service identities. Confirm the plan and the API features that support them.
- Concourse: the control plane, managed PostgreSQL and one dedicated permanent worker. Then build reproducibility, notifications, read and write limits on the cache, and trusted handling of candidate receipts.
- Landing gate: approval of the exact SHA together with the CI gate, race conditions, refusal behavior, and refusal while YouTrack is unavailable. Enforce no untested hook on a live project.
- OpenBao: credential retrieval, audit, short-lived leases, path separation and recovery. SOPS bootstrap and the recovery of the human vault get their own tests.
- Storage: compatibility of the R2 and B2 object APIs with concrete clients, the signed Nix binary cache, the git-annex remote and the trusted credential gateway. Test download and recovery as well as upload.
- Releases: one protected annotated release with test artifacts and checksums. For Rust, crates.io and cargo-binstall distribution through a test procedure outside production.

## Operational readiness

- Monitor service availability, worker capacity, disk, PostgreSQL, secret health, backups and cost. Exercise the alert route while the primary infrastructure is down.
- Run restore exercises for the Gitolite configuration and repositories, YouTrack, the database, Keycloak and OpenBao, the IaC state and the artifacts. Confirm retention and independent credentials, and measure the recovery time.
- Establish the environment bootstrap, the hook taxonomy, the ticket lifecycle, release permissions, dependency upgrades, revocation, audit retention and project archiving.
- Automate routine operations as reviewable tasks. Test agent failure, scope violations and recovery before an agent gets wider permissions.

## Deferred capability triggers

| Trigger                                                    | Response                                                                                                                                 |
| ---------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------- |
| Heavy jobs cause queue delay or costly permanent capacity  | Evaluate managed build delegation or elastic worker enrollment                                                                           |
| UI or search needs exceed Markdown and cgit                | Evaluate generated docs, indexed search and a release UI from explicit canonical metadata                                                |
| Several services need scheduling, rollout or orchestration | Design the use of Kubernetes, starting from the [deployment architecture study](../../infra/kubernetes/deployment-architecture-study.md) |
| Identity or secrets maintenance grows excessive            | Evaluate managed service plans with durable exit and migration paths                                                                     |
| More packages need access control or discovery             | Evaluate a private package registry or OCI registry                                                                                      |
| A service need has no native CLI answer                    | Write a small wrapper first, and an API service only when the wrapper falls short                                                        |

No implementation proof exists until the acceptance tests produce receipts. Record the date of each provider research, the assumptions of each scenario and the open questions, and invent no current price or contract term.
