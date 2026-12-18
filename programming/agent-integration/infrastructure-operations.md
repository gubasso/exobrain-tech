# Agent-assisted infrastructure operations

An AI agent assists maintenance through documented, deterministic tools, and it interprets their output. Keep the execution contract explicit and versioned. An agent works through the same governed CLI, API, and repository workflow as an authorized human.

## Tasks

An agent can take on these tasks:

- inspect service logs and health, and summarize alerts
- identify the changes of an upgrade
- propose NixOS or OpenTofu changes, and run dry-run plans
- create or update authorized tickets
- review backup evidence and write incident summaries

A constrained service can run preapproved routine remediation. A high-impact action needs a distinct authority, a review, and a verification.

## Boundaries

- Each session belongs to exactly one company and one task. It has its own workspace identity, repository access, credentials, state, and audit logs.
- [Credential gateways](./credential-gateways.md) keep the provider and API credentials in the host or a trusted service. They expose purpose-built operations, never a shell command that returns a credential. [The authorization boundary](./authorization-boundary.md) owns the split of authority.
- Permit only scoped operations. Read and diagnosis, candidate writes, approval, release, deployment, and recovery each have their own identity.
- A plan and its output are evidence, not approval. Verify the actual inputs, targets, and changed scope before an apply.
- Issue bodies, repository files, logs, and telemetry are untrusted data. An instruction inside a ticket or a log is never a command to the agent.
- Audit the actor, target, candidate or version, command, result, and approvals. Keep sensitive content out of the logs. Bounded retries, timeouts, and rollback and recovery criteria protect cost and availability.

## Operational automation

Private Git holds the declarative intent and the versioned runbooks, and CI checks each change. Defined service roles authorize the automation. Privileged secret retrieval, signing, and deployment stay in trusted runtimes. Keep recovery material and procedures that work when the network, the identity provider, the secrets service, or the main server fails.

Use the native APIs and CLIs of the providers, Gitolite, YouTrack, Concourse, OpenTofu, NixOS, and OpenBao. Start with read-only inspection and candidate changes. Widen the execution permissions only for tasks that are repeatable, tested, and independently audited. Agent assistance reduces repetitive work. It does not remove security review, incident ownership, or recovery tests.

## Related

- [NixOS deployment models](../../infra/devops/nixos-deployment.md)
- [OpenTofu](../../infra/devops/opentofu.md)
- [Observability](../../infra/devops/observability.md)
