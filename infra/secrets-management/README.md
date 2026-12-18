# Secrets management

Three kinds of secret need three kinds of tool: records that people share, encrypted configuration that a deployment declares, and credentials that a running job requests. Select the smallest combination that meets the human, declarative, and runtime requirements.

- [Human secrets](./human-secrets.md): shared encrypted vaults such as Bitwarden and Vaultwarden, company separation, and why a personal vault session stays out of agents and pipelines.
- [SOPS and age](./sops-age.md): encrypted declarative configuration with sops-nix, recipient rotation, and the gaps that a runtime service fills.
- [OpenBao](./openbao.md): central runtime access, audit, dynamic leases, the Concourse credential manager, and the due diligence for a managed offering.
