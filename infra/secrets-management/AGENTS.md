---
digest-of: infra/secrets-management
last-synced: 2026-12-18
token-estimate: 300
---

# AGENTS

## Scope

Secrets for three audiences: people who share records, deployments that declare encrypted configuration, and running jobs that request credentials. Identity providers live in `infra/identity/`, and the credential gateway of an agent lives in `programming/agent-integration/`.

## Key Points

- Human secrets: Bitwarden or Vaultwarden, one organization and one recovery path per company. A personal vault session never enters an agent or a pipeline.
- Declarative secrets: SOPS with age and sops-nix. Ciphertext and recipient rules live in private Git, plaintext never reaches the Nix store, and rotation encrypts again and rotates the secret itself.
- Runtime secrets: OpenBao adds central audit, dynamic leases, and CI retrieval. Concourse compatibility through its Vault backend is a test, not a documented fact. Recovery and unseal material stays outside the service and outside every task.

## Maintenance Notes

- The pages here win on disagreement. This digest routes.
