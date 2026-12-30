# A prune cuts the history of the saves

## Context and Problem Statement

The saves of a project only grow, and the automatic save makes many of them. Each save is a commit whose first parent is the save before it, so the id of a save depends on every older one.

## Considered Options

- `cut the history at the newest save that goes, with the file shallow of git` — chosen.
- `write each kept save again without the old ones` — rejected: each id changes, so a noted id finds nothing.
- `one ref for each save, with no history between them` — rejected: the form of the saves changes, and the list needs an order of its own.
- `delete the whole parallel repository` — rejected as the only way: it takes the newest save too. Only a gone project goes this way.

## Decision Outcome

Chosen option: `cut the history at the newest save that goes, with the file shallow of git` — git then reads that commit as one with no parent, so the ids stay, and `git gc` deletes what only the old saves name. In a trial, nine saves with 26 MB became four saves with 48 KB, and the oldest one gave back a file, a stash entry, a branch, and a tag.

- Only the oldest saves in a row can go.
- `create` saves an unchanged state again after one day, so no old save alone holds the work of today.
- The user owns the policy and the schedule. The program deletes nothing by itself.

Enforced by `git-save:same-state-is-saved-once`, `save-prune:only-old-saves-go`, `save-prune:the-disk-space-is-free`, and `save-prune:a-yes-comes-first`.

## Consequences

- Good: each id that a user noted stays valid until its save goes.
- Good: a prune that stops leaves each kept save complete.
- Bad: one save in the middle cannot go alone, also where it holds a file by mistake.
- Bad: `create` waits while git deletes the objects. In a trial with 30,000 files and 135 MB, that took 0.6 seconds.

## Status

Accepted
