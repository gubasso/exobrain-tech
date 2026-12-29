# Infrastructure

Infrastructure notes cover provisioning, hosts, networking, identity, secrets, storage, containers and orchestration.

Containers and Kubernetes are separate domains. A container packages and runs one process tree from an image on one host. Kubernetes schedules and reconciles many containers across the nodes of a cluster, with its own networking, storage and operations.

- [aws](./aws/) holds Amazon Web Services notes.
- [containers](./containers/README.md) covers Docker, Podman and devcontainers: images, Compose, secrets and cleanup.
- [devops](./devops/README.md) covers CI execution, Concourse, OpenTofu, NixOS deployment, backup and recovery, cost, observability and supply chain.
- [filesync](./filesync/) covers file synchronization tools.
- [gcp](./gcp/) holds Google Cloud Platform notes.
- [identity](./identity/README.md) compares central identity providers with the authorization that each application keeps, with dated federation evidence.
- [kubernetes](./kubernetes/README.md) covers cluster concepts, kubectl, Minikube and a deployment architecture study for a later decision.
- [networking](./networking/README.md) covers addressing, DNS, firewall, the Tailscale overlay and private service ingress.
- [research](./research/) holds infrastructure research notes.
- [sandbox-isolation-backends](./sandbox-isolation-backends/README.md) is the canonical, vendor-neutral reference for KVM-class microVM isolation (libkrun and `crun --krun`). It holds the threat model, the runtime catalog, the decision rationale, comparisons and operational notes.
- [secrets-management](./secrets-management/README.md) covers human vaults, SOPS and age for declarative secrets, OpenBao for runtime credentials, and development secrets for one command.
- [server-vps](./server-vps/) covers server and VPS administration.
- [storage](./storage/README.md) covers S3-compatible object storage, its compatibility tests, bucket separation and cost model.
- [web-server](./web-server/) covers web server configuration.
