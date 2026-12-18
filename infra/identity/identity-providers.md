# Identity providers and application authentication

A central identity provider (IdP) gives reusable login, lifecycle management, federation, and policies. It does not replace application roles, infrastructure credentials, Git SSH access control, or network policy.

## Application authentication responsibility

| Application               | Native identity                                        | With a central IdP                                                                                 |
| ------------------------- | ------------------------------------------------------ | -------------------------------------------------------------------------------------------------- |
| Tailscale                 | Device and identity provider admission, grants         | OIDC federation, where the account and the identity flow support it                                |
| Gitolite                  | SSH key identity and repository ACL                    | Gitolite keeps SSH control. Identity events can automate enrollment and revocation                 |
| cgit                      | Proxy or web identity, repository visibility policy    | A proxy that speaks OIDC, plus an explicit repository mapping                                      |
| YouTrack                  | Accounts, project roles, auth modules                  | Configure the available OIDC or SAML integration and the role mapping, then verify them            |
| Concourse                 | Local or external auth and team roles                  | Configure a supported OIDC provider and group claims. Concourse keeps team assignment              |
| OpenBao                   | Auth methods, tokens, and policies                     | OIDC or JWT identity for humans and workloads. OpenBao keeps the runtime lease policies            |
| Bitwarden and Vaultwarden | Vault account, organization permissions                | SSO depends on the product, plan, and version. The master key and recovery rules stay              |
| Grafana Cloud             | Tenant account, service credentials                    | Verify the current federation entitlement and mapping                                              |
| Managed PostgreSQL        | Database, native, or cloud identity and database roles | Only where the provider supports suitable federation. Database credentials and roles stay separate |
| R2 and B2                 | Provider accounts and scoped API credentials           | Console federation is distinct from S3 runtime authorization                                       |
| Provider consoles         | Provider IAM                                           | Federation is optional and provider-specific. Runtime roles stay local to the provider             |

Verify each managed service: the specific offering, the auth protocol, the plan terms, the claims, lifecycle support, and admin recovery. A generic OIDC feature does not prove federation. Conditional support is not verified support.

## Federation evidence

The sources below were consulted on 2026-12-17. They show documented capability, not a tested deployment.

| Service       | Documented capability and plan evidence                                                                                                                                                                                                                   |
| ------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Tailscale     | [Custom OIDC](https://tailscale.com/docs/integrations/identity/custom-oidc) documents WebFinger discovery, the OIDC issuer, client credentials, and the openid, profile, and email scopes. Use the exact account setup, and verify migration eligibility. |
| YouTrack      | The [YouTrack authentication documentation](https://www.jetbrains.com/help/youtrack/cloud/openid-authentication-module.html) directs new integrations to OpenID Connect from 2026.1, in place of the legacy OpenID 2.0 modules. Test the mapping.         |
| Concourse     | [Generic OIDC auth](https://concourse-ci.org/docs/auth-and-teams/configuring/generic-oidc/) documents issuer-based configuration with its callback URL. Test the group and team mapping.                                                                  |
| OpenBao       | The [JWT/OIDC auth method](https://openbao.org/docs/auth/jwt/) documents the auth mount, discovery or JWKS, and policy roles.                                                                                                                             |
| Bitwarden     | [About SSO](https://bitwarden.com/help/about-sso/) lists SAML and OIDC for Enterprise organizations. Free editions and Vaultwarden can differ.                                                                                                            |
| Cloudflare    | [Dashboard SSO](https://developers.cloudflare.com/fundamentals/manage-members/dashboard-sso/) states availability for customers with custom email domains. Console SSO does not federate S3 credentials.                                                  |
| Backblaze B2  | [Enterprise console user management](https://www.backblaze.com/docs/cloud-storage-add-and-manage-users) documents SSO and SCIM for that console. Ordinary B2 accounts can differ.                                                                         |
| Grafana Cloud | [SAML authentication](https://grafana.com/docs/grafana/latest/setup-grafana/configure-access/configure-authentication/saml/) documents availability in Cloud and Enterprise. This does not establish the entitlement of a specific Cloud subscription.    |
| WorkOS        | The [WorkOS plans page](https://workos.com/pricing) lists AuthKit and enterprise SSO connections that are billed separately. It is a managed identity integration product, not automatic federation for every infrastructure tool.                        |

Where a commercial entitlement is unknown, keep a dated verification task with the proposed plan and the vendor answer before procurement. Make no yes or no claim without a source.

## Alternatives

| Approach                          | Strengths                                                                                                     | Operational trade-offs                                                                                        |
| --------------------------------- | ------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------- |
| Native application authentication | Fewest shared service dependencies, simple initial setup                                                      | Separate lifecycle and MFA policies, inconsistent login, harder revocation, no SSO                            |
| Keycloak                          | Mature OIDC and SAML, user federation, brokering, groups, admin console, REST and CLI automation, open source | A Java application, a database, upgrades, realm and client configuration, backup, HA, and security operations |
| Authentik                         | Modern operator UI, authentication flows, proxy and outpost integrations                                      | Flow and outpost complexity, operational dependencies, a different automation model                           |
| Managed Keycloak                  | Standards and portability, with application operations delegated                                              | Vendor SLA, feature and version constraints, exit and backup access, cost                                     |
| WorkOS or another managed IdP     | Hosted enterprise identity integration and developer tools                                                    | Product scope, billing per connection for enterprise federation, a service dependency                         |

A modern design alone does not make a product dependable. Evaluate these properties:

- standards support, admin surfaces, and API coverage
- version pinning and reproducible configuration
- access audit, upgrade cadence, and availability
- tenant separation, backup, and restore
- changes that automation and agents can test

The Admin REST API of Keycloak and its `kcadm.sh` CLI are mature inputs for deterministic operations. Terraform or OpenTofu providers and realm export and import help, but an export is not a complete live backup. Admin automation authenticates with scoped roles. An agent session never holds an unrestricted admin token.

## Tailscale integration and bootstrap

An external OIDC provider serves eligible custom identity configurations. Confirm the current subscription, the identity provider signup, the issuer and discovery URL, domain ownership, the required claims, and the group mapping. Plan emergency access for an outage of Keycloak, Tailscale, or DNS. Avoid a cycle in which access to Keycloak needs the VPN, and the VPN needs a Keycloak login.

## Validation

Sign in to each application with a new test identity. Verify MFA, provisioning, denied access, role and group changes, revocation, service account boundaries, and disaster recovery. Record the vendor plan, the source date, and the protocol. Verify each federation claim explicitly.

## Sources

- [Keycloak server administration](https://www.keycloak.org/docs/latest/server_admin/)
- [Keycloak Admin REST API](https://www.keycloak.org/docs-api/latest/rest-api/)
- [Authentik documentation](https://docs.goauthentik.io/)
- [WorkOS documentation](https://workos.com/docs)
- [Tailscale identity provider documentation](https://tailscale.com/docs/integrations/identity)
