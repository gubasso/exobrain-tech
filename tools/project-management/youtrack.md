# YouTrack

YouTrack is an issue tracker with projects, custom fields, workflows, agile boards, and notifications. One organization holds several projects, with access separated by role and by project. Companies that require complete separation use distinct accounts or instances, each with its own administrators.

## Editions and alternatives

YouTrack Cloud is the managed edition, and YouTrack Server is the self-hosted one. Before adoption, read the licensing tiers, the rules for active users, the storage limits, the support terms, and the subscription terms.

The alternatives are Git forge issues, Jira, Linear, and other self-hosted trackers. Forge issues fit a team that is tied to that forge. Jira and Linear have broader managed ecosystems. Compare these properties:

- project isolation and permissions
- workflow rules and custom fields
- API completeness and event notifications
- authentication federation
- export and migration

A central tracker does not host Git.

## Agent and CLI access

The REST API lists and creates issues, changes fields, adds comments, and runs other project operations. A small CLI, similar in spirit to `gh` or `glab`, can expose `issue list`, `issue view`, `issue create`, `issue comment`, `issue update`, and authorized state transitions. This command surface is a proposal. JetBrains ships no official CLI with this exact surface.

Use documented JSON responses and explicit error handling. The trusted [credential gateway](../../programming/agent-integration/credential-gateways.md) holds the token, scoped to the issues and projects of the command.

These API operations illustrate the shape. Resolve the current entity IDs, field types, and permissions from the Developer Portal.

- `GET /api/issues?query=...` lists issues with the selected fields.
- `POST /api/issues` creates an issue from a project ID and a summary.
- `POST /api/issues/{issueID}/comments` adds a comment.
- `POST /api/issues/{issueID}` updates supported attributes and custom fields with typed values.

Request explicit response fields, and use pagination. Make the application logic idempotent, and key each record on the stable issue ID. Give each command a service account whose permissions match the command.

## Git integration

The first option is the documented Generic VCS integration. It maps a YouTrack project to a repository URL. It attaches commit references by hand, or through an API call. It does not clone or poll a Gitolite server. For automatic events, test the Generic VCS API and call it from Gitolite or CI. The VCS server must reach YouTrack for these inbound calls.

The second option is a Gitolite hook or a CI task that calls the YouTrack API. The call carries the repository identity, the commit SHA, the ticket ID, and links. This works at the protocol level with no forge, when the integration implements authorization and durable event delivery. An API failure is explicit, and an approval check fails closed. Status notifications retry safely, and an older build never overwrites newer evidence.

## Approval in the ticket

YouTrack can hold the authoritative reviewer approval: the reviewer role, the decision, the approved SHA, and the check state. Controlled fields and workflow logic keep that record. The Git server enforces the landing policy, and a ticket status such as Approved is not enough on its own. [Git-native review](../../workflows/git-native-review.md) states the full contract.

## Sources

- [YouTrack REST API](https://www.jetbrains.com/help/youtrack/devportal/youtrack-rest-api.html) (consulted 2026-12-17)
- [YouTrack documentation](https://www.jetbrains.com/help/youtrack/)
- [YouTrack licensing and subscription terms](https://www.jetbrains.com/youtrack/buy/) (consulted 2026-12-17)
- [Generic VCS integration](https://www.jetbrains.com/help/youtrack/cloud/integrate-project-with-generic-vcs.html) (consulted 2026-12-17)
- [Credential gateways](../../programming/agent-integration/credential-gateways.md)
