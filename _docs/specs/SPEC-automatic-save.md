# Automatic Save Specification

<!--TOC-->

- [Purpose](#purpose)
- [Requirements](#requirements)
  - [`automatic-save:run-saves-first` — run saves before a command that a rule names](#automatic-saverun-saves-first--run-saves-before-a-command-that-a-rule-names)
    - [Scenario: Another folder is named](#scenario-another-folder-is-named)
  - [`automatic-save:a-failed-save-stops-the-command` — A failed save stops the command](#automatic-savea-failed-save-stops-the-command--a-failed-save-stops-the-command)
    - [Scenario: The disk is full](#scenario-the-disk-is-full)
  - [`automatic-save:run-becomes-git` — run becomes git](#automatic-saverun-becomes-git--run-becomes-git)
    - [Scenario: The script stands on the PATH twice](#scenario-the-script-stands-on-the-path-twice)
    - [Scenario: The script is the only git on the PATH](#scenario-the-script-is-the-only-git-on-the-path)
    - [Scenario: A wrapper starts the script](#scenario-a-wrapper-starts-the-script)
  - [`automatic-save:one-line-names-the-save` — One line names the save](#automatic-saveone-line-names-the-save--one-line-names-the-save)
    - [Scenario: An argument holds a token](#scenario-an-argument-holds-a-token)
  - [`automatic-save:rules-name-the-commands` — Rules name the commands that save](#automatic-saverules-name-the-commands--rules-name-the-commands-that-save)
    - [Scenario: An exception meets a group](#scenario-an-exception-meets-a-group)
  - [`automatic-save:folders-name-the-projects` — Patterns name the projects](#automatic-savefolders-name-the-projects--patterns-name-the-projects)
    - [Scenario: A deeper folder comes back in](#scenario-a-deeper-folder-comes-back-in)
  - [`automatic-save:one-user-file-holds-the-configuration` — One user file holds the configuration](#automatic-saveone-user-file-holds-the-configuration--one-user-file-holds-the-configuration)
    - [Scenario: A key has a typing error](#scenario-a-key-has-a-typing-error)
  - [`automatic-save:config-shows-what-is-in-use` — config shows what is in use](#automatic-saveconfig-shows-what-is-in-use--config-shows-what-is-in-use)
    - [Scenario: Another git stands in front](#scenario-another-git-stands-in-front)
  - [`automatic-save:setup-switches-it-on` — setup switches the automatic save on](#automatic-savesetup-switches-it-on--setup-switches-the-automatic-save-on)
    - [Scenario: Another program owns the user file](#scenario-another-program-owns-the-user-file)
  - [`automatic-save:remove-takes-back-only-its-own` — remove takes back only its own](#automatic-saveremove-takes-back-only-its-own--remove-takes-back-only-its-own)
    - [Scenario: The user edited the file](#scenario-the-user-edited-the-file)
  - [`automatic-save:an-edited-script-moves` — An edited script moves](#automatic-savean-edited-script-moves--an-edited-script-moves)
    - [Scenario: A host runs setup at each update](#scenario-a-host-runs-setup-at-each-update)
  - [`automatic-save:help-states-the-limits` — The help states what passes around the script](#automatic-savehelp-states-the-limits--the-help-states-what-passes-around-the-script)
    - [Scenario: A user relies on an alias](#scenario-a-user-relies-on-an-alias)

<!--TOC-->

## Purpose

These rules govern the automatic save: a save that runs by itself before a git command that can lose work. They cover `run`, `config`, and `setup` of `exobrain git-save`, and the user file `git-save.toml`. A script with the name `git` stands in front of git on the `PATH` and calls `run`, so each caller of `git` gets the save. [`SPEC-git-save.md`](./SPEC-git-save.md) owns what a save holds, where it lives, and the form of each output and error. `SPEC-cli.md` owns the skills, and with them `exobrain-git-save-setup`.

## Requirements

### `automatic-save:run-saves-first` — run saves before a command that a rule names

When `exobrain git-save run -- <git arguments>` gets a command that a rule names, in a project where the automatic save is on, the program MUST save the project by the rules of `create` before it starts git.

The saved project is the one that git itself will use for these arguments, also with `-C`, `--git-dir`, or a variable such as `GIT_DIR`. If the program cannot save that project, the save failed. Outside a repository, git answers as always.

With `--dry-run`, `run` saves nothing and starts no given command. It prints whether the command saves, and which rule and which line of `folders` decide. Only `--dry-run` takes `--json`, which prints `schema_version`, `command`, `saves`, `rule`, and `folder`. The last two hold `value`, `level`, `origin`, and `line`, or they are `null`.

#### Scenario: Another folder is named

- GIVEN two projects with changed files, and the automatic save on for both
- WHEN a user runs `exobrain git-save run -- -C ../b reset --hard` in `a`
- THEN `b` has a save with its changed file, and `a` has none

Verify: `cargo nextest run -E 'test(automatic_save_run_saves_first)'`

### `automatic-save:a-failed-save-stops-the-command` — A failed save stops the command

If the save before a command fails, then `run` MUST exit 2 and not start git.

The error says that git did not run. Its hint holds the exact line for `folders` that excludes this project, with each special character escaped for the pattern and for TOML. A command that no rule names runs in each case. Where the layout permits no save, such as in a bare repository or a partial clone with missing objects, each command of a rule stops until a line in `folders` excludes the project. For a bare repository, the hint also names the call from a linked worktree, `git -C <worktree> <command>`.

#### Scenario: The disk is full

- GIVEN a changed file, and a state folder that takes no save
- WHEN a user runs `git reset --hard` and then `git status` through the script
- THEN the first command exits 2 and the file keeps its change, and the second one runs

Verify: `cargo nextest run -E 'test(automatic_save_a_failed_save_stops_the_command)'`

### `automatic-save:run-becomes-git` — run becomes git

After the save, and at once where no save is due, `run` MUST replace its own process with the real git, with the arguments and the environment that it got.

So the input, the terminal, the signals, the output, and the exit code are those of git. These rules hold too:

- The real git is the first of the table below that is a program and not the script. A copy of the script or a link to it counts as the script.
- Where none exists, each command of `git-save` that needs git exits 2, starts no program, and names the `PATH` and each recorded path.
- Each git process of `exobrain git-save` starts by the full path of the real git, with no folder of the script on its `PATH`. So a save starts no second save. Where the recorded git is in use, its folder is the last one on that `PATH`. That `PATH` is never empty and has no empty entry, because both mean the current folder, where a project can hold a program.
- The script names itself to `run` in the variable `EXOBRAIN_GIT_SAVE_SCRIPT`. No git process gets that variable.
- For a command that no rule of any level names, `run` reads only the arguments and the user file, and starts no other process.
- `run` makes no check that the program makes at its start, and prints no line about it, because its caller is the caller of git.

| Order | The git                                                                                                                  |
| ----- | ------------------------------------------------------------------------------------------------------------------------ |
| 1     | The first one behind the script that was called, where that script is on the `PATH`                                      |
| 2     | The one that `setup` recorded: in the script that was called, then in each script on the `PATH`, then in the usual place |
| 3     | The first one on the `PATH`. It can stand in front of the script, and can be a wrapper that starts the script            |

A script that is not on the `PATH` has no git behind it, because another script and a wrapper that starts this one can stand there. A script of 4.2.0 does not name itself, and a direct call names none, so the first script on the `PATH` then counts for 1. A direct call, such as `exobrain git-save view`, with no script on the `PATH` takes 3 before 2.

#### Scenario: The script stands on the PATH twice

- GIVEN a `PATH` with the folder of the script, a folder with a link to the script, and the folder of git
- WHEN a user runs `git status` and `git reset --hard`
- THEN each one runs once with the exit code of git, and the second one makes one save

#### Scenario: The script is the only git on the PATH

- GIVEN a `PATH` of one folder with a link to the script, and a script that names a real git
- WHEN a user runs `git init`, `git status`, and `git reset --hard`
- THEN each one runs with the exit code of git, and the last one makes one save

#### Scenario: A wrapper starts the script

- GIVEN a wrapper named `git` that starts the script by its full path, alone on the `PATH`, and then in front of the script
- WHEN a user runs `git status` and `git reset --hard` through the wrapper
- THEN the wrapper starts once for each call, and the second call makes one save

Verify: `cargo nextest run -E 'test(automatic_save_run_becomes_git)'`

### `automatic-save:one-line-names-the-save` — One line names the save

Where `run` saved, it MUST print exactly one line on stderr before git starts, and it prints nothing of its own where it did not save.

```text
exobrain git-save: saved 3 changed, 1 new before git reset, as 4f2a91c07b3e in ~/.local/state/exobrain/git-save/foo-1a2b3c4d5e6f.git. See it: exobrain git-save view 4f2a91c07b3e
```

The counts cover all worktrees, and a count of zero stays out. Where `create` makes no new save, because one of the last day holds the state, the line says `already saved` with the id of that save. Where no file differs from `HEAD`, it says `saved the branches, tags, and stashes`. It names the git subcommand and no other argument, because an argument can hold a token. Where the saved project is not the one of the current folder, the command in the line ends with `--of <path>`.

#### Scenario: An argument holds a token

- GIVEN a changed file, and the rule `fetch` in the user file
- WHEN a script runs `git fetch https://user:token@host/x.git`
- THEN stderr holds one line of `exobrain`, and that line does not hold the token

Verify: `cargo nextest run -E 'test(automatic_save_one_line_names_the_save)'`

### `automatic-save:rules-name-the-commands` — Rules name the commands that save

The program MUST save before a command only where the last rule that matches it has no `!` in front.

A rule is a git subcommand or an alias, with optional words after it. The built-in rules come first, then `commands` of the user file, then `commands` of the project. These are the built-in rules:

| Subcommand                                                        | Forms                                                                  |
| ----------------------------------------------------------------- | ---------------------------------------------------------------------- |
| `reset`, `restore`, `checkout`, `switch`, `clean`, `rebase`, `rm` | each form                                                              |
| `branch`                                                          | `-d`, `--delete`, `-D`, `-M`, `-C`, `-f`, `--force`, `--delete-merged` |
| `tag`                                                             | `-d`, `--delete`, `-f`, `--force`                                      |
| `stash`                                                           | `drop`, `clear`, `pop`                                                 |
| `worktree`                                                        | `remove`                                                               |
| `merge`                                                           | `--abort`                                                              |
| `cherry-pick`, `revert`, `am`                                     | `--abort`, `--skip`                                                    |

- The subcommand is the first argument after the options of git itself, such as `-C <path>` and `-c <key>=<value>`.
- A word with no dash stands directly after the subcommand.
- An option can stand anywhere before a `--`, also in a group such as `-rd`, shortened such as `--del`, or with `=<value>`. The short and the long name are two rules.
- In a rule with `!`, an option matches only as it is written, with no group and no short form. So a doubt always saves.
- An alias needs a line of its own, because `run` does not read what the alias stands for.

#### Scenario: An exception meets a group

- GIVEN `commands = ["!clean -n"]`
- WHEN `run` gets `clean -n`, and then `clean -fd -enode_modules`
- THEN the first command makes no save, and the second one makes one

Verify: `cargo nextest run -E 'test(automatic_save_rules_name_the_commands)'`

### `automatic-save:folders-name-the-projects` — Patterns name the projects

The automatic save MUST be on only in a project whose folder the last matching line of `folders` names with no `!` in front.

The folder of a project is the real path of its main checkout, also for a linked worktree. Where git names no main checkout, the git folder takes its place. A pattern has one of these forms:

- A path that starts with `~/` or `/`. It covers that folder and all below it, with a slash at the end or without one. `~` is the real path of the home folder.
- A name with no slash in it, such as `tmp-*`. It covers each folder with that name, at each level, and all below it.

`*`, `?`, `[...]`, `**`, and `\` work as in a `.gitignore`. Unlike there, a later line can take a folder back in below one that is out. With no user file, or no line that matches, the automatic save is off.

#### Scenario: A deeper folder comes back in

- GIVEN `folders = ["~/Projects/", "!~/Projects/_work/", "~/Projects/_work/mine"]`
- WHEN `git reset --hard` runs through the script in `_work/a`, in `_work/mine`, and in a linked worktree of `mine` outside the home folder
- THEN only the last two calls make a save

Verify: `cargo nextest run -E 'test(automatic_save_folders_name_the_projects)'`

### `automatic-save:one-user-file-holds-the-configuration` — One user file holds the configuration

The program MUST read the configuration of the automatic save only from `${XDG_CONFIG_HOME:-$HOME/.config}/exobrain/git-save.toml`.

The file holds `folders`, `commands`, one table `[prune]` that `SPEC-save-prune.md` owns, and one table `[projects."<path>"]` with `commands` and `prune` for each project that needs its own. That path is the real path of the project, starts with `~/` or `/`, and is no pattern. No file inside a repository and no git setting changes a rule, so a clone never switches a save off.

An unknown key, a wrong type, a pattern of another form, and an empty rule are errors with the file and the line. If the file has an error, `run` stops each command that a built-in rule names, with exit code 2, and starts git for every other command. The binary carries one example file, made from the types that read the configuration.

#### Scenario: A key has a typing error

- GIVEN a user file with the key `folder`
- WHEN `git reset --hard` and `git status` run through the script
- THEN the first one exits 2 and names the file, the line, and the key, and the second one runs

Verify: `cargo nextest run -E 'test(automatic_save_one_user_file_holds_the_configuration)'`

### `automatic-save:config-shows-what-is-in-use` — config shows what is in use

`exobrain git-save config` MUST print each value that `run` and `prune` use in the current project, with its level and its origin, from the loader of `run`.

Each value is one line with tabs between the level, the origin, and `key=value`, by [Configuration inspection](../../programming/cli-design/14-config-inspection.md). The level is `default`, `user`, or `project`. The order is the order in which the values apply. Of a value of `prune`, such as `prune.keep=10`, it prints only the one that counts. Two lines follow:

- `automatic-save`, then `on` or `off`, then the line of `folders` that decides, or `-`
- `git`, then `script` or `direct`, then the path of the `git` that the `PATH` finds first

`--json` prints `schema_version`, `context`, `settings`, `automatic_save` with `on`, `value`, `origin`, and `line`, and `git` with `script` and `path`. `config` changes nothing. Outside a repository, it prints the values with no project.

#### Scenario: Another git stands in front

- GIVEN a project below a folder of `folders`, and a `PATH` with another `git` in front of the script
- WHEN a user runs `exobrain git-save config`
- THEN the output says that the automatic save is on, and that `git` does not lead to the script

Verify: `cargo nextest run -E 'test(automatic_save_config_shows_what_is_in_use)'`

### `automatic-save:setup-switches-it-on` — setup switches the automatic save on

`exobrain git-save setup` MUST show each change and make it only after a yes or with `--yes`.

`--folder <path>` names a folder of projects, and `setup` takes its real path. `--local` names the current project. With neither, `setup` asks for the folder. Without a terminal, a missing answer is an error that names the option. `--dry-run` only shows the changes. `setup` does this work:

1. It writes the script to `${XDG_DATA_HOME:-$HOME/.local/share}/exobrain/git-save/bin/git`. The script calls `exobrain` by the full path that the `PATH` finds, with no link resolved, so a project with an older `exobrain` does not break git. If that path is directly in the Nix store, `setup` exits 2 and changes nothing, because a clean-up can delete the path. If `exobrain` is gone later, the script exits 127 and names itself as the file to delete. The script also records a real git, with no link resolved: the first of the order in `automatic-save:run-becomes-git`. Where the script is on the `PATH`, a git in front of it never counts, because it can be a wrapper that starts the script. A git directly in the Nix store does not count either. If no git is left, `setup` records none, says so in one line on stderr, and still does the rest.
2. It writes the user file only where none exists.
3. It writes the list of created files and the uninstall script, as [`SPEC-uninstall.md`](./SPEC-uninstall.md) states. If an edited uninstall script stays, `setup` exits 1.
4. It prints the line that puts the folder of the script first on the `PATH`. It changes no profile of a shell.

Where the user file exists, `setup` leaves it as it is. If it already switches the save on for the folder, `setup` exits 0. If not, `setup` prints the exact lines to add and exits 1. A second run with the same answer changes no file. If a change fails, `setup` exits 2, the changes before it stay, and a second run makes the others. `--json` prints `schema_version`, `dry_run`, `on`, `changed`, `lines`, and `kept`. `on` says whether the user file switches the save on for the folder of the call, or with `--remove` and no `--local`, for any folder. An entry of `changed` holds `path` and `action`, which is `write`, `delete`, or `move`. With `move`, it also holds the new path in `to`. `lines` holds the lines to add or to take out. `kept` holds the `path` and the `reason` of each file that stays and needs a look: an edited uninstall script, a user file with an error, or a file in place of the script `git` that `setup` did not write. Without `--json`, stderr names such a file.

#### Scenario: Another program owns the user file

- GIVEN a user file that is a link to a read-only file and names the folder, and then one where a later `!` line takes the folder out
- WHEN a program runs `exobrain git-save setup --folder <path> --yes` in each case
- THEN the script is there, the user file has the same bytes, and the exit codes are 0 and 1

Verify: `cargo nextest run -E 'test(automatic_save_setup_switches_it_on)'`

### `automatic-save:remove-takes-back-only-its-own` — remove takes back only its own

`exobrain git-save setup --remove` MUST take away only the script and an unchanged user file that `setup` wrote.

The first line of a file that `setup` writes holds the checksum of the rest, so an edit shows. The program deletes no file with another content, and prints the lines to take out of it. It then deletes the folders with its own name where they are empty. With `--local`, it takes back only the current project, and the script stays where the user file names another folder. If a line for a folder above the project still switches the save on there, the output says so, names that line, and prints the `!` line to add. If the user file has an error, the script still goes, and the output says that it cannot name the lines of the file. No save is deleted.

#### Scenario: The user edited the file

- GIVEN a `setup` that wrote both files, and an edit of the user file
- WHEN a user runs `exobrain git-save setup --remove --yes`
- THEN the script is gone, the user file stays, and the output names its lines

Verify: `cargo nextest run -E 'test(automatic_save_remove_takes_back_only_its_own)'`

### `automatic-save:an-edited-script-moves` — An edited script moves

When `setup` or `setup --remove` replaces or takes away an edited script, it MUST first move the text to a free name in `${XDG_STATE_HOME:-$HOME/.local/state}/exobrain/`.

The script cannot stay in its place: once `exobrain` is gone, it stops each git call. The name is `edited-git`, or `edited-git-2` and so on where that one exists, and the file is not executable. The output names it. The program writes a copy and makes sure that the copy is complete. Only then does `setup --remove` delete the script, and `setup` replace it with a rename, so each call of git finds a script. If a step fails, the command exits 2, and the script stays as it is.

A script is unedited if it equals a text that a release wrote for the paths that stand in it. So a script of an older release, or one with another path of `exobrain` or of git, goes with no copy. A file without the mark of `setup` belongs to another program. `setup` then stops. `setup --remove` leaves the file, names it, and exits 0.

#### Scenario: A host runs setup at each update

- GIVEN an unedited script with the old path of `exobrain`, and then one where the user added a line
- WHEN `exobrain git-save setup` runs in each case
- THEN each one is replaced, and only the second one leaves a copy with that line

Verify: `cargo nextest run -E 'test(automatic_save_an_edited_script_moves)'`

### `automatic-save:help-states-the-limits` — The help states what passes around the script

The help of `exobrain git-save run` MUST name each way past the automatic save:

- a program that uses a git library, brings its own git, or calls git by its full path
- a command that git itself starts, because git puts its own program folder first
- another `git` in front of the script on the `PATH`, such as one of a development shell
- an alias with no line in `commands`
- a command that only a line of the user file names, while that file has an error
- a line in the user file with a path through a link, because only the real path of a folder matches
- a command that is no git command, such as `rm -rf`

The help MUST also name the call that hangs: another wrapper named `git` stands behind the script and starts `git` by its name or the script by its path, so the two start each other without end.

#### Scenario: A user relies on an alias

- GIVEN the alias `undo` for `reset --hard`, and no line for it
- WHEN a user reads `exobrain git-save run --help`
- THEN the help says that an alias needs a line in `commands`

Verify: `cargo nextest run -E 'test(automatic_save_help_states_the_limits)'`
