# Human secret sharing

Bitwarden and Vaultwarden give a password manager UI for human credentials and secure records. Bitwarden has official hosted and self-hosted forms. Vaultwarden is an independent compatible server, with its own support, feature compatibility, and operational trade-offs.

## Sharing and separation

Organization collections and permissions share records among authorized people and keep them apart from others. Give each company its own account or organization and its own recovery path. Verify the SSO and the administrative event and audit features of the chosen edition. A server that a Bitwarden client accepts does not have every enterprise feature by default.

## Limits

A password manager is not a dynamic CI credential service. A vault CLI serves trusted administration. A broad personal session injected into an agent or a pipeline breaks the separation. Keep human account recovery, MFA, emergency access, encryption, and backups explicit.

## Neighbors

Gopass is a password store driven by Git and a CLI, for individual or team workflows. [SOPS and age](./sops-age.md) serve a file-oriented workflow, and cover the overlap where the requirement is declarative secret management. [OpenBao](./openbao.md) serves runtime access.

## Sources

- [Bitwarden](https://bitwarden.com/help/)
- [Vaultwarden](https://github.com/dani-garcia/vaultwarden)
- [Gopass](https://www.gopass.pw/)
