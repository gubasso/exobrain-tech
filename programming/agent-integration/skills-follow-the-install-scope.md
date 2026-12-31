# Skills Follow the Install Scope

A tool often ships agent skills that teach an agent how to run it. A project pins the tool as a dev dependency, or a host installs it for every project. This chapter states where the skills live in each case, so that each skill describes the version that runs beside it.

## The rule

A tool lands its own skills in the scope where the tool is installed:

- A dev dependency lands them in the project, at the version that the project pins.
- A host tool lands them at the host scope, at the version that the host runs.

The caller names the scope. The tool never guesses it, because a binary on the `PATH` does not show who installed it. A guess can write into a place that the caller did not name.

One skill name has one owner. When both scopes hold it, the tool reports the conflict.

## What a host copy of a pinned tool breaks

One copy of a skill under the home serves every project on the host. For a tool that each project pins, projects move their pins at different times, so the projects run several versions while the host copy describes one. An agent that reads the host copy then follows instructions for a tool that the project does not run.

No project owns that copy. No landing verb of a project moves it, and no review of a project sees it change. A landing in the project gives each skill an owner that moves with the pin.

## A dev dependency lands in the project

A tool that a project pins lands its own skills in that project. It writes them at project scope, under every root that a supported agent scans for project skills. The roots are vendor facts, so this chapter names none of them. Each runtime adapter, linked from [Skill distribution](./skill-distribution.md#the-adapters), dates its own roots.

Prisma ships its skills inside the packages that a project installs, "so they always describe the version in use". Its sync writes one copy into each agent root of the project. The GitHub CLI installs a skill at project scope by default, and so does the Vercel `skills` installer.

The call names each skill to land. A project then commits only the skills that its work needs.

## A host tool lands at the host scope

A tool that only the host installs has no pin in a project. Every project on the host runs the one version of the host, so one copy under the home describes that version everywhere. The tool lands every skill that it carries, under each root that a supported agent scans for the skills of a person.

The Atlassian TWG CLI works this way: it writes its skills under the home, and Claude Code gets a copy in its own root there. [Skill format research](./skill-format-research.md#installing-a-skill-package) quotes its documentation.

The record sits with the other state of the tool, in its XDG state folder, and not beside the skills. The package manager of the host moves the binary, so a landing after each upgrade is part of the upgrade. Until then, the record names an older version than the binary.

## What keeps the installed skills current

| Kind of program           | Where its skills are   | What keeps them current                                         |
| ------------------------- | ---------------------- | --------------------------------------------------------------- |
| With a background service | the home folder        | the service, at its start                                       |
| Without a service         | the home folder        | the install command after an update, by the user or by a deploy |
| Pinned by a project       | the project, committed | the upgrade command, in the same change as the new version      |

No program gets a service only for its skills. A service or a command changes only unedited files that the user installed before.

## Land copies, not links

The skills land as plain copies of the package bytes. A link fails where a root does not follow it. A relative link into a dependency folder also fails on a fresh clone, until an install runs again. [Skill distribution](./skill-distribution.md#one-source-many-agents) compares copies and links for every installer.

Prisma's sync reads and writes each file of a skill tree, and it writes a link in the source tree out as file content. antfu's `skills-npm` keeps links, and its own change notes say that the committed links are broken on a fresh clone until the first install.

## Commit the project skills

The project commits the skills that land in it, and their record. A clone and every worktree then carry them. A reviewer sees them change in the same change that moves the pin.

Prisma's documentation says that the copies "are ordinary files that git tracks". Its sync code removes the ignore file that older versions of its CLI wrote into each copy. Next.js asks a project to commit the block that it manages in `AGENTS.md`, because its dev server writes the block again when a change drops it.

## The record holds the version

The landing record holds the version of the tool that wrote the skills. It lists each skill file with its digest, as it lists any other landed file. The skill files carry no version stamp. [Candidate artifacts and receipts](./candidate-artifacts-and-receipts.md#provenance-lives-in-the-receipt) gives the reason: the receipt owns provenance, and a second copy inside a file goes stale.

The record then answers three questions for the skills, as it does for every landed file:

- Drift: a skill file whose digest differs from the record is an edited file.
- Retirement: a skill file that the release no longer ships is retired, and deleted, where its digest matches the record. An edited one stays, and its entry stays in the record.
- The upgrade prompt: a record older than the binary names the verb that moves the landing.

The entry of an edited file stays for the sake of the next landing. A skill folder is checked whole, as [A folder the record does not attribute](#a-folder-the-record-does-not-attribute) says. Without the entry, the file is one that no record lists, and every later landing stops at it. When its owner deletes the file, the next landing drops the entry.

The Agent Skills specification defines no top-level `version` field. Its example puts a version under `metadata`, a free map for properties that a client defines. A tool that lands skills leaves that key out, because the record already holds the version.

The Vercel installer records a computed hash for each project skill in a committed lock file. It compares that hash with the files on disk.

## The verbs that write a skill

A tool that lands other files into a project lands its skills with them: `init` lands both, and `upgrade` moves both. A skill then changes only in a change that also moves the rest of the tool's files, at the same version.

A tool that lands only skills has one verb that lands and moves them, and one that removes them. Both take the scope as an argument, for example `<tool> skill install --scope project <name>` and `<tool> skill uninstall --scope host`. The verbs that print a skill stay read-only.

`exobrain` is such a tool. It lands its skills with `exobrain skill install --scope host`, or with `exobrain skill install --scope project <name>` in a project that pins it.

## A folder the record does not attribute

A landing never replaces a skill folder that the record does not attribute. The rule holds whatever the bytes are, and whatever flag asks for a replacement. A person can write a skill with the same name, and the tool cannot tell that work from its own.

The check covers the whole package folder. A folder that holds a file the record does not list counts as unattributed, even when the record lists every other file in it. [Candidate artifacts and receipts](./candidate-artifacts-and-receipts.md#missing-provenance-reduces-certainty) states the general rule for a collision.

Prisma's sync refuses a folder that is not its own copy, and never replaces it. The `skills-npm` change never replaces a real directory or a link that it did not make.

## A stopped landing

A landing that stops half way must not block the next one. Its record is not written yet, so its own files look like the work of a person. The tool therefore writes a pending file before the first change, with the digest of each file that it is about to write. A digest in the pending file counts as the tool's own. The record is still written last, and the pending file goes after it.

## Before the first landing

A project with no landing has no project copy of the skills. The binary then serves its own skills, file by file, through a read-only verb, for example `<tool> skill show <name> --file <path>`. An agent reads the setup skill at the version on the `PATH`, and no file lands. [Setup skill skeleton](./setup-skill-skeleton.md) describes that skill.

## Moving a pinned tool off the host scope

A tool that each project pins can still have copies of its skills under the home. The move off the host scope runs as one batch, in this order:

1. Release the version of the tool that lands its skills at project scope.
2. Move every project that uses the tool to that release, through `upgrade`.
3. Remove the host copies through the tool's own uninstall.

The uninstall removes only what its host record vouches for, and it keeps an edited file. [Skill distribution](./skill-distribution.md#what-an-installer-owes) states that obligation.

The runtimes resolve a shared name in different ways, so a copy left behind is never harmless. Claude Code lets the personal copy win over the project copy. Codex does not merge two skills with one name, and both can appear in its skill selectors.

A doctor probe of the tool names each host `SKILL.md` of the tool that remains. A folder that keeps only notes is not a copy, because no runtime loads it as a skill.

The move is complete only when no host `SKILL.md` of the tool remains. The uninstall keeps a file that was edited or that its record does not list. For each such file, the operator reads it, saves what is personal elsewhere, and removes or renames the skill folder by hand.

Then each agent reloads its skills, because a running session can keep the old listing. Claude Code watches its skill folders, but content that it already loaded stays with the session. Codex documents a restart when an update does not appear.

## One name, one owner

One skill name has one owner: the landing of the scope where the tool is installed. [Skill distribution](./skill-distribution.md#one-name-one-owner) gives the reason. Two scopes that hold one name leave the answer to the precedence of the runtime. Where the host copy wins, the project reads the skill of a version that it does not run.

A landing therefore looks at the other scope and warns about each skill that it finds there. It removes nothing there, because the caller named one scope.

## See also

- [A version gate on every command](./a-version-gate-on-every-command.md): how each command compares the record with the binary.
- [A tool repository runs its previous release](./a-tool-repository-runs-its-previous-release.md): the tool's own repository as a consumer of these rules.
- [Candidate artifacts and receipts](./candidate-artifacts-and-receipts.md): the record that lists each skill file.

## Sources

- Prisma, the skills command: skills ship in the installed packages, sync writes one copy per agent root, git tracks the copies, a folder that sync does not own is refused. Read 2026-11-13 at <https://www.prisma.io/docs/cli/skills>.
- Prisma, the sync code: it copies file by file, refuses a target that is not its copy, and removes the `*` ignore file that older versions wrote. Read 2026-11-13 at <https://github.com/prisma/prisma-cli/blob/main/packages/cli/src/lib/skills/sync.ts>.
- GitHub CLI, `gh skill install`: `--scope` defaults to `project`, and `--pin` names a tag or a commit. Read 2026-11-13 at <https://cli.github.com/manual/gh_skill_install>.
- Vercel `skills`: project scope by default, and a `skills-lock.json` that records a `computedHash` for each project skill. Read 2026-11-13 at <https://github.com/vercel-labs/skills>.
- antfu `skills-npm`, the change to committed relative links with a lock file: the links stay links and are broken on a fresh clone until the first install. Read 2026-11-13 at <https://github.com/antfu/skills-npm/pull/45>.
- Next.js, agent support: version-matched documentation inside the package, and a managed `AGENTS.md` block to commit. Read 2026-11-13 at <https://nextjs.org/docs/app/guides/ai-agents>.
- Agent Skills specification: the frontmatter fields, with no top-level `version`. Read 2026-11-13 at <https://agentskills.io/specification>.
- Claude Code, skills: "Enterprise over personal, and personal over project", and the watch on skill folders. Read 2026-11-13 at <https://code.claude.com/docs/en/skills>.
- Codex, skills: two skills with one name are not merged, and "both can appear in skill selectors". Read 2026-11-13 at <https://learn.chatgpt.com/docs/build-skills>.
