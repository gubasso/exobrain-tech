# CI execution models

A CI scheduler and a job runtime are separate responsibilities. Select the execution capacity from the workload profile, the isolation needs, the cost, and the support of the scheduler.

## Execution alternatives

| Model                                          | Strength                                                                   | Cost and challenge                                                                              |
| ---------------------------------------------- | -------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------- |
| Permanent inexpensive workers                  | Predictable baseline, quick job pickup, persistent cache, simple lifecycle | Idle capacity is billed, and the hosts need patches and monitoring                              |
| Elastic self-managed workers                   | Less idle capacity, flexible scaling                                       | Enrollment, autoscaling, safe draining, garbage collection, cold starts, and network complexity |
| Heavy jobs delegated to managed build services | Compute billed on demand, expensive jobs scaled apart                      | API integration, provider limits, queues, artifacts, trusted credentials, result verification   |
| Fully managed CI                               | Less control-plane operation                                               | SaaS accounts, execution limits, network access, billing terms, integration with arbitrary Git  |
| Self-managed application on a shared VPS       | Low initial control-plane cost                                             | A shared failure domain and resource contention                                                 |

A Concourse worker needs a supported execution backend, a network path to the control plane, enough local storage, and lifecycle handling. A container service that bills per execution is not a suitable worker host by default. Prefer permanent workers when their simplicity and utilization outweigh the management overhead.

For managed builds, consider AWS CodeBuild, Google Cloud Build, the Azure build services, or another build service with an API or a CLI. The service needs suitable permissions and independent source ingestion. A build receives a source snapshot, an immutable artifact, or an authorized Git checkout, and returns a status and a digest. Verify direct Gitolite connectivity, managed cache support, and private networking for each provider. An API that supports one forge does not prove support for arbitrary private Git.

## Cost model

Build the monthly cost model from these inputs:

- the fixed control plane and the database
- permanent worker hours
- on-demand build minutes
- storage and request counts
- outbound traffic
- operator time

Measure the actual queue wait, build runtime, cache hit rate, and worker saturation. Compare the total cost of one more worker with the cost of outsourcing the marginal work. Enforce timeouts and concurrency caps.

## Operational pattern

The CI orchestrator sends immutable inputs to the API of the heavy build under a narrow service identity. It stores the remote job ID, and it verifies the resulting digest and the terminal result. An interrupted CI job can query and cancel the external build. Verify that no leaked job keeps accruing charges. Keep untrusted candidate checks apart from release and deployment capabilities.

## Sources

- [Concourse](./concourse.md)
- [AWS CodeBuild](https://docs.aws.amazon.com/codebuild/)
- [Google Cloud Build](https://cloud.google.com/build/docs)
- [Azure Pipelines](https://learn.microsoft.com/azure/devops/pipelines/)
