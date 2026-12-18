# Company technology stacks are a top-level category, and one page describes the top-level folders

## Context and Problem Statement

The library organizes knowledge by subject. A company runs a composition of many subjects, such as hosting, review, CI, identity, and storage. That composition has no subject home. The root `AGENTS.md` also fixed the top-level folders as eight named buckets, and two gate filters repeated that list. A new top-level folder needed edits in three places, and a missed filter left it unjudged with no failure.

## Considered Options

- `a top-level company-tech-stack/ category, the filesystem as the folder list, and one page that describes each folder` — chosen.
- `stacks inside workflows/ or infra/` — rejected: a stack composes every subject, so one subject folder is the wrong owner.
- `keep the fixed bucket list and add a ninth entry` — rejected: each later folder repeats the same edits, and a missed filter passes silently.

## Decision Outcome

Chosen option: the first — a stack is its own kind of knowledge, and a folder list belongs to the filesystem.

`company-tech-stack/` holds named, reusable reference stacks. A stack selects technologies and records their status, reasoning, and integration contracts. Each technology keeps its research in the subject folder that owns it, and the stack links there. A stack holds no real company's hosts, accounts, credentials, or configuration.

The filesystem owns which top-level folders exist. The root `README.md` states what belongs in each one, and no other document lists them. A gate filter for a general rule judges every file of its kind and excludes only generated files, so a new folder needs no gate edit.

## Consequences

- Good: a new top-level folder needs one entry in the root `README.md` and no gate change.
- Good: research stays reusable outside any one stack.
- Bad: a gate that judges every markdown file judges content that a narrower filter skipped.
- Bad: the placement of a stack against its subject pages is a review judgment.

## Status

Accepted.
