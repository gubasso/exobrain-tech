# Infrastructure cost management

Combine predictable fixed-cost capacity with managed services where they save real operational effort. Keep the billing of each company separate. Attribute costs to project, environment, service, and owner through provider APIs, CLIs, tags, and billing exports.

## Cost categories

- The main server, permanent workers, the network, and the public edge.
- Managed database compute, storage, I/O, retention, and replicas.
- Object bytes, transactions, retrieval, traffic, and backup replication.
- Heavy CI jobs, build minutes, concurrency, and stuck jobs.
- Subscriptions for identity, the ticket tracker, telemetry, backup, and support.
- Operator time for maintenance, incident response, upgrades, and recovery.

## Controls

Compare total costs against the measured workload and against a high-usage scenario. Prefer providers with a reliable API or CLI and predictable resource and traffic terms. A budget notification is not a spending cap. Enforce concurrency limits, job timeouts, quotas, and the spending controls that the provider supports. Review renewal, overage, tax, and currency terms.

Review resources in the [OpenTofu](./opentofu.md) plan, and use a cost estimation tool such as Infracost where it helps. Verify its current price data and its resource coverage. Keep an inventory and budget alerts per company. At a regular interval, find idle services and old artifacts within the retention rules. A change that reduces redundancy needs a recovery and risk review.

## Sources

- [Infracost](https://www.infracost.io/docs/)
- [OpenTofu](./opentofu.md)
- [CI execution models](./ci-execution-models.md)
- [Object storage](../storage/object-storage.md)
