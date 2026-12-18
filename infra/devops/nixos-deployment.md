# NixOS deployment models

NixOS expresses system configuration, service definitions, and packages as modules with pinned inputs. A system generation lets an operator switch between available configurations. A system rollback does not revert external state or database migrations.

## Deployment approaches

| Approach               | Fits when                                                                    | Added responsibility                                                                  |
| ---------------------- | ---------------------------------------------------------------------------- | ------------------------------------------------------------------------------------- |
| Native `nixos-rebuild` | One host or small targeted changes, under direct operator control            | Coordinate hosts, secrets, ordering, reachability, and checks                         |
| deploy-rs              | Remote profiles defined in a flake, with coordinated activation and rollback | Maintain the deploy configuration, supported activation, and connectivity tests       |
| Colmena                | Fleet deployment across a group of NixOS nodes                               | Maintain the hive and node inventory, tags, scope, secrets, and concurrency           |
| Kubernetes             | Dynamic application reconciliation, scheduling, and rollout across nodes     | Operate or buy the control plane, networking, storage, registry, and runtime policies |

These mechanisms can coexist. Native NixOS stays the system declaration when another tool activates it. deploy-rs and Colmena are optional deployment aids, with overlapping but different scopes. Choose the smallest tool for the fleet size and the operation. Verify the exact commands and the rollback semantics for the pinned versions.

## Gaps in host activation

Host deployment alone provides none of these:

- a complete scheduler and runtime rescheduling
- horizontal autoscaling and service discovery
- a health strategy for rolling application deployment
- distributed state management and load balancing
- application-aware migrations and automatic failover

Native services can compose some of these features, at the cost of more operational design. Evaluate [Kubernetes](../kubernetes/README.md) and simpler options against the actual workload requirements.

## Safety and operations

Review the declarative configuration, and pin the versions. Keep a path for remote access, a console recovery path, and a health check after activation. A host generation rollback is not a data restore. Stage changes across independent failure domains. Protect provisioning credentials and decryption keys. [Agent-assisted infrastructure operations](../../programming/agent-integration/infrastructure-operations.md) covers the agent side.

## Sources

- [NixOS manual](https://nixos.org/manual/nixos/stable/)
- [NixOS modules](../../languages/nix/04-nixos-and-modules.md)
- [deploy-rs](https://github.com/serokell/deploy-rs)
- [Colmena](https://github.com/zhaofengli/colmena)
