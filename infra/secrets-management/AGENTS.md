---
digest-of: infra/secrets-management
last-synced: 2026-12-29
token-estimate: 350
---

# AGENTS

## Scope

Secrets for four audiences: people who share records, deployments that declare encrypted configuration, running jobs that request credentials, and developers who need a secret for one command. Identity providers live in `infra/identity/`, and the credential gateway of an agent lives in `programming/agent-integration/`.

## Key Points

- Human secrets: Bitwarden or Vaultwarden, one organization and one recovery path per company. A personal vault session never enters an agent or a pipeline.
- Declarative secrets: SOPS with age and sops-nix. Ciphertext and recipient rules live in private Git, plaintext never reaches the Nix store, and rotation encrypts again and rotates the secret itself.
- Runtime secrets: OpenBao adds central audit, dynamic leases, and CI retrieval. Concourse compatibility through its Vault backend is a test, not a documented fact. Recovery and unseal material stays outside the service and outside every task.
- Development secrets: the environment loader never loads a secret into the shell. `development-secrets.md` states the valid designs and the tools.

## Maintenance Notes

- The pages here win on disagreement. This digest routes.
