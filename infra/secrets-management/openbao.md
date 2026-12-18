# Runtime secrets with OpenBao

OpenBao is an open-source fork of HashiCorp Vault. It provides a central secrets API, policies, authentication, leases, and audit. HashiCorp Vault and managed secrets systems are comparable alternatives. Evaluate the licensing, versions, plugin support, compatibility, service controls, and operational work before you choose.

## Why a runtime service

| Requirement                         | Static encrypted files                           | Runtime service                                  |
| ----------------------------------- | ------------------------------------------------ | ------------------------------------------------ |
| Versioned encrypted configuration   | Strong fit                                       | A separate role                                  |
| Central audit of access events      | Offline decryptions are not centrally observable | API audit events, when configured                |
| Dynamic credentials                 | No leases to issue or revoke                     | Supported engines issue time-limited credentials |
| Secret resolution in CI at run time | Custom decryption and bootstrap                  | Credential manager integration, where supported  |
| Human sharing                       | Use a human vault                                | API and policies, not an equivalent UX           |

A pipeline that needs a test database can request a short-lived database account under a narrow role. The job uses it, and the account expires or the service revokes it. This removes long-lived credentials from CI. It does not prevent misuse during the lease, and it does not make the job safe for untrusted code.

## Deployment and maintenance

Self-managed OpenBao on NixOS reduces configuration drift. It needs durable encrypted storage, TLS, initialization, seal and unseal, recovery, policy maintenance, audit routing, upgrades, backup and restore, and monitoring. Keep some recovery dependencies outside the service itself. Evaluate a supported storage backend, a resilient topology, and independent recovery material. With integrated Raft storage, follow the supported snapshot and restore procedure and the quorum requirements of the topology.

Managed OpenBao reduces update and availability work. Verify the operator, the SLA, the region, backup export and restore, administrative access, the auth engines, the plan terms, and the migration path. A generic product that is compatible with Vault is no evidence of a managed OpenBao service. Keep the candidates open until a current vendor check. Managed Vault services and the secret managers of the hyperscalers are alternatives. Assess their dynamic credentials, portability, and authentication.

## Managed service due diligence

A managed application host differs from a managed secrets service with resilient storage and a tested recovery contract. For any managed offering, verify these points:

- custody of the seal, and auto-unseal
- tenant isolation and exports
- audit retention and service levels
- upgrade responsibilities, support, and migration

A low bill does not establish trust.

## Concourse integration

Concourse documents a Vault credential manager backend. The related API of OpenBao makes compatibility plausible, not proven. Test a supported pinned pair of versions, with these parts:

- the chosen auth method, the KV path, and its version
- lookup rules and credential availability
- lease handling and retry and failure behavior
- isolation between teams and pipelines

Scope the pipeline identities. An untrusted task cannot request release secrets. Restrict access to the workers and the control plane.

A variable such as `((repo-deploy-key))` resolves through a configured Concourse credential manager. This needs a passed compatibility test and a policy setup. Recovery and unseal material never enters a task.

## Audit and security

Enable the supported audit devices before real workloads. Protect the logs, and monitor their delivery and failures. Audit logs do not replace application authorization. Audit records can hold sensitive metadata, so restrict access to them. Revoke compromised identities. Test the restore of both the encrypted state and the recovery mechanism.

## Sources

- [OpenBao documentation](https://openbao.org/docs/)
- [Database secrets engine](https://openbao.org/docs/secrets/databases/) (consulted 2026-12-17)
- [Concourse credential management](https://concourse-ci.org/creds/) (consulted 2026-12-17)
- [HashiCorp Vault documentation](https://developer.hashicorp.com/vault/docs)
