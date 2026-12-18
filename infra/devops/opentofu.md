# OpenTofu and infrastructure provisioning

OpenTofu describes provider resources, their dependencies, and their lifecycle in declarative configuration. Pin the provider set. Review the plan, and apply it under a scoped identity. Compare the state with the actual resources. [Terraform](./terraform.md) is a related option. Compare provider compatibility, licensing, and the supported state features for the exact versions.

Provision networks, servers, firewall rules, DNS, databases, object buckets, and permissions through a provider API where the provider covers them. The native CLI and API of a provider serve inspection, diagnostics, and resources that have no suitable declarative support. NixOS configuration manages the host and its services apart from OpenTofu. [Infrastructure as code](./iac-infra-as-code.md) holds the general notes.

## State and plans

Infrastructure state can hold sensitive values, also when a variable is marked sensitive. Use protected remote state, supported locking, encryption, and state backups that restore independently. Restrict who reads and who writes the state.

The plan review covers destructive operations and drift. Where the tool supports it, apply the reviewed plan itself. A change to the state or to a provider resource can require a new plan.

## Provider evaluation

AWS, Google Cloud, and Azure offer broad API and service ecosystems, with cost models that can grow complex. Hetzner, DigitalOcean, Hostinger, and similar VPS providers offer predictable server plans, with varying management and API coverage. Confirm these points for each provider:

- NixOS image or install support, and a recovery console
- OpenTofu provider and API coverage
- regions, backups, networking, and traffic terms
- billing controls, and CPU and memory policies

Keep self-managed server hosting apart from managed PostgreSQL and storage, so each can use a suitable vendor. Not every VPS provider offers a compatible managed database. [VPS providers](../server-vps/vps-providers-hosting.md) holds the provider notes.

## Sources

- [OpenTofu documentation](https://opentofu.org/docs/)
- [Sensitive state data](https://opentofu.org/docs/language/state/sensitive-data/) (consulted 2026-12-17)
- [Infrastructure as code](./iac-infra-as-code.md)
- [VPS providers](../server-vps/vps-providers-hosting.md)
