# Uninstall Specification

<!--TOC-->

- [Purpose](#purpose)
- [Requirements](#requirements)
  - [`uninstall:the-list-names-each-created-file` — The list names each created file](#uninstallthe-list-names-each-created-file--the-list-names-each-created-file)
    - [Scenario: A person edits a landed skill and removes the landing](#scenario-a-person-edits-a-landed-skill-and-removes-the-landing)
  - [`uninstall:the-script-comes-from-the-template` — The script comes from the template](#uninstallthe-script-comes-from-the-template--the-script-comes-from-the-template)
    - [Scenario: The program is gone before the files](#scenario-the-program-is-gone-before-the-files)
  - [`uninstall:the-command-calls-the-two-parts` — The command calls the two parts](#uninstallthe-command-calls-the-two-parts--the-command-calls-the-two-parts)
    - [Scenario: A person runs the command twice](#scenario-a-person-runs-the-command-twice)
  - [`uninstall:the-script-git-goes-first` — The script git goes first](#uninstallthe-script-git-goes-first--the-script-git-goes-first)
    - [Scenario: The edited script cannot move](#scenario-the-edited-script-cannot-move)
  - [`uninstall:the-output-names-what-stays` — The output names what stays](#uninstallthe-output-names-what-stays--the-output-names-what-stays)
    - [Scenario: The path of the saves has a space](#scenario-the-path-of-the-saves-has-a-space)
  - [`uninstall:delete-saves-takes-them-all` — Delete-saves takes them all](#uninstalldelete-saves-takes-them-all--delete-saves-takes-them-all)
    - [Scenario: One project is gone and one is broken](#scenario-one-project-is-gone-and-one-is-broken)
  - [`uninstall:the-recipe-calls-the-script` — The recipe calls the script](#uninstallthe-recipe-calls-the-script--the-recipe-calls-the-script)
    - [Scenario: A build stands in front on the PATH](#scenario-a-build-stands-in-front-on-the-path)

<!--TOC-->

## Purpose

These rules govern how `exobrain` keeps track of the files that it creates outside its package, and how a user removes them. [Install, update, and uninstall](../../programming/cli-design/15-install-update-uninstall.md) owns the design: the form of the list, and what the uninstall script does. [`SPEC-skill-landing.md`](./SPEC-skill-landing.md) owns the skills and their record, and [`SPEC-automatic-save.md`](./SPEC-automatic-save.md) owns the script `git`.

## Requirements

### `uninstall:the-list-names-each-created-file` — The list names each created file

When a command creates or deletes a file of the table below, it MUST bring the list `${XDG_STATE_HOME:-$HOME/.local/state}/exobrain/created-files` up to date in the same run.

| File                                     | Command                                                         |
| ---------------------------------------- | --------------------------------------------------------------- |
| Each landed skill file of the host scope | `skill install --scope host` and `skill uninstall --scope host` |
| The script `git` of the automatic save   | `git-save setup` and `git-save setup --remove`                  |
| The uninstall script                     | each of these commands that creates a file                      |

- Each line holds the SHA-256 of the file as `exobrain` wrote it, two spaces, and the full path. The path starts with the text of `HOME`, also where that is a link, because the script compares the two.
- An edited file keeps its old checksum. A listed file that is absent leaves the list with the next change.
- A command changes only the lines of its own files, and a run that changes nothing leaves the list as it is.
- A landing and a script `git` of an earlier version are in no list. The next `skill install --scope host` adds the skills, and the next `git-save setup` adds the script.
- Two commands that run at the same time lose no line of each other.
- A list with another form stops the command before it changes a file.

The list names no other file. The user file `git-save.toml` is not in it, because the user writes there. No save is in it either. The record of the skills holds a version, for which the list has no place, and stays beside the list. A project commits its own record, so a landing at the project scope is in no list.

#### Scenario: A person edits a landed skill and removes the landing

- GIVEN a host landing with one edited file
- WHEN `exobrain skill uninstall --scope host` runs
- THEN the list names the edited file with its old checksum and the uninstall script, and no other file

Verify: `cargo nextest run -E 'test(uninstall_the_list_names_each_created_file)'`

### `uninstall:the-script-comes-from-the-template` — The script comes from the template

When a command writes the list for a file that it creates, it MUST also write the uninstall script to `${XDG_DATA_HOME:-$HOME/.local/share}/exobrain/uninstall.sh`.

The binary embeds the [template](../../programming/cli-design/templates/uninstall/uninstall.sh), and the script differs from it only in the line `name=`. A newer binary replaces the script of an older one. An edited script stays, and so does another file in its place. The command then names it and exits 1. `skill uninstall` and `git-save setup --remove` never delete the list or the script, so the script can still remove the program.

#### Scenario: The program is gone before the files

- GIVEN a host landing with one edited file, and no `exobrain` on the `PATH`
- WHEN a user runs the script and answers yes
- THEN the landed files, the list, and the script are gone, and the output names the edited file, which stays

Verify: `cargo nextest run -E 'test(uninstall_the_script_comes_from_the_template)'`

### `uninstall:the-command-calls-the-two-parts` — The command calls the two parts

After a yes or with `--yes`, `exobrain uninstall` MUST take away the files of `git-save setup --remove` and then the ones of `skill uninstall --scope host`, by the rules of these two commands.

The command removes no other file, except the saves with `--delete-saves`. It leaves the program, the list, and the script. Without `--yes`, it first shows each file that goes, and asks. If nothing is left to remove, it asks nothing. Without a terminal and without `--yes`, the call is an error that names the option.

An edited file stays, and the output names it. The exit code is then still 0, because the uninstall script reads another code as a failure. If one part fails after the script `git` is gone, the command does the other part and exits 2.

#### Scenario: A person runs the command twice

- GIVEN a host landing with one edited file, and an automatic save with an edited user file
- WHEN `exobrain uninstall --yes` runs two times
- THEN each run exits 0, both edited files stay, and the list still names the edited skill and the uninstall script

Verify: `cargo nextest run -E 'test(uninstall_the_command_calls_the_two_parts)'`

### `uninstall:the-script-git-goes-first` — The script git goes first

If `exobrain uninstall` cannot take away the script `git`, or if a file that `setup` did not write is in its place, it MUST change nothing, print the reason, and exit 3.

The script `git` calls `exobrain` for each git command, so without the program each git call fails. Another file in that place can do the same, so its owner must look at it and move it away first. Exit code 3 tells the uninstall script to keep the program, as [the removal command](../../programming/cli-design/15-install-update-uninstall.md#the-removal-command) states. The script then stops before it changes anything.

#### Scenario: The edited script cannot move

- GIVEN a host landing, an edited script `git`, and a state folder that takes no new file
- WHEN a user runs the uninstall script and answers yes
- THEN the output gives the reason and says that nothing was removed, and the program, the script `git`, and the skills are still there

Verify: `cargo nextest run -E 'test(uninstall_the_script_git_goes_first)'`

### `uninstall:the-output-names-what-stays` — The output names what stays

`exobrain uninstall` MUST name each of these things that it finds and leaves:

| What stays                                                                                       | What the output adds                                             |
| ------------------------------------------------------------------------------------------------ | ---------------------------------------------------------------- |
| The folder of the saves                                                                          | The line `rm -rf <folder>`, with quotes where a shell needs them |
| An edited script `git` that moved, and each other file in the folder of the saves                | Nothing                                                          |
| The user file `git-save.toml`                                                                    | The lines that switch the automatic save on                      |
| `exobrain-git-save-prune.timer` and `.service` in the folder `systemd/user` of the configuration | The line `systemctl --user disable --now <name>`                 |

The user owns the schedule of `git-save prune`, and `exobrain` keeps no record of it. The two names are the ones that the skill `exobrain-git-save-setup` proposes. The command cannot see another name or another scheduler, and its help says so.

If the program is gone already, the uninstall script names only the state folder, which holds the saves. Neither the command nor the script deletes that folder while it holds a file.

#### Scenario: The path of the saves has a space

- GIVEN saves below a home folder with a space in its name
- WHEN a user copies the printed `rm -rf` line into a shell
- THEN it deletes the folder of the saves and nothing else

Verify: `cargo nextest run -E 'test(uninstall_the_output_names_what_stays)'`

### `uninstall:delete-saves-takes-them-all` — Delete-saves takes them all

With `--delete-saves` and a yes, `exobrain uninstall` MUST delete each parallel repository of `git-save`, and nothing else in their folder.

- Before the yes, and also with `--yes`, the output shows each project with its number of saves and their size. It marks each project whose folder is gone, because these saves are possibly the only copy. It also names what a stopped `prune` left, which goes too.
- `--yes` alone deletes no save. Without a terminal and without `--yes`, the call is an error that names the option.
- The saves go last, after the script `git`, so that no automatic save starts in between. If a removal before them fails, every save stays.
- `keep`, `older_than`, and `gone` do not count, and an error in the user file stops nothing. The help says so.
- The deletion takes the lock of `prune`. If a project has a new save since the plan, its saves stay, and that is an error.
- An error in one project stops no other one. The call then exits 2 and names each of these projects with the cause.

The folder of the saves goes when it is empty. The uninstall script never passes the option.

#### Scenario: One project is gone and one is broken

- GIVEN a project with saves, one whose folder is gone, and one whose parallel repository is broken
- WHEN a user runs `exobrain uninstall --yes --delete-saves`
- THEN the output marks the second project, the saves of the first two are gone, the third one stays, and the exit code is 2

Verify: `cargo nextest run -E 'test(uninstall_delete_saves_takes_them_all)'`

### `uninstall:the-recipe-calls-the-script` — The recipe calls the script

Where the uninstall script exists, `just uninstall` MUST run it with the bin folder of cargo first on the `PATH`.

The script then calls the installed program. `.envrc` puts `target/debug` on the `PATH`, and that build can be another version.

An earlier version wrote no script. Where the script is absent, the recipe runs `exobrain uninstall`, which asks, and then `cargo uninstall exobrain`. If the first command fails or gets no yes, the recipe stops there, so the program stays.

#### Scenario: A build stands in front on the PATH

- GIVEN a host landing, a program in the bin folder of cargo, and another one in a folder in front of it on the `PATH`
- WHEN a user runs `just uninstall` and answers yes
- THEN the skills and the installed program are gone, and nothing called the other program

Verify: `cargo nextest run -E 'test(uninstall_the_recipe_calls_the_script)'`
