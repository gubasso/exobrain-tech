# Tailscale

Tailscale is a private network overlay, built on WireGuard, for enrolled devices. It removes the need to expose internal Git SSH, dashboards, and administration endpoints to the internet. A coordination service manages membership and peer connectivity. Where a direct connection fails, traffic goes through a relay.

## Operational concerns

- Scope membership, device enrollment, service tags, and grants or ACLs to the organization. Separate tailnets give independent account and administration boundaries.
- Private service access still needs application authentication and authorization. Network access to a Git browser does not grant access to every repository.
- Manage machine identities apart from human identities. Monitor enrollment and expiry, remove compromised nodes, and review grants.
- Add subnet routing or a private DNS strategy only where a requirement calls for it, and test it. Limit access to databases and admin services.
- Custom OIDC can connect a central identity provider. Verify the account, domain, and plan requirements. Plan the bootstrap for the case where the identity provider is unreachable.
- Keep an independent provider console or a break-glass recovery route. Test device revocation, and test an outage of the coordination service or of the identity provider.

## Managed or self-managed

Tailscale is a dependency on a managed service. Compare its account terms and feature limits with self-managed overlay options. Self-management moves the cost into identity, relay, control-plane, and update operations. [Identity providers](../identity/identity-providers.md) covers the federation side, and [private service ingress](./private-service-ingress.md) covers the ingress design.

## Sources

- [Tailscale documentation](https://tailscale.com/kb/)
- [Tailscale plans and terms](https://tailscale.com/pricing)
- [Identity providers](../identity/identity-providers.md)
