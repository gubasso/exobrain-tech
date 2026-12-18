# Decisions and rationale

[Stack](./stack.md) owns each selection and its status. This page holds the reasoning behind them. The linked subject pages hold the capabilities of each technology and the wider comparisons. Each company decides the order in which it implements the design.

## Composable engineering services

An integrated product in the style of GitLab or Gitea offers one UI, API, review system, issue tracker, check runner, artifact store and release page. Gitolite keeps ordinary Git and SSH authorization, with less forge-specific state and code. Each convenience that it lacks becomes a separate service that the company chooses on purpose. That freedom costs integration and operation work, and cgit, Tailscale, YouTrack and Concourse take on those roles. Native Git commands cover the repository interface, so a Git REST or gRPC layer waits for an integration or a remote query that needs it. Agents need consistent CLI or API access to tickets, CI and infrastructure. That need does not argue for a Git forge API.

YouTrack holds the tickets, the requests, the team communication and the record of the work. A branch is born from a ticket: the ticket comes first, then its ID, then the branch name. The reviewer records an explicit approval in YouTrack, and the server-side gate reads it there. YouTrack is therefore a hard dependency of landing. When YouTrack is unavailable, landing waits. Two integrations fit: the documented generic VCS project mapping with commit links through the API, or a direct hook and API integration. Either one needs a test with Gitolite. The review UI starts simple and can grow. An approval recorded in Git takes the tracker out of landing. [Gitolite signed-approval review](../../workflows/gitolite-signed-approval-review.md) documents that model as an option for other stacks.

## CI/CD

The pipelines, workers, UI and fly CLI of Concourse work with independent Git hosting and explicit workflows. Self-management adds PostgreSQL, the worker lifecycle, security, upgrades and capacity planning. In exchange, no forge binds the CI of each repository. Managed CI and build products stay valid for heavy execution. Low-cost permanent workers keep the baseline cost known and remove the engineering work of a fleet that scales to zero. A managed build service takes heavy jobs when the numbers favor it. Container services that run only workers can miss the runtime requirements of Concourse.

Managed PostgreSQL moves patching, backup and failover work to the provider, so the stack starts with it. PostgreSQL on a NixOS host serves where no managed offering fits.

## Storage and releases

Managed S3-compatible object storage removes the operation of a storage cluster. R2 is the first candidate, and B2 serves as an alternative and as an independent backup target. A native Nix binary cache avoids rebuilds of identical outputs without a dedicated cache vendor. Its compatibility and signing need a test before the stack relies on it. git-annex arrives early, because it tracks large content in Git with pointers, replicas and explicit placement. DVC and LFS stay useful in their own contexts.

Annotated Git tags and cgit present releases at the start, and object storage holds the binaries. No separate release server runs. The stack and any release automation tool stay independent of each other, and release-kit enters the evaluation once it supports Gitolite. Cargo source publication and binary installation are separate delivery channels. A structured release catalog and a rich UI wait until real needs show the canonical schema.

## Infrastructure

NixOS gives declarative host setup and reproducibility. OpenTofu provisions the resources of each provider. Native NixOS rebuilds, deploy-rs and Colmena fit different scopes. None of them supplies a runtime scheduler, autoscaling, service discovery or stateful orchestration. A small main server, a managed database and permanent workers form a viable topology without Kubernetes, so its design happens later. Provider APIs and CLIs give agents a bounded way to inspect resources and their cost.

## Network and security

Tailscale gives private reachability without an exposed VPN stack to maintain. Application authorization stays separate. Keycloak wins over Authentik and the managed identity alternatives for its mature standards, administration interfaces, automation and portability. Its resource needs, federation compatibility, upgrades and recovery are known costs. Self-hosted or managed Keycloak is a later hosting choice.

Bitwarden or Vaultwarden covers the credentials that humans share. SOPS, age and sops-nix cover encrypted bootstrap and configuration in Git. That covers the role of Gopass too, so a second tool for the same role adds nothing. Static encryption gives no central access audit, no dynamic credentials and no runtime credential service. OpenBao fills that separate runtime role. Its hosting and its implementation date are later decisions. Its integration with Concourse, its policies, its audit, its seal and unseal, and its recovery need tests. Vault and the managed alternatives stay inputs to the comparison. A managed OpenBao offering can reduce maintenance where the case holds.

## Company practices and operations

Documentation and search stay in plain text, native Git and the CLI. Each check carries independent labels for location, effort and semantic kind. The environment and activation tools of a project are conventions, not a mandate. Company deployments stay fully separate, even on the same products.

Declarative infrastructure, CLI tools, runbooks, deterministic gates and bounded agent capabilities make AI-assisted operations feasible. Monitoring, audit, backups, recovery, supply-chain controls, cost review and the project lifecycle are part of the design. Each one needs tests sized to the real risk. The selection of a tool claims no production readiness.
