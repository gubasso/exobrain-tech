# Secrets management

Four kinds of secret need four kinds of tool: records that people share, encrypted configuration that a deployment declares, credentials that a running job requests, and secrets that a developer needs for one command. Select the smallest combination that meets the human, declarative, runtime, and development requirements.

- [Human secrets](./human-secrets.md): shared encrypted vaults such as Bitwarden and Vaultwarden, company separation, and why a personal vault session stays out of agents and pipelines.
- [SOPS and age](./sops-age.md): encrypted declarative configuration with sops-nix, recipient rotation, and the gaps that a runtime service fills.
- [OpenBao](./openbao.md): central runtime access, audit, dynamic leases, the Concourse credential manager, and the due diligence for a managed offering.
- [Development secrets](./development-secrets.md): a secret for one command on the machine of a developer, the valid designs with their limits, and the command form of each tool.
