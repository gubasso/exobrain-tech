# Save Prune Specification

<!--TOC-->

- [Purpose](#purpose)
- [Requirements](#requirements)
  - [`save-prune:only-old-saves-go` — Only old saves go](#save-pruneonly-old-saves-go--only-old-saves-go)
    - [Scenario: Both limits count](#scenario-both-limits-count)
  - [`save-prune:the-disk-space-is-free` — The disk space is free after the prune](#save-prunethe-disk-space-is-free--the-disk-space-is-free-after-the-prune)
    - [Scenario: An old save held a large file](#scenario-an-old-save-held-a-large-file)
  - [`save-prune:a-yes-comes-first` — A yes comes first](#save-prunea-yes-comes-first--a-yes-comes-first)
    - [Scenario: A schedule without a terminal](#scenario-a-schedule-without-a-terminal)
  - [`save-prune:a-gone-project-keeps-its-saves` — A gone project keeps its saves](#save-prunea-gone-project-keeps-its-saves--a-gone-project-keeps-its-saves)
    - [Scenario: A disk is not connected](#scenario-a-disk-is-not-connected)
  - [`save-prune:the-policy-has-four-levels` — The policy has four levels](#save-prunethe-policy-has-four-levels--the-policy-has-four-levels)
    - [Scenario: One project keeps less](#scenario-one-project-keeps-less)
  - [`save-prune:a-stopped-prune-loses-nothing` — A stopped prune loses nothing](#save-prunea-stopped-prune-loses-nothing--a-stopped-prune-loses-nothing)
    - [Scenario: git fails in the middle](#scenario-git-fails-in-the-middle)
  - [`save-prune:a-reader-keeps-its-save` — A reader keeps its save](#save-prunea-reader-keeps-its-save--a-reader-keeps-its-save)
    - [Scenario: A prune runs beside a restore](#scenario-a-prune-runs-beside-a-restore)
  - [`save-prune:the-output-names-each-project` — The output names each project](#save-prunethe-output-names-each-project--the-output-names-each-project)
    - [Scenario: One parallel repository is broken](#scenario-one-parallel-repository-is-broken)

<!--TOC-->

## Purpose

These rules govern `exobrain git-save prune`, the command that deletes old saves. The user chooses how old a save gets and how many stay, and starts the command, by hand or from a schedule. [`SPEC-git-save.md`](./SPEC-git-save.md) owns what a save holds, where it lives, and the form of each output and error. [`SPEC-automatic-save.md`](./SPEC-automatic-save.md) owns the user file.

## Requirements

### `save-prune:only-old-saves-go` — Only old saves go

`exobrain git-save prune` MUST delete a save only if it is at least as old as `older_than` and is none of the `keep` newest saves of its project.

The date of the newest save is at most one day behind the time when its state last stood there at a `create`, as `git-save:same-state-is-saved-once` states. The saves that go are always the oldest ones in a row, so a save stays where an older one stays. The age of a save comes from the date of its commit, so after a wrong clock, a save with a date in the future stays, and only `keep` protects one with a date that is too old. Each save that stays keeps its id and gives back each of its parts. At least one save of a project stays as long as its folder exists.

`prune` works on the current project, and with `--all` on each project that has saves. Without `--all`, a call outside a repository is an error.

#### Scenario: Both limits count

- GIVEN a project with five saves, 50, 40, 20, 10, and 0 days old
- WHEN a user runs `prune --yes` with `--older-than 30d --keep 4`, and then with `--older-than 30d --keep 1`
- THEN the first call deletes the oldest save, and the second one deletes only the save of 40 days

Verify: `cargo nextest run -E 'test(save_prune_only_old_saves_go)'`

### `save-prune:the-disk-space-is-free` — The disk space is free after the prune

When `prune` ends with exit code 0, the parallel repository MUST hold no object that only a deleted save names.

The newest save that goes leaves its own commit as the start of the list, with a small tree that holds the names of its branches, tags, and stash entries, and no file of the project. An object that a save shares with the first copy of the project stays while the project has a save. `prune` writes nothing into the project, and leaves the limit of a shallow clone as it is.

#### Scenario: An old save held a large file

- GIVEN a save with a new file of 5 MB, a later save without it, and a commit that only the first save names
- WHEN `prune` deletes the first save
- THEN the parallel repository holds neither the file nor the commit, and is more than 5 MB smaller

Verify: `cargo nextest run -E 'test(save_prune_the_disk_space_is_free)'`

### `save-prune:a-yes-comes-first` — A yes comes first

`prune` MUST show its plan and delete a save only after a yes or with `--yes`.

The plan has one line for each project, with the number of saves that go and that stay, and about how much space gets free. `--dry-run` only shows the plan. Without a terminal and without `--yes`, the call is an error that names the option. Where no save goes, `prune` needs no yes: it prints the plan and exits 0. It then also frees the space that a stopped `prune` left, because that deletes no save. `prune` never deletes a save that its plan does not name, also where a new save came in between.

The only other command that deletes a save is `exobrain uninstall --delete-saves`, by `uninstall:delete-saves-takes-them-all`. The program starts no timer. The call for a schedule is `exobrain git-save prune --all --yes`.

#### Scenario: A schedule without a terminal

- GIVEN a project with an old save
- WHEN a timer runs `prune --all`, and then `prune --all --yes`
- THEN the first call exits 2, deletes nothing, and names `--yes`, and the second one deletes the save

Verify: `cargo nextest run -E 'test(save_prune_a_yes_comes_first)'`

### `save-prune:a-gone-project-keeps-its-saves` — A gone project keeps its saves

Where the folder of a project does not exist, `prune --all` MUST keep its saves and name the project, unless `gone` is on and its newest save is at least as old as `older_than`.

With `gone`, all saves of that project go, and with them its parallel repository. `keep` does not count there. `prune` looks for the folder again directly before it deletes. A folder that it cannot look at, for example with no permission, counts as an error of that project and not as gone.

The folder of a project can be gone because it moved or because a disk is not connected. The help says so, and says that `gone = false` in the table of a project protects it from `gone = true` in `[prune]`, but not from the option `--gone`.

#### Scenario: A disk is not connected

- GIVEN a project with a save of 5 days, whose folder is gone
- WHEN a user runs `prune --all --yes`, then with `--gone`, and then with `--gone --older-than 3d`
- THEN only the third call deletes the save, and each of the first two names the project

Verify: `cargo nextest run -E 'test(save_prune_a_gone_project_keeps_its_saves)'`

### `save-prune:the-policy-has-four-levels` — The policy has four levels

`prune` MUST take each value from the first of these levels that holds it: the option of the call, the table `[projects."<path>".prune]`, the table `[prune]`, and the default.

| Key          | Option                | Value                                                | Default |
| ------------ | --------------------- | ---------------------------------------------------- | ------- |
| `older_than` | `--older-than <time>` | A whole number of days or weeks, such as `30d`, `4w` | `30d`   |
| `keep`       | `--keep <n>`          | A whole number, at least 1                           | `10`    |
| `gone`       | `--gone`, `--no-gone` | `true` or `false`                                    | `false` |

Both tables take the same keys. `--gone` and `--no-gone` need `--all`. If the user file has an error, `prune` deletes nothing and exits 2, whatever the options say. `exobrain config` prints the three values that count in the current project, each with its level and its origin, as `cli-configuration:config-shows-what-is-in-use` in [`SPEC-cli-configuration.md`](./SPEC-cli-configuration.md) states.

#### Scenario: One project keeps less

- GIVEN `keep = 3` in `[prune]`, `keep = 2` in the table of `foo`, and the projects `foo` and `bar` with five old saves each
- WHEN a user runs `prune --all --yes`, and later `prune --all --yes --keep 1`
- THEN the first call leaves two saves of `foo` and three of `bar`, and the second one leaves one of each

Verify: `cargo nextest run -E 'test(save_prune_the_policy_has_four_levels)'`

### `save-prune:a-stopped-prune-loses-nothing` — A stopped prune loses nothing

If a `prune` stops at any point, each save that stays MUST still be complete, and the next `prune` MUST finish the work.

A save that the stopped `prune` took off the list does not come back. The next `prune` frees its space, also where it deletes no other save.

With `--all`, an error in one project stops no other one. The call then exits 2 at the end and names each of these projects with the cause.

#### Scenario: git fails in the middle

- GIVEN a `prune` where git fails at the deletion of the objects
- WHEN a user runs `list`, a restore of the oldest save in it, and then `prune --yes` again
- THEN the restore is complete, and the second `prune` frees the space and exits 0

Verify: `cargo nextest run -E 'test(save_prune_a_stopped_prune_loses_nothing)'`

### `save-prune:a-reader-keeps-its-save` — A reader keeps its save

While `list`, `view`, `diff`, `restore`, or `prune --dry-run` reads a parallel repository, `prune` MUST wait and delete nothing there.

These calls share the lock of the parallel repository. `create` and `prune` without `--dry-run` hold it alone. These rules prevent a call that waits for ever:

- A call holds one lock at a time, also with `--of`.
- No call holds a lock while it prints or asks.
- `restore` finds the full id first, then makes its save, and then takes the lock on the source and looks up the full id again. If the save is gone by then, it writes nothing and ends with `NoSuchSave`. The new save stays.

#### Scenario: A prune runs beside a restore

- GIVEN two calls at the same time: `restore` of an old save, and a `prune` that deletes it
- WHEN both end
- THEN the restore gave back the whole save, or wrote no file and exited 2, and no call waited for ever

Verify: `cargo nextest run -E 'test(save_prune_a_reader_keeps_its_save)'`

### `save-prune:the-output-names-each-project` — The output names each project

`prune` MUST print one line for each project, and with `--json` one object with the keys `schema_version`, `dry_run`, and `projects`.

An entry of `projects` holds these keys:

- `project`: the path of its folder, or `null` where the parallel repository does not name one
- `store`: the path of the parallel repository
- `gone`: whether the folder is gone
- `deleted` and `kept`: the numbers of saves, with `--dry-run` those of the plan
- `bytes`: the freed space, with `--dry-run` an estimate
- `error`: the object of an error as `SPEC-git-save.md` states it without `schema_version`, or `null`

So with `--all --json`, an error of one project stands in the object on stdout, and not on stderr. Without `--json`, it is text on stderr. An error that stops the whole call has the usual form. The exit codes are 0 for success, also where nothing goes, and 2 for an error.

#### Scenario: One parallel repository is broken

- GIVEN two projects with an old save each, and a parallel repository that holds no `description`
- WHEN a program runs `prune --all --yes --json`
- THEN the exit code is 2, the saves of the two projects are gone, and the third entry holds an `error`

Verify: `cargo nextest run -E 'test(save_prune_the_output_names_each_project)'`
