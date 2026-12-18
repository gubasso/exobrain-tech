---
digest-of: infra/devops
last-synced: 2026-12-18
token-estimate: 600
---

# AGENTS

## Scope

Infrastructure and DevOps notes for self-hosting, CI/CD, backups, IaC, storage, and the operational design of a self-hosted company stack: CI execution, deployment, recovery, cost, observability, and supply chain.

## Key Points

- Ansible: configuration automation notes.
- Backups: backup strategy material, with restic and storage guidance. The recovery design names the authoritative state of each service, keeps some recovery credentials outside the primary identity and secrets systems, and proves recovery by a dated restore test.
- CI: Concourse runs a web node, PostgreSQL, and workers. It has no turnkey approval workflow, so a narrow adapter connects the tracker and the Git gate. The scheduler and the job runtime are separate choices, and a delegated heavy build returns a verified digest.
- IaC: the IaC overview and the Terraform reference, plus OpenTofu with protected remote state and reviewed plans. NixOS manages hosts apart from provisioning, and deploy-rs and Colmena are optional activation aids.
- Cost: attribution per company and per project, and enforced limits, because a budget alert is not a spending cap.
- Observability: alerts reach their owner without the incident tracker. Audit records correlate actor, issue, candidate SHA, and build.
- Supply chain: an SBOM, provenance, and a signature answer different questions. No SLSA level is claimed from tool adoption alone.
- Gateway: notes on the fractal gateway pattern for self-hosting.

## Maintenance Notes

- Update when new DevOps reference docs are added in this subtree.
- Kubernetes lives in `infra/kubernetes/`, secrets in `infra/secrets-management/`, identity in `infra/identity/`, and object storage in `infra/storage/`.
