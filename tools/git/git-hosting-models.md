# Git hosting models

Git is a distributed version control system. A hosting product adds remote storage, authentication, authorization, and often collaboration services. Compare these responsibilities one at a time before you select a product.

## Integrated forge and Git-only hosting

| Capability                       | Gitolite with ordinary Git                         | Integrated forge (GitLab or Gitea style)                   |
| -------------------------------- | -------------------------------------------------- | ---------------------------------------------------------- |
| Git over SSH: clone, push, fetch | Native Git and SSH key permissions                 | Native Git plus forge identities                           |
| Repository administration        | Versioned Gitolite admin configuration             | UI, API, and product-specific configuration                |
| Browser                          | Add cgit or another browser                        | Built in                                                   |
| REST API                         | Native Git for ref and object operations           | Product API for metadata and automation                    |
| Issues, boards, approvals        | Separate tracker and policy                        | Usually integrated                                         |
| Pull requests and reviews        | Git diff and an external approval mechanism        | Integrated discussion, diff, and merge UI                  |
| CI/CD                            | Separate CI                                        | Integrated or plug-in CI                                   |
| Artifacts, releases, registries  | Tags and external storage or registries            | Product-specific support, which depends on the edition     |
| Documentation and search         | Git text, local commands, an optional generated UI | Product indexing and wiki features                         |
| Identity, notifications, audit   | Compose services and define their boundaries       | Integrated accounts and events, which depend on the plan   |
| Maintenance                      | A small Git server, more integration work          | One larger application, its dependencies, and its upgrades |

Gitolite suits a team that keeps the repository model native and accepts ownership of the integrations. A forge suits a team that needs web review, inline comments, status aggregation, discoverability, organization policies, and ready-made APIs. A small Git server does not remove the need for these capabilities when users require them.

## REST and gRPC

Git commands already do the repository operations: `clone`, `fetch`, `push`, `ls-remote`, `show`, `diff`, `log`, and `for-each-ref`. Gitolite administers access through its own Git-backed configuration and commands. The Git protocol is enough for ordinary developer and agent use. A CLI wrapper can expose selected operations that span several services through a stable interface.

A REST API serves remote metadata queries, ticket creation, check results, JSON for dashboards, event-driven processes, and delegated authorization. A dedicated Git API adds nothing when Git does the operation. Use the API of each service for the metadata that the service owns.

gRPC serves typed service-to-service calls, efficient streams, and generated clients where a system needs such boundaries. It adds schemas, endpoints, deployment, and authorization work. Git hosting alone does not create that need. Evaluate gRPC only for a separate service with real RPC requirements.

## Sources

- [Gitolite reference](./gitolite.md)
- [cgit](./cgit.md)
- [Gitolite documentation](https://gitolite.com/gitolite/)
- [Git documentation](https://git-scm.com/docs)
- [GitLab documentation](https://docs.gitlab.com/)
- [Gitea documentation](https://docs.gitea.com/)
