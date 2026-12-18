# Concourse CI

Concourse is an open-source, self-hostable CI system with declarative YAML pipelines and separately managed workers. It models external inputs and outputs as resources. A job holds task steps and resource operations. A team inspects builds and pipelines in the web UI, or drives them with the `fly` CLI.

## Architecture

- The web node, the ATC, controls pipelines, schedules builds, serves the UI and the API, and coordinates the workers.
- PostgreSQL stores the state of the control plane. Use a supported PostgreSQL version, with connection security, backups, and enough capacity.
- Workers run tasks and resource containers on a supported Concourse runtime. Their disks hold temporary volumes and caches. The identity that enrolls and administers a worker differs from the identity of a job.
- Resources discover versions and transfer data. The Git resource tracks standard Git remotes, SSH remotes included. A custom resource or task can push results to an issue tracker or another service.

A pipeline gets an immutable Git version, runs a lint and test task and a build task, and then puts an artifact. Hooks or separate notification jobs handle failure explicitly.

The `fly` command surface looks like this. The target name `company` is illustrative.

```sh
fly -t company set-pipeline -p project -c pipeline.yml
fly -t company pipelines
fly -t company builds
fly -t company watch -j project/check
```

A pipeline configuration needs resource and task schemas that match, and the credentials they name.

## Benefits

- It is independent of any Git forge and fits a Git-native workflow.
- Pipeline configuration is code, with explicit data dependencies and a visible graph of jobs and builds.
- The web UI shows status, run history, logs, and queued and active builds. It is not a project management UI or a release UI.
- The CLI and the API serve humans and agents, with teams and permissions.
- Workers can be distributed, or tagged for differences in resources and capabilities.
- A credential manager resolves secrets at run time. Vault support is documented.

## Costs and maintenance

- Deploy the control plane, a supported database, workers, TLS, network connectivity, identities, and upgrades. Back up the database and test its restore.
- Resource types and pipeline composition take time to learn. Checkout, task images, artifacts, and notifications are all explicit.
- Workers need a supported runtime and enough CPU, memory, and disk. Monitor orphaned or stalled tasks, volumes, garbage collection, enrollment, and draining.
- An upgrade needs the release notes, compatibility checks, a staged trial, and PostgreSQL management.
- Concourse has no turnkey approval workflow for pull requests or issues. Build and maintain a narrow adapter to the tracker and to the Git gate.
- A generic serverless container platform is not a Concourse worker host by default. Evaluate the runtime privileges, the networking, the job duration, the disk, and enrollment support.

## Topology and scaling

A practical starting hypothesis is a small shared control-plane host, managed PostgreSQL, and one or more inexpensive persistent dedicated workers. Isolate worker workloads from trusted applications. Add worker tags or capacity when the metrics justify it. A heavy task can submit an external managed build, poll for its result, and collect a verified output. [CI execution models](./ci-execution-models.md) compares these options.

## Acceptance tests

Prove each of these behaviors:

- an SSH checkout from an independent Git service
- a build of an exact version, with deterministic tests
- worker recovery
- artifact upload and download
- notification mapping
- runtime secret integration and failure behavior
- visibility in the UI and the CLI
- database recovery
- untrusted code that cannot obtain publishing credentials

## Sources

- [Concourse install](https://concourse-ci.org/docs/install/) (consulted 2026-12-17)
- [Concourse docs](https://concourse-ci.org/)
- [Credential management](https://concourse-ci.org/creds/) (consulted 2026-12-17)
- [Concourse repository and licensing](https://github.com/concourse/concourse)
