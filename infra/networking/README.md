# Networking

Network addressing, name resolution, filtering, overlays, and ingress for self-hosted services.

- [CIDR](./cidr.md): how a CIDR block states an address range, with a worked `/16` example.
- [DNS](./dns.md): fully qualified names, setting up DNS, dynamic DNS, and debugging `ddclient`.
- [Firewall](./firewall.md): installing and configuring `ufw`.
- [Metalink](./metalink.md): the download description format with mirrors and checksums.
- [Netmaker](./netmaker.md): the Netmaker server and its Netclient agent, with egress and ingress nodes.
- [Traefik](./traefik.md): notes on the Traefik reverse proxy.
- [Tailscale](./tailscale.md): the managed WireGuard overlay, its membership and grant model, custom OIDC, and the recovery route outside it.
- [Private service ingress](./private-service-ingress.md): private overlay, private DNS, and a reverse proxy for internal services, public routes kept apart, and bootstrap cycles avoided.
