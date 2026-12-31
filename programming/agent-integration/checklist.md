# Checklist

Walk this before shipping. Each section names the chapter that owns its rules, and restates none of them. An item that fails sends you to the owner, not to this page.

## Governance

- [ ] The root instruction file is hand-authored rules and routing, and it points rather than restates.
- [ ] A rule that binds one subtree lives in that subtree's file, reached by a plain pointer.
- [ ] A per-directory digest is generated, carries frontmatter, and states no rule of its own.
- [ ] The file is short enough to be read rather than skimmed.

Owner: [Instruction files](./instruction-files.md)

## Playbook

- [ ] The directory name and the frontmatter `name` match, and `name` and `description` are present.
- [ ] No frontmatter field the target runtime rejects, and no angle bracket anywhere in it.
- [ ] The description states what the skill produces, the phrasings a person types, and the boundary against a near sibling.
- [ ] Every paragraph of the body survives the deletion test.
- [ ] Every reference pointer carries the condition for reading it, and the package is one level deep.
- [ ] Every deterministic routine past a trivial one-liner is a script, and judgment stayed prose.
- [ ] Each script runs without a terminal, bounds its output, and returns a distinct exit code.
- [ ] Every tool dependency is declared, checked, and fails legibly.

Owner: [Skills](./skills.md)

## Skill format and size

- [ ] The package holds `SKILL.md` and `references/` alone, and what skills share is copied in from one source.
- [ ] `SKILL.md` links every reference directly, each link with its condition, and no reference links another.
- [ ] The sections run pre-flight, general rules, gate, tasks, post-flight, after one opening paragraph.
- [ ] Each instruction is one imperative action with its exact command, and no word is in capitals for emphasis.
- [ ] Every size is counted in characters: a body within 12,000, a reference within 32,000, and a reference over 8,000 opening with its sections.

Owners: [Skill format](./skill-format.md) and [Skill size budget](./skill-size-budget.md)

## Setup skill

- [ ] The pre-flight stops on what no task can change, and observes the rest for the gate.
- [ ] The gate reads the tool's classification, proposes the tasks, and waits for the operator.
- [ ] The skill provisions its own tool, and the repository records how, a host install included.
- [ ] Every deterministic step is a verb of the tool, and the skill reads its machine output.
- [ ] A migration archives the predecessor first, snapshots what no history holds, and keeps a registry.
- [ ] The skill starts, integrates, and prunes no branch, and lands no rule that only shapes the workflow.

Owners: [Setup skill skeleton](./setup-skill-skeleton.md), [What the CLI owes a setup skill](./what-the-cli-owes-a-setup-skill.md), and [Migrating from an archive](./migrating-from-an-archive.md)

## Safety

- [ ] Fetched and reader-supplied content is handled as data, at the point the skill reads it.
- [ ] The skill asks for the smallest tool set the task needs.
- [ ] Model output is validated before a shell, a path, or a parser consumes it.
- [ ] A destructive step shows its plan, waits, and requires an explicit target.
- [ ] No secret appears in a prompt, a log, an example, a fixture, or an error.
- [ ] The description says whether the skill contacts the network.

Owner: [Skill security](./skill-security.md)

## Credentials

- [ ] The agent holds no credential, and a program on the host holds each one on loopback.
- [ ] One-off work that needs the operator goes through a request that the operator runs.
- [ ] No credential form relies on a mask that cannot carry it: Basic auth, ssh, and gpg go through a gateway or a host program.
- [ ] No container or microVM is counted as a credential boundary.
- [ ] Each upstream has its own gateway port, and the gateway builds the credential header itself.
- [ ] The allow list matches method and path, refuses what the forge refuses too, and carries a reason and a source per entry.
- [ ] A refusal answers 403 with a body that names the route, the refusing party, and the documentation.
- [ ] The gateway runs with no admin API and no access log.
- [ ] The client settings of the gateway live only in agent sessions.
- [ ] A storage gateway encrypts on the host, and its key has an off-machine backup before the first copy.
- [ ] The forge protects the trunk against a separate bot identity for the agent.
- [ ] Every terminal remote-control socket is denied to the sandbox, with one host wrapper as the route.
- [ ] Every code runner on loopback carries its own authentication or listens on a denied Unix socket.

Owner: [Credential gateways](./credential-gateways.md)

