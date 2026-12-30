---
name: exobrain-git-save-setup
description: Guides a user through the setup of the automatic git save, where exobrain git-save makes a save before each git command that can lose work. Asks for the folder of all projects or for one project, asks about exceptions, makes each change after a yes, and proves the result. Also changes the rules later and takes the setup back. Use when asked to set up, switch on, check, change, or remove the automatic git save, to exclude a folder or a git command from it, or to find out why a git command made no save or did not run. Triggers include git-save, git-save setup, git-save.toml, automatic save, save before git reset, and lost uncommitted work.
license: MIT
compatibility: Needs the exobrain CLI and git. Writes a script named git and one user file, and changes the PATH in the profile of the shell, each one after a yes.
---

# exobrain-git-save-setup

Help the user switch on one thing: a save of the whole work, before each git command that can lose some of it. A script named `git` stands in front of git on the `PATH`. The user file `git-save.toml` says in which folders and for which commands it saves.

Read `exobrain git-save setup --help` and `exobrain git-save run --help` first. They hold the exit codes and the limits.

## Rules

1. Show each change, with the path of the file, and wait for a yes. The order that started the run is not that yes.
2. Run `readlink -f` on a file of the user before you change it. A result under `/nix/store/` means that a configuration manager owns the file. Ask for its source, change the source, and never the link. The user activates it.
3. Prove the result with `config` and `run --dry-run`. Never run a command that loses work as a proof.

## Set up

1. Run `exobrain git-save config`. It shows what is in use now, and changes nothing.
2. Ask where the save must be on: in the folder of all projects, such as `~/Projects`, or only in the current project. Recommend the folder, because a new project is then covered too.
3. Ask for exceptions:
   - a folder below it that gets no save, such as one with very large files
   - a built-in command that gets no save, from the list that `config` prints
   - a command or an alias that must get one. An alias needs its own line. `git config --name-only --get-regexp '^alias\.'` names the aliases.
4. Run `exobrain git-save setup --folder <path> --dry-run`, or `--local` in place of `--folder <path>`. Show the output. After the yes, run it again with `--yes` in place of `--dry-run`.
5. If the exit code is 1, a user file exists and does not switch the save on. Add the lines that the command printed, after a yes.
6. Add each exception to the user file, after a yes. A `!` in front makes an exception, and the last line that matches wins:

   ```toml
   folders = ["~/Projects/", "!~/Projects/videos/"]
   commands = ["undo", "!switch"]
   ```

7. Add the line for the `PATH` that `setup` printed to the profile of the shell, after a yes. It stands after each other line that changes the `PATH`. The user then opens a new shell.

## Prove it

Run these commands in a new shell, in a project that must get a save:

1. `exobrain git-save config`: the line `automatic-save` says `on`, and the line `git` says `script`. If it says `direct`, another folder stands in front on the `PATH`. Find out which file puts it there.
2. `exobrain git-save run --dry-run -- reset --hard`: it says that the command saves, and names the rule.
3. The same command for each exception: it says that the command does not save.

## Take it back

1. Run `exobrain git-save setup --remove --dry-run`, and show the output. After the yes, run it with `--yes` in place of `--dry-run`. With `--local`, only the current project goes.
2. Make the edits that the command names, after a yes: in the user file, and in the profile of the shell. With `--local`, it can name a line to add, because a line for a folder above the project keeps the save on there.

No save is deleted. `exobrain git-save list` still shows them.

## Report

```text
On in: <each folder>
Exceptions: <each line, or none>
Changed: <each file, and what changed>
Declined: <each change that the user refused, or none>
Proved: <what config and run --dry-run said>
Still the user's: <each command or step, or none>
Limit: a git that a program calls by its full path makes no save. `exobrain git-save run --help` names every way past it.
```
