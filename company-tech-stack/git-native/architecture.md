# Architecture

One company environment holds a private Git service, an issue tracker, a CI control plane, worker capacity, identity and secrets systems, object storage, deployment infrastructure and monitoring. Each service can move to another host on its own. The main server can host several low-volume applications, within its capacity and its recovery plan. Kubernetes is an option for later.

```text
Human / agent workspace
    |  scoped identity and authorized CLI
    |  private network
    +--> Gitolite (SSH) --> bare Git repositories --> cgit (read-only)
    +--> YouTrack (tickets, approval, notification)
    +--> Concourse (fly, UI, pipeline control)
                   | --> permanent workers
                   | --> managed heavy-build service (optional)
                   | --> Nix cache / artifacts in object storage
                   | --> registry publication / authorized deployment
    +--> authorized operations gateway

Gitolite protected ref update <-- approval + required check receipt
Concourse job outcome --------> YouTrack ticket

Keycloak: application identity and groups
Tailscale: private network and reachability policy
OpenBao: runtime secrets and audit
SOPS + age + sops-nix: encrypted declarative bootstrap/configuration
Bitwarden/Vaultwarden: human credentials and shared secure records

OpenTofu --> provider infrastructure --> NixOS deployment
Observability and encrypted backups --> independent recovery path
```

## Deployment boundaries

- Main application server: a modest NixOS VPS runs Gitolite, cgit and the control-plane services that fit, such as Concourse web, Keycloak, OpenBao or other low-volume applications. Colocation is a choice, not a requirement. Resource isolation, security and recovery decide it.
- Database: managed PostgreSQL from the start serves Concourse and the other compatible applications. Each application gets its own role, and its own database or instance where possible. The vendor, capacity, connectivity, backup and point-in-time recovery, and upgrade policy are decided later. No database port is public. PostgreSQL on a NixOS host is the option where no managed offering fits.
- CI workers: dedicated low-cost Linux hosts run all the time. The worker trust boundary stays apart from the main server and from other companies. Heavy jobs can call a managed build service. Before a company uses temporary workers, it tests their runtime support, connectivity, enrollment, cleanup and cost.
- Object storage: buckets that the company owns hold release artifacts, backups, annex content and cache. Each purpose gets its own access and retention controls. A second provider can hold independent backup copies.
- Public edge: Caddy and Cloudflare DNS expose the public product endpoints and the identity callbacks that need it, and nothing else. Private administrative interfaces use Tailscale and application authorization.
- Telemetry and alerting: a system outside the primary failure domain monitors the services. A recovery route works when the primary server, the identity provider, the network or the secrets service is down.

## Sources of truth

| Concern                             | Authority                                                  |
| ----------------------------------- | ---------------------------------------------------------- |
| Code, docs, project conventions     | Git repository and commit                                  |
| Ticket lifecycle, authorized review | YouTrack issue and its recorded reviewer approval          |
| Build result                        | Concourse build for the exact candidate and policy         |
| Released version                    | Protected annotated Git tag and its target commit          |
| Artifact bytes                      | Object store digest and signed manifest, where used        |
| Infrastructure intent               | IaC configuration in private Git                           |
| Provisioned resource state          | OpenTofu state and observed provider state                 |
| Identity                            | Company identity provider and the bindings of each service |
| Runtime secrets                     | OpenBao                                                    |
| Human shared secrets                | Bitwarden or Vaultwarden                                   |
| Encrypted bootstrap intent          | SOPS files in private Git                                  |
| Telemetry                           | Monitoring and audit system                                |

The authority for release metadata beyond annotated tags is an open design question. The artifact manifest is a proposed integrity mechanism, not a committed schema for a release catalog.
