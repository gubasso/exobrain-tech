# Git Save Specification

<!--TOC-->

- [Purpose](#purpose)
- [Requirements](#requirements)
  - [`git-save:create-saves-all-work` — create saves all work that git would track](#git-savecreate-saves-all-work--create-saves-all-work-that-git-would-track)
    - [Scenario: Another worktree holds work](#scenario-another-worktree-holds-work)
    - [Scenario: The git folder lies elsewhere](#scenario-the-git-folder-lies-elsewhere)
  - [`git-save:saves-live-outside-the-repository` — The saves live outside the repository](#git-savesaves-live-outside-the-repository--the-saves-live-outside-the-repository)
    - [Scenario: The repository is gone](#scenario-the-repository-is-gone)
    - [Scenario: Two projects have one name](#scenario-two-projects-have-one-name)
  - [`git-save:restore-destroys-nothing` — restore destroys no present work](#git-saverestore-destroys-nothing--restore-destroys-no-present-work)
    - [Scenario: The file has newer work](#scenario-the-file-has-newer-work)
    - [Scenario: git ignores the file now](#scenario-git-ignores-the-file-now)
    - [Scenario: A folder became a link](#scenario-a-folder-became-a-link)
  - [`git-save:restore-gives-work-back` — restore gives each part of a save back](#git-saverestore-gives-work-back--restore-gives-each-part-of-a-save-back)
    - [Scenario: Each way to lose work](#scenario-each-way-to-lose-work)
    - [Scenario: A worktree is removed](#scenario-a-worktree-is-removed)
  - [`git-save:exit-codes` — git-save exits by what it did](#git-saveexit-codes--git-save-exits-by-what-it-did)
    - [Scenario: The state folder takes no save](#scenario-the-state-folder-takes-no-save)
  - [`git-save:same-state-is-saved-once` — The same state is saved once](#git-savesame-state-is-saved-once--the-same-state-is-saved-once)
    - [Scenario: Nothing changed between two calls](#scenario-nothing-changed-between-two-calls)
    - [Scenario: Nothing changed for two days](#scenario-nothing-changed-for-two-days)
  - [`git-save:no-save-is-deleted` — Only prune deletes a save](#git-saveno-save-is-deleted--only-prune-deletes-a-save)
    - [Scenario: Many saves came after it](#scenario-many-saves-came-after-it)
  - [`git-save:a-save-can-be-read` — A save can be found and read](#git-savea-save-can-be-read--a-save-can-be-found-and-read)
    - [Scenario: A user looks before a restore](#scenario-a-user-looks-before-a-restore)
  - [`git-save:the-message-describes-the-save` — The commit message describes the save](#git-savethe-message-describes-the-save--the-commit-message-describes-the-save)
    - [Scenario: A save during a merge](#scenario-a-save-during-a-merge)
  - [`git-save:a-moved-repository-keeps-its-saves` — A moved repository keeps its saves](#git-savea-moved-repository-keeps-its-saves--a-moved-repository-keeps-its-saves)
    - [Scenario: The project folder has a new name](#scenario-the-project-folder-has-a-new-name)
  - [`git-save:output-serves-a-person-and-a-program` — The output serves a person and a program](#git-saveoutput-serves-a-person-and-a-program--the-output-serves-a-person-and-a-program)
    - [Scenario: A script saves and restores](#scenario-a-script-saves-and-restores)
  - [`git-save:help-states-the-limits` — The help states what no save holds](#git-savehelp-states-the-limits--the-help-states-what-no-save-holds)
    - [Scenario: A user relies on a save before git clean -fdx](#scenario-a-user-relies-on-a-save-before-git-clean--fdx)
- [Unenforced](#unenforced)

<!--TOC-->

## Purpose

These rules govern `exobrain git-save`, the verb of the `exobrain` binary that saves the whole work of a git repository outside the repository and gives it back. It is a command for anyone who works in a git repository, and the caller decides when to save. The usual form is one line: `exobrain git-save create && git reset --hard`. [`SPEC-automatic-save.md`](./SPEC-automatic-save.md) owns `run`, `config`, and `setup`, which make a save run by itself before a git command, and [`SPEC-save-prune.md`](./SPEC-save-prune.md) owns `prune`, which deletes old saves. This spec owns what a save holds, where it lives, how it comes back, and the output and the exit codes of the six commands `create`, `list`, `view`, `diff`, `restore`, and `path`. `SPEC-cli.md` owns the output streams of the binary. `tools/git/what-git-can-give-back.md` states what each git command loses.

## Requirements

### `git-save:create-saves-all-work` — create saves all work that git would track

When `exobrain git-save create` runs in a git repository, the program MUST save the work of the whole repository and print the id of the save.

A save holds these parts:

- each tracked file as it is in the worktree
- each new file that git does not ignore
- each stash entry, each branch, and each tag
- the commit of `HEAD` of each worktree, also where no branch names it

It covers each worktree of the repository, and no option leaves a part out. A changed or new file is stored whole, and an unchanged one as git holds it. Two calls at the same time each end with a complete save.

Where git gives no list of the right folders, such as in a submodule or beside a separate git folder, the main checkout is the top folder that git names for the current worktree. In a bare repository with linked worktrees, the bare folder takes the place of the main checkout and holds no files. A call that cannot find the main checkout is an error, because the saves belong to that folder. A linked worktree whose folder is gone holds no files, so `create` leaves it out and names it on stderr.

#### Scenario: Another worktree holds work

- GIVEN a repository with a changed file, a new file, a stash entry, a branch that is not merged, and a tag, and a linked worktree with its own changed file and new file
- WHEN a user runs `exobrain git-save create` in the main checkout
- THEN one save holds all of it, the files of the linked worktree included

#### Scenario: The git folder lies elsewhere

- GIVEN a repository made with `git init --separate-git-dir`, or a submodule, with a changed file
- WHEN a user runs `exobrain git-save create` in it
- THEN the save holds the files of that checkout, and none of the git folder

Verify: `cargo nextest run -E 'test(git_save_create_saves_all_work)'`

### `git-save:saves-live-outside-the-repository` — The saves live outside the repository

The program MUST keep the saves of a repository in one bare git repository at `${XDG_STATE_HOME:-$HOME/.local/state}/exobrain/git-save/<name>-<id>.git`, with its own copy of each object.

`<name>` is the name of the project folder, which is the folder of the main checkout. Where a bare folder has a name with a dot first, such as `project/.bare`, `<name>` is the name of the folder above it. `<id>` is the first twelve hexadecimal digits of the SHA-256 of its real path. All worktrees of a project therefore share one parallel repository, and two projects with one name do not. Whoever runs the command needs write access to that folder. Only the user can read the folder `git-save/`: the program makes it with the mode 0700, and leaves a folder that exists as it is.

The first `create` makes the parallel repository and copies the history of the project into it. Each later one copies only what is new. Each `create` makes sure that the file `description` there holds the path of the project folder, or of the bare folder. It is a plain git repository, so each git command can read it. A save survives `git gc` in the project and the loss of its `.git`.

A save changes no file, no ref, and no staged version of the project. It runs no hook and no filter of the project, and it uses no network.

#### Scenario: The repository is gone

- GIVEN a save with a changed file, and a commit of the project that an amend replaced after the save
- WHEN `git gc --prune=now` runs in the project, its folder is deleted, and a user makes a new repository at the same path
- THEN `exobrain git-save restore` gives the changed file back there

#### Scenario: Two projects have one name

- GIVEN the repositories `a/foo` and `b/foo`, each with a save
- WHEN a user runs `exobrain git-save list` in `a/foo`
- THEN the output holds only the save of `a/foo`

Verify: `cargo nextest run -E 'test(git_save_saves_live_outside_the_repository)'`

### `git-save:restore-destroys-nothing` — restore destroys no present work

When `exobrain git-save restore` runs, the program MUST save the present work by the rules of `create` before it writes.

These limits bind each restore:

- It writes files only inside the current worktree, and follows no link there.
- It deletes no file. A file that the save does not hold stays.
- It replaces no branch and no tag that names another commit.
- It replaces no file that the save before the restore does not hold. A file that is absent comes back.

It leaves out each part that a limit stops, names it with the reason, and restores the rest. The names go to stderr, or into the object with `--json`. If the save before the restore fails, it writes nothing. `--dry-run` shows what the restore will write and what it will leave out. It writes nothing and makes no save.

#### Scenario: The file has newer work

- GIVEN a save, and a later change of the same file
- WHEN a user restores that file from the save
- THEN the file has the content of the save, and a new save holds the later change

#### Scenario: git ignores the file now

- GIVEN a save that holds `local.toml`, which the project then stopped tracking and ignores, and which has new content
- WHEN a user restores the whole save
- THEN `local.toml` keeps its content, stderr names it, and the exit code is 1

#### Scenario: A folder became a link

- GIVEN a save that holds `src/a.rs` and `README.md`, and a `src` that is now a link to a folder outside the worktree
- WHEN a user restores the whole save
- THEN `README.md` is back, nothing is written outside the worktree, and stderr names `src/a.rs`

Verify: `cargo nextest run -E 'test(git_save_restore_destroys_nothing)'`

### `git-save:restore-gives-work-back` — restore gives each part of a save back

`exobrain git-save restore <id>` MUST give back the part of the save that the call names:

| Call                           | What comes back                                                    |
| ------------------------------ | ------------------------------------------------------------------ |
| `restore <id>`                 | Each file of the current worktree                                  |
| `restore <id> <path>...`       | Each named file, and each file under a named folder                |
| `restore <id> --stash <n>`     | The stash entry that `view` shows as `<n>`, at the top of the list |
| `restore <id> --branch <name>` | The branch, at the commit of the save                              |
| `restore <id> --tag <name>`    | The tag, at the object of the save                                 |

A main checkout gets the files of the main checkout. A linked worktree gets the files of the worktree that was at its path, so a removed worktree gets its files after `git worktree add` at the same path. A stash entry, a branch, or a tag comes back also into a new repository after the project is gone. A part that already has the state of the save stays as it is. The staged versions stay as they are too.

#### Scenario: Each way to lose work

- GIVEN a save of a repository with a changed file, a new file, a stash entry, a branch that is not merged, and a tag
- WHEN `git reset --hard`, `git clean -fd`, `git stash drop`, `git branch -D`, and `git tag -d` take each of them away
- THEN a restore of each part gives it back with the same content

#### Scenario: A worktree is removed

- GIVEN a save, and a linked worktree with a new file that `git worktree remove --force` deleted after it
- WHEN a user adds the worktree again at the same path and restores the save there
- THEN the new file is back

Verify: `cargo nextest run -E 'test(git_save_restore_gives_work_back)'`

### `git-save:exit-codes` — git-save exits by what it did

Each command of `git-save` MUST exit with one of these codes:

- 0 for success, also where `diff` finds a difference and where `list` finds no save
- 1 where `restore` left something out
- 2 for an error, a failed save included

These are the codes of each verb of `exobrain`, so `git-save` takes them and not the codes of `sysexits`.

A failed `create` prints no id, names the cause on stderr, and adds no save to the list. So the command after `&&` runs only after a complete save. An id, a path, a stash entry, a branch, or a tag that the save does not hold is an error, and the restore then writes nothing. With `--dry-run`, the code is the one of the real restore.

#### Scenario: The state folder takes no save

- GIVEN a repository with a changed file, and a state folder that the program cannot write
- WHEN a user runs `exobrain git-save create && git reset --hard`
- THEN `create` exits 2, stderr names the folder, and the changed file is still there

Verify: `cargo nextest run -E 'test(git_save_exit_codes)'`

### `git-save:same-state-is-saved-once` — The same state is saved once

Where the newest save of the repository holds the present state and is less than one day old, `create` MUST make no new save and print the id of that save.

A caller can therefore run `create` at any time. Where that save is older, `create` makes a new one with the same worktree commits. A `prune` goes by the date of a save, so without a new one, it can delete work that stood in the project until today. This costs one small commit for each project and day at most. A save with a date in the future counts as less than one day old.

#### Scenario: Nothing changed between two calls

- GIVEN a repository with a changed file and a save of it
- WHEN a user runs `exobrain git-save create` again
- THEN the command prints the same id, and `exobrain git-save list` shows one save

#### Scenario: Nothing changed for two days

- GIVEN a repository with a save of its present state, two days old
- WHEN a user runs `exobrain git-save create`
- THEN the command makes a new save, and both saves name the same worktree commits

Verify: `cargo nextest run -E 'test(git_save_same_state_is_saved_once)'`

### `git-save:no-save-is-deleted` — Only prune deletes a save

The program MUST keep each save, with no limit of age, number, or size, until `exobrain git-save prune` deletes it by the rules of `SPEC-save-prune.md`.

The help of `git-save` says that the saves only grow, that `prune` deletes old ones, and that a user frees all the space by deleting the folder that `path` prints.

#### Scenario: Many saves came after it

- GIVEN a save, and 10 later ones
- WHEN `git gc --prune=now` runs in the parallel repository
- THEN `exobrain git-save list` shows all 11, and the first one still gives its file back

Verify: `cargo nextest run -E 'test(git_save_no_save_is_deleted)'`

### `git-save:a-save-can-be-read` — A save can be found and read

The program MUST answer each of these questions with one command that changes nothing:

| Command                 | What it prints                                                                                             |
| ----------------------- | ---------------------------------------------------------------------------------------------------------- |
| `list`                  | The saves of the repository, the newest first                                                              |
| `view <id>`             | The worktrees with each file that differs from their commit, the stash entries, the branches, and the tags |
| `diff <id> [<path>...]` | The patch from the save to the present files of the current worktree, new files included                   |
| `path`                  | The folder of the parallel repository, also before the first save                                          |

`list` prints at most 50 saves, and `--limit <n>` changes that number. Where it cuts the list, the text gives the total and names the option. The limit cuts only this output: each command takes the id of every save.

The id is the hash of a commit in the parallel repository. The text prints its first 12 digits, and `--json` prints all of it. Each command takes any prefix of at least 4 digits that names one save.

The word `latest` stands for the newest save in place of an id. `restore latest` means the newest save before the one that the restore itself makes.

#### Scenario: A user looks before a restore

- GIVEN two saves of a file, and a later change of it
- WHEN a user runs `exobrain git-save list`, and then `exobrain git-save diff latest` with the path of the file
- THEN the first command prints the second save above the first one, and the patch removes the line of the second save and adds the present one

Verify: `cargo nextest run -E 'test(git_save_a_save_can_be_read)'`

### `git-save:the-message-describes-the-save` — The commit message describes the save

The program MUST store the files of each worktree as one commit of the save, and write its message itself.

The first line is `save <name>: 3 changed, 1 new, 0 deleted on <branch>`, with the counts against the commit of `HEAD`. These git trailers follow:

| Trailer       | Value                       | Present                  |
| ------------- | --------------------------- | ------------------------ |
| `Worktree`    | The path of the worktree    | always                   |
| `Branch`      | The branch                  | not on a detached `HEAD` |
| `Head`        | The commit and its subject  | after the first commit   |
| `Stashes`     | The number of stash entries | always                   |
| `In-progress` | `rebase` or `merge`         | during a rebase or merge |

On a detached `HEAD`, the first line ends with `on a detached HEAD`. The message holds no list of files, because `git show --stat` gives it.

#### Scenario: A save during a merge

- GIVEN a merge into `main` with a conflict in one file, one new file, and one stash entry
- WHEN a user runs `exobrain git-save create`, and then `git show` on the commit in the parallel repository
- THEN the message names the counts, the branch, the commit with its subject, one stash entry, and `In-progress: merge`

Verify: `cargo nextest run -E 'test(git_save_the_message_describes_the_save)'`

### `git-save:a-moved-repository-keeps-its-saves` — A moved repository keeps its saves

Where a call of `list`, `view`, `diff`, `restore`, or `path` holds `--of <path>`, the program MUST read the saves of the repository whose main checkout was at that path.

The path does not have to exist. With `--of`, `list`, `view`, and `path` also work outside a repository. A restore still writes into the current worktree, and the save before it belongs to the current repository.

#### Scenario: The project folder has a new name

- GIVEN a repository at `foo` with a save, which a user then moved to `bar`
- WHEN the user runs `exobrain git-save restore latest --of ../foo` in `bar`
- THEN the files of the save are back in `bar`

Verify: `cargo nextest run -E 'test(git_save_a_moved_repository_keeps_its_saves)'`

### `git-save:output-serves-a-person-and-a-program` — The output serves a person and a program

Each command of `git-save` MUST print human text by default, and with `--json` one object whose first key is `schema_version`, which is 1.

The human text of `create` and `list` names the next command, and that of `restore` names the save that the parts come from. The text of `view` ends with the restore command for each kind of part that the save holds: files, a stash entry, a branch, and a tag. The objects hold these keys after the first one:

| Command   | Keys                                                                               |
| --------- | ---------------------------------------------------------------------------------- |
| `create`  | `id`, and `created`, which is `false` where the newest save already held the state |
| `list`    | `total`, and `saves`, with `id`, `time`, and `worktrees` for each save             |
| `view`    | `id`, `time`, `worktrees`, `stashes`, `branches`, and `tags`                       |
| `diff`    | `id`, and `files`                                                                  |
| `restore` | `id`, `saved`, `dry_run`, `restored`, and `left_out`                               |
| `path`    | `path`                                                                             |

- `total` is the number of all saves, also where `--limit` cuts the list.
- `time` is an RFC 3339 timestamp in UTC.
- An entry of `worktrees` holds `path`, `branch`, `head`, and `commit`, the commit of the save in the parallel repository. `branch` and `head` can be `null`. In `view`, it also holds `files`.
- An entry of `files` holds `path` and `state`, which is `changed`, `new`, or `deleted`.
- An entry of `stashes` holds `number`, `message`, and `commit`. An entry of `branches` or `tags` holds `name` and `commit`.
- `saved` is the id of the save before the restore, and `null` with `--dry-run`. `restored` holds the names of the parts, and an entry of `left_out` holds `name` and `reason`.

With `--json`, an error is one object on stderr, and stdout stays empty. It holds `schema_version`, `kind`, `message`, `where`, `why`, and `next_step`. `message` says what failed, `where` names the place, `why` gives the cause, and `next_step` is the hint. The last three are `null` where they are not known. Without `--json`, the same parts are text, by [Error messages](../../programming/cli-design/02-error-messages.md). A `kind` never changes its meaning. The kinds are `BadUsage`, `NotARepository`, `NoMainCheckout`, `NoSuchSave`, `NotInSave`, `StateFolder`, `ConfigInvalid` for an error in the user file, and `GitFailed`, which also stands for a git that does not run.

#### Scenario: A script saves and restores

- GIVEN a repository with a changed file
- WHEN a script runs each of the six commands with `--json`
- THEN each stdout parses as one object with exactly the documented keys

Verify: `cargo nextest run -E 'test(git_save_output_serves_a_person_and_a_program)'`

### `git-save:help-states-the-limits` — The help states what no save holds

The help of `exobrain git-save create` MUST name each kind of work that no save holds:

- an ignored file
- work inside a submodule or another nested repository
- a staged version that differs from the file
- the content that Git LFS or git-annex keeps outside the commits, for a file with no change

The last kind comes back as the pointer or the link that git holds. The help also says that a partial clone needs all its objects before a save, because a save uses no network. The help of `git-save` and of each of its commands gives an example, the exit codes, and its limits.

#### Scenario: A user relies on a save before git clean -fdx

- GIVEN a repository with an ignored `.env`, and a file whose staged version differs from its content
- WHEN a user reads `exobrain git-save create --help` and then makes a save
- THEN the help names both limits, and the save holds the content of the file and no `.env`

Verify: `cargo nextest run -E 'test(git_save_help_states_the_limits)'`

## Unenforced

No command decides these rules, or a command decides only part of each. A reviewer confirms the rest.

| Rule                                         | Reviewer confirms                                                                |
| -------------------------------------------- | -------------------------------------------------------------------------------- |
| `git-save:saves-live-outside-the-repository` | The code runs no hook and no filter of the project, and makes no network request |
