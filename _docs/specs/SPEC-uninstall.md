# Uninstall Specification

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
