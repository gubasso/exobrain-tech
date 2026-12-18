# Managed PostgreSQL

Managed PostgreSQL hands parts of database maintenance to a provider: provisioning, patching, backup options, monitoring, and sometimes high availability. The exact contract differs per provider. The consumer still owns schemas, roles, connection security, access, migrations, query performance, recovery tests, and the data lifecycle. [PostgreSQL](./postgresql.md) holds the general reference.

## Requirements of a control plane

An application control plane, such as Concourse or Keycloak, needs these points verified:

- supported PostgreSQL versions and extensions
- database ownership and permissions
- connection pools, connection limits, TLS, network isolation, and latency
- backups, point-in-time recovery, restore, and export
- maintenance windows, failover, and resource constraints

Give each application its own database and a least-privilege role. Administer the service and the credentials of each company independently. Where private connectivity or an authorized tunnel is feasible, keep PostgreSQL off the public internet.

## Candidates

The candidates include the managed PostgreSQL offerings of general providers, Supabase, Neon, AWS RDS, Google Cloud SQL, Azure Database for PostgreSQL, DigitalOcean, and other vendors. Supabase adds application services. Compare it through its PostgreSQL connection model and the requirements of the existing application.

Serverless sleep, transaction poolers, and service roles can be unsuitable for a persistent control plane. Verify direct and session connections, and read the current plan terms. A PostgreSQL label does not prove compatibility.

## Cost and effort

Estimate fixed compute and storage, I/O, connections, backups, outbound traffic, and growth. A small self-hosted database can cost less in billed money. Compare it with the time spent on upgrades, backups, recovery, and availability. Choose the managed service when its operational value justifies its cost.

## Sources

- [PostgreSQL documentation](https://www.postgresql.org/docs/)
- [Supabase database](https://supabase.com/docs/guides/database)
- [Neon documentation](https://neon.com/docs/introduction)
- [Amazon RDS for PostgreSQL](https://docs.aws.amazon.com/AmazonRDS/latest/UserGuide/CHAP_PostgreSQL.html)
- [Google Cloud SQL](https://cloud.google.com/sql/docs/postgres)
