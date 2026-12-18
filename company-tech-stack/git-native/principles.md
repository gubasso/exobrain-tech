# Principles

## Architecture

- Prefer native Git semantics, SSH, files and standard CLI tools. Add an API, a wrapper or a service only for a demonstrated need.
- Use narrowly scoped tools that interoperate through documented protocols. Keep custom glue and workarounds to a minimum.
- Prefer declarative and reproducible infrastructure and development environments, with reviewable changes and explicit versions.
- Combine low-cost self-managed servers with managed databases, storage and burst compute where the managed service reduces maintenance or cost.
- Favor open-source and self-hostable software where it gives real autonomy. Managed hosting of that software is a valid form of operation.
- Keep business and technical documentation as plain text in Git. A web interface is an optional projection of that source.
- Keep each authoritative fact in one source. Run no second metadata system for the same facts.
- Give humans and agents the same observable, authorized workflows. Deterministic commands and auditable receipts come before automation.
- Start with a minimal deployment. Record the alternatives and the conditions that justify more complexity.

## Company isolation

Each company is an independent boundary for administration, security, billing and data. Give each company its own:

- provider accounts or independently administered tenancies
- tailnet
- identity deployment, or a hard isolation that is shown to be equivalent
- secrets stores, repositories, workspaces, artifacts, caches, backup destinations and state

One provider or one product can serve several separate company accounts. A shared administrative identity on the device of a human must never give an agent access across companies.

A parent folder or a workspace organizes the files of one company. It is not an authorization boundary. Use distinct OS users, containers or stronger isolation where the risk requires it. Companies share no repository, artifact, credential, backup, cache or code. They can share public conventions and specifications. Before a company adopts a managed service, test its account boundaries and its administrator access.

## Authority

Network reachability is one boundary. Each service also enforces its own authorization. Keep human accounts apart from service identities, build identities, release publishers, deployers and agent capabilities. A review applies to one immutable candidate. A failed or unavailable mandatory check blocks landing. Trusted runtimes and gateways hold the credentials. A credential never enters an agent prompt or an untrusted job environment.

The library states the general rules in [agent authorization](../../programming/agent-integration/authorization-boundary.md) and [credential gateways](../../programming/agent-integration/credential-gateways.md).