## Git safeguard

- [ ] The instruction file says to commit before a discard.
- [ ] In a session of the agent, `exobrain git-save config` and `exobrain git-save run --dry-run -- reset --hard` prove the automatic save.
- [ ] The rules of the agent against git commands follow the recommendation, and the user approved each change.
- [ ] No program uses saves that another program or user can change.
- [ ] Git runs inside the jail in a project that a jailed agent can write.

Owner: [A git safeguard](./git-safeguard.md)

## Distribution

- [ ] One authored package, materialized into each root, with one owner per installed name.
- [ ] The name of each shipped skill starts with the name of its tool or an alias, then a hyphen.
- [ ] The installer writes only what it declared and removes only what it wrote.
- [ ] A file the record does not claim stays, whoever wrote it.
- [ ] Each file is written whole, and the record is written last.
- [ ] A tool's own skills land in the scope where the tool is installed: a dev dependency in the project, committed, and a host tool at the host scope.
- [ ] The caller names the scope, and the tool reports a skill that both scopes hold.
- [ ] The record holds the version, and no landed skill carries a stamp.

Owners: [Skill distribution](./skill-distribution.md) and [Skills follow the install scope](./skills-follow-the-install-scope.md)

## Durable knowledge

- [ ] Project artifacts and tool references are distinguishable, and only the first kind lands.
- [ ] One always-loaded line names the entry point, and nothing embeds the corpus.
- [ ] The index carries a stable id, a summary, the aliases, and the kind for each topic.
- [ ] A reader returns one exact topic by id.
- [ ] The references a tool serves are the ones the running version was built with.

Owner: [Documentation and discovery](./documentation-and-discovery.md)

## Landing

- [ ] Acquisition belongs to the project's manager, and landing installs, fetches, and decodes nothing.
- [ ] The candidate is computed from the executable's own sources, the resolved configuration, and the observed capabilities, and from nothing else.
- [ ] Production reads no staged byte. Deleting every staged artifact but the receipt changes nothing a landing writes.
- [ ] Every path and collision is validated before the first write.
- [ ] An unattributed whole file is refused rather than overwritten.
- [ ] A generated file the candidate stops producing is deleted only where its bytes match the receipt, and the preview and the stage name it first. Every other such destination is dropped and stays on disk.
- [ ] The central receipt is written last.
- [ ] The failure text promises a whole-file boundary and no transaction, names the paths observed completed, and says rerun is supported.
- [ ] Cleanup is its own command, identifies the stage by its receipt, and refuses a symlink, a filesystem or home root, the project root, and any ancestor of it.
- [ ] Every invocation carries a gate class, a test fails on one without a class, and the gate follows the table of the gate chapter.

Owners: [Candidate artifacts and receipts](./candidate-artifacts-and-receipts.md), [Disposable staging and direct landing](./disposable-staging-and-direct-landing.md), [Versions and migration](./operator-selected-versions-and-agent-guided-migration.md), and [A version gate on every command](./a-version-gate-on-every-command.md)

## Repository

- [ ] The tool's own repository pins its previous release, and that release manages its landing.
- [ ] The binary built from the tree runs only under test, and no payload source is a landing destination.

Owner: [A tool repository runs its previous release](./a-tool-repository-runs-its-previous-release.md)

## Routing and checks

- [ ] One router skill drives the sequence, links the rules, and restates none of them.
- [ ] Every mechanical gate decides a fact, and every opinion is escalated.
- [ ] Every check states what it holds, and no proxy stands in for the property it resembles.
- [ ] A declared build target is proved by invoking its compiler.

Owner: [Router and gates](./router-and-gates.md)

## Evidence

- [ ] The user read the skill, uses it, and corrects it from daily use.

Evaluations are optional. Walk these items only where the project keeps a suite, because the skill does harm when it fails and daily use does not show it.

- [ ] Trigger fixtures cover positive, negative, and near-miss prompts.
- [ ] A behavior fixture states the expected artifacts and the deterministic assertions.
- [ ] Adversarial fixtures cover the threats the skill plausibly faces.
- [ ] A nondeterministic suite runs at least ten trials and records the rate.
- [ ] The recorded result names the runtime, the model, the date, and the trial count.
- [ ] A rewrite is compared against the result from before it.

Owner: [Evaluations](./evaluations.md)
