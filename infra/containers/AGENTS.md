---
digest-of: infra/containers
last-synced: 2026-12-18
token-estimate: 160
---

# AGENTS

## Scope

Container and devcontainer notes about Docker, Podman, and the cleanup and troubleshooting of both.

## Key Points

- Docker: core Docker usage, with Dockerfile, secrets, MongoDB and Portainer notes.
- Podman: the Podman-first devcontainer workflow, with the Docker-compatible socket and the `devcontainer` CLI.
- Troubleshooting: Docker and devcontainer cleanup.
- Kubernetes and container orchestration live in the sibling domain `infra/kubernetes/`. Put no orchestration material here.
- MicroVM isolation (libkrun and `crun --krun`) lives in the sibling domain `infra/sandbox-isolation-backends/`.

## Maintenance Notes

- Keep the README aligned with the topics of the notes in this folder.
- This digest covers only the Markdown guidance files in the folder.
