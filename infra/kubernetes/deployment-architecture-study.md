# Kubernetes deployment architecture study

Status: research for a later design decision, when a stack needs orchestration. The study decides whether running applications on Kubernetes avoids rework or creates needless maintenance.

## Compare

| Model                                            | Benefits                                                           | Costs and risks                                                                     |
| ------------------------------------------------ | ------------------------------------------------------------------ | ----------------------------------------------------------------------------------- |
| One NixOS VPS with systemd services              | Simple declarative host, low cost, minimal orchestration           | Single failure domain, manual capacity and failover                                 |
| Several NixOS hosts with deploy-rs or Colmena    | Declarative fleet, control and service isolation                   | Host coordination, and application orchestration is still missing                   |
| Lightweight self-managed Kubernetes, such as k3s | Kubernetes API and scheduler with a small initial footprint        | Cluster networking, storage, upgrades, backups, certificates and failure handling   |
| Managed Kubernetes                               | The provider operates the control plane, standard scalable runtime | Worker and add-on costs, vendor dependencies, service limits and operational skills |

Assess each model on these criteria:

- API and CLI quality, and provisioning through OpenTofu.
- NixOS integration, and support for the needed architectures and regions.
- Networking and ingress.
- Identity, RBAC and secret delivery.
- Persistent storage, workload migration and recovery.
- Application declarations kept in Git.

Compare the cost and the maintenance hours of a plain NixOS deployment with both cluster options. Treat distributions such as k3s as candidates, not commitments.

## Proof of concept

Provision a disposable test environment, isolated per company. Choose one simple stateless service. Add one stateful service only where the test needs it. Exercise each of these:

- Health-checked rollout, rescheduling after a failure, and rollback of an update.
- DNS and ingress.
- Secret rotation, and an isolated service account and network.
- Distribution of signed images.
- Restore of persistent storage, and recovery of the cluster.

Decide for Gitolite, YouTrack, Concourse, OpenBao and Keycloak whether each runs inside the cluster, on a separate NixOS host, or as a managed service. A Concourse worker runtime can need hosts of its own, even when its control plane runs in Kubernetes.

Measure these against a single host:

- Minimum fixed monthly cost and incremental cost per workload.
- Operator effort.
- Cold-start and rollout delay.
- Restore time.

Include the cost of external managed PostgreSQL, object storage and the registry in both scenarios. Record the versions, provider constraints, an architecture diagram, risks, trade-offs and the exit strategy. Choose only after a concrete result.

## Sources

- [Kubernetes production environments](https://kubernetes.io/docs/setup/production-environment/)
- [k3s](https://docs.k3s.io/)
- [NixOS deployment](../devops/nixos-deployment.md)
