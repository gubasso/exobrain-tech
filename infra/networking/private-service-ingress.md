# Private and public service ingress

An internal application is reachable only from its intended networks, and the application still enforces its own permissions. A typical design combines a private overlay such as [Tailscale](./tailscale.md), private DNS, and a reverse proxy. A public service uses explicit public DNS and TLS. Administrative endpoints stay off the public routes.

## Components

[Caddy](../web-server/caddy.md) terminates HTTP TLS and reverse-proxies to an application on loopback or on a private address. A DNS provider such as Cloudflare manages the public records, and [DNS](./dns.md) holds the general notes. A managed tunnel reduces the inbound ports that selected public HTTP routes expose. It adds vendor and routing dependencies, and it is optional. Certificates, validation, and callback URLs match the actual ingress design.

## Access controls

Use allow-listed [firewall](./firewall.md) rules, private database connectivity, a service-level access policy, and audit and telemetry. Test from an unauthorized external network. Test also from an authorized private device whose application roles are insufficient. Private DNS names stay out of public records, so the public zone does not reveal the service inventory.

## Bootstrap and failure

Avoid cycles between identity and network bootstrap. Publish only the endpoints that external users or federation callbacks need, and restrict the admin routes on their own. Keep access to the provider consoles when the VPN or the proxy fails.

## Sources

- [Caddy](../web-server/caddy.md)
- [Tailscale](./tailscale.md)
- [Cloudflare Tunnel](https://developers.cloudflare.com/cloudflare-one/networks/connectors/cloudflare-tunnel/)
