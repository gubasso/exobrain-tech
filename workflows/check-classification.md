# Check classification

A project can run the same checks through local Git hooks and through CI. Define each check once, as a command or a task. Classify it on three independent axes.

| Axis               | Cardinality            | Values                                                     |
| ------------------ | ---------------------- | ---------------------------------------------------------- |
| Execution location | One or both            | local, ci                                                  |
| Effort             | Exactly one            | cheap, expensive                                           |
| Semantic kind      | At least one, explicit | unit, integration, e2e, lint, format, type-check, security |

A cheap check is fast enough for routine feedback within the actual budget of the project. An expensive check is slow, computationally heavy, dependent on the network, or otherwise a burden in that routine loop. The kind does not set the cost: a small unit test is cheap, and a huge unit suite is expensive.

## Example classification

| Check                                         | Location            | Effort    | Kind        |
| --------------------------------------------- | ------------------- | --------- | ----------- |
| Format check                                  | local, ci           | cheap     | format      |
| Fast unit tests                               | local, ci           | cheap     | unit        |
| Integration tests against an external service | ci                  | expensive | integration |
| End-to-end suite                              | ci                  | expensive | e2e         |
| Vulnerability database scan                   | ci, local on demand | expensive | security    |

## Implementation

Hook stages compatible with prek and pre-commit control local invocation: pre-commit for fast checks, and pre-push or manual for the others. Automatic activation is separate from the definition of a check. CI runs the selected checks in a pinned environment. CI stays a trusted enforcement point for protected ref landing. An untrusted candidate cannot change the mandatory policy that authorizes it.

The taxonomy is semantic. The prek configuration schema does not implement an arbitrary three-axis label system. Express the classification in metadata that the project owns, in hook IDs, in tasks, or in stage selection. Use the simplest form that meets the workflow, and add no parallel framework without a need. [Project quality gates](../programming/project-bootstrap/04-quality-gates.md) own dependency ownership and hook execution.

## Sources

- [prek](https://prek.j178.dev/)
- [pre-commit](https://pre-commit.com/)
