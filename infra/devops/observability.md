# Observability and incident notifications

Metrics, logs, traces, audit, and uptime monitoring serve complementary purposes. Choose the smallest stack that supports meaningful alerts, investigation, and retention. A managed telemetry backend removes the operation of the storage and query stack.

Grafana Cloud, with Grafana Alloy as the agent and collector, is a managed approach. A self-managed stack in the style of Prometheus, Grafana, and Loki gives more control. It costs the maintenance of storage, scraping, retention, availability, and upgrades. Compare the ingestion and cardinality limits, retention, identity, data location, and export options. [Server monitoring](../server-vps/monitoring.md) holds the notes for a single server.

## What to monitor

- host CPU, memory, and disk
- network reachability
- database capacity and backups
- CI queue and worker health
- service error rates and secret access failures
- release and deployment health
- external uptime

Keep each alert actionable, grouped, and routed to an owner. Test each alert route when a dependency fails. Monitor from a vantage point independent of the primary host. YouTrack can receive incidents and CI ticket updates through an authorized integration. Emergency alerts reach their owners without the incident tracker.

## Audit and correlation

Where relevant, record these fields:

- the timestamp and the identity of the actor or service
- the company, the repository, and the issue
- the candidate SHA, the build ID, and the version
- the deployment target, the operation, and the outcome

Keep sensitive values out of logs. OpenBao audits its API requests through configured audit devices. Git, the tracker, CI, the providers, and the identity services each own their own events. Set deliberate retention and access policies. Retention-locked storage protects copies, within the actual semantics of the provider and the permissions of its administrators. A failure to deliver audit records is itself an operational signal.

## Sources

- [Grafana Alloy](https://grafana.com/docs/alloy/latest/)
- [Grafana Cloud](https://grafana.com/docs/grafana-cloud/)
- [OpenBao](../secrets-management/openbao.md)
- [Object storage](../storage/object-storage.md)
