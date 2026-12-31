---
name: exobrain-git-save-setup
description: Guides a user through the setup of the automatic git save, where exobrain git-save makes a save before each git command that can lose work. Asks for the folder of all projects or for one project, asks about exceptions, makes each change after a yes, and proves the result. Also changes the rules later, removes the git rules of a coding agent that the save makes unnecessary, plans how exobrain git-save prune deletes old saves on a schedule, and takes the setup back. Use when asked to set up, switch on, check, change, or remove the automatic git save, to loosen the git deny rules of a coding agent, to delete old saves or free their space, to exclude a folder or a git command from it, or to find out why a git command made no save or did not run. Triggers include git-save, git-save setup, git-save prune, git-save.toml, automatic save, save before git reset, and lost uncommitted work.
license: MIT
compatibility: Needs the exobrain CLI and git. Writes a script named git and one user file, and changes the PATH in the profile of the shell. A schedule adds two files of systemd. It can change the rules of a coding agent. Each change needs a yes.
---

# exobrain-git-save-setup

Help the user switch on one thing: a save of the whole work, before each git command that can lose some of it. A script named `git` stands in front of git on the `PATH`. The user file `git-save.toml` says in which folders and for which commands it saves.

Read `exobrain git-save setup --help` and `exobrain git-save run --help` first. They hold the exit codes and the limits.

## Rules

1. Show each change, with the path of the file, and wait for a yes. The order that started the run is not that yes.
2. Run `readlink -f` on a file of the user before you change it. A result under `/nix/store/` means that a configuration manager owns the file. Ask for its source, change the source, and never the link. The user activates it.
3. Prove the result with `exobrain config` and `exobrain git-save run --dry-run`. Never run a command that loses work as a proof.

## Set up

1. Run `exobrain config`. It shows what is in use now, and changes nothing.
2. Ask where the save must be on: in the folder of all projects, such as `~/Projects`, or only in the current project. Recommend the folder, because a new project is then covered too.
3. Ask for exceptions:
   - a folder below it that gets no save, such as one with very large files
   - a built-in command that gets no save, from the list that `exobrain config` prints
   - a command or an alias that must get one. An alias needs its own line. `git config --name-only --get-regexp '^alias\.'` names the aliases.
4. Run `exobrain git-save setup --folder <path> --dry-run`, or `--local` in place of `--folder <path>`. Show the output. After the yes, run it again with `--yes` in place of `--dry-run`.
5. If the exit code is 1, a user file exists and does not switch the save on. Add the lines that the command printed, after a yes.
6. Add each exception to the user file, after a yes. A `!` in front makes an exception, and the last line that matches wins:

   ```toml
   folders = ["~/Projects/", "!~/Projects/videos/"]
   commands = ["undo", "!switch"]
   ```

7. Add the line for the `PATH` that `setup` printed to the profile of the shell, after a yes. It stands after each other line that changes the `PATH`. The user then opens a new shell.
8. Tell the user to run the `setup` of step 4 again after each update of `exobrain`, because the script changes only then.

## Prove it

Run these commands in a new shell, in a project that must get a save:

1. `exobrain config`: the line `automatic-save` says `on`, and the line `git` says `script`. If it says `direct`, another folder stands in front on the `PATH`. Find out which file puts it there.
2. `exobrain git-save run --dry-run -- reset --hard`: it says that the command saves, and names the rule.
3. The same command for each exception: it says that the command does not save.

## Loosen the git rules of a coding agent

With the save in place, an agent needs fewer rules against git commands. Offer this only after the proof.

1. Read `$EXOBRAIN_TECH/programming/agent-integration/git-safeguard.md`, the section "The recommendation". It says which rules go and which ones stay. Read it at the tag `v<version>`, where `<version>` comes from `exobrain --version`. With a checkout, run `git -C "$EXOBRAIN_TECH" show <tag>:<path>`. Otherwise run `gh api "repos/gubasso/exobrain-tech/contents/<path>?ref=<tag>" -H 'Accept: application/vnd.github.raw'`. If the tag does not hold that section, stop, and change no rule.
2. Ask which agents the user runs. In a session of each one, in a project that must get a save, run the first two commands of "Prove it". If one of them fails there, change no rule of that agent.
3. Find each rule against a git command, in the configuration of the user and of the project: a deny rule, an ask rule, a hook, and a line in an instruction file. The documentation of the agent names the files.
4. Show one table with each rule, its file, and one of three results from the page:
   - Remove: a built-in rule names the command, no `!` line switches it off, and the page keeps no form of it. `exobrain config` prints the rules in use.
   - Keep: the page keeps it. If the rule covers more than the page keeps, propose the smaller rule only where the agent can match it.
   - Leave: neither list names the command.
5. State the losses that stay, from point 3 of the recommendation and from the section "What a save holds" of the page. Then change each rule only after a yes for that rule. If the agent refuses a change of its own configuration, show the edit, and the user makes it.

## Delete old saves

The saves only grow. When the automatic save works, offer to delete the old ones on a schedule. A deleted save does not come back.

1. Run `exobrain git-save prune --all --dry-run`, and show the output. It names each project, how many saves go, and about how much space gets free. It deletes nothing.
2. Ask if the policy is right. Without a table `[prune]`, a save goes if it is at least 30 days old and none of the 10 newest ones of its project. Write another policy to the user file, after a yes:

   ```toml
   [prune]
   older_than = "8w"
   keep = 20

   [projects."~/Projects/foo".prune]
   keep = 50
   ```

3. Ask about each project that the output calls gone. It can have moved, or its disk is not connected. `gone = true` in `[prune]` deletes the saves of each gone project once they are old, and `gone = false` in the table of one project protects it.
4. After a change, run step 1 again. Propose a schedule only when the user agrees with that plan.
5. Propose a weekly call of `exobrain git-save prune --all --yes`. With systemd, it needs two files in `~/.config/systemd/user/`. Show both, and write them after a yes. `command -v exobrain` prints the path:

   ```ini
   # exobrain-git-save-prune.service
   [Service]
   Type=oneshot
   ExecStart=<path of exobrain> git-save prune --all --yes
   ```

   ```ini
   # exobrain-git-save-prune.timer
   [Timer]
   OnCalendar=weekly
   Persistent=true

   [Install]
   WantedBy=timers.target
   ```

   The service does not read the profile of the shell. If git is in a folder that only the profile adds to the `PATH`, or if the profile sets `XDG_CONFIG_HOME` or `XDG_STATE_HOME`, add a line `Environment=` with the same value for each. Another scheduler, such as cron, takes the same call.
6. Run `systemctl --user daemon-reload` and `systemctl --user enable --now exobrain-git-save-prune.timer`, after a yes.
7. Show the user how to look at it: `systemctl --user list-timers exobrain-git-save-prune.timer` prints the next start, and `journalctl --user -u exobrain-git-save-prune.service` prints the result of each run.

## Take it back

1. Run `exobrain git-save setup --remove --dry-run`, and show the output. After the yes, run it with `--yes` in place of `--dry-run`. With `--local`, only the current project goes.
2. Make the edits that the command names, after a yes: in the user file, and in the profile of the shell. With `--local`, it can name a line to add, because a line for a folder above the project keeps the save on there.
3. If a schedule exists, stop it after a yes: `systemctl --user disable --now exobrain-git-save-prune.timer`. Then delete its two files.

No save is deleted. `exobrain git-save list` still shows them.

If the user wants to remove exobrain itself, first do steps 2 and 3. Then the user runs `bash "${XDG_DATA_HOME:-$HOME/.local/share}/exobrain/uninstall.sh"` in a terminal. It shows its plan, asks once, and removes the script `git`, the skills, and the program. The saves stay there too. To delete the saves of every project for good, the user first runs `exobrain uninstall --delete-saves`. It also removes the script `git` and the skills. Never run it yourself.

## Report

```text
On in: <each folder>
Exceptions: <each line, or none>
Changed: <each file, and what changed>
Git rules of the agent: <removed, kept, and left, or not asked>
Schedule: <the policy and the next start, or none>
Declined: <each change that the user refused, or none>
Proved: <what exobrain config and exobrain git-save run --dry-run said>
Still the user's: <each command or step, or none>
Limit: a git that a program calls by its full path makes no save. `exobrain git-save run --help` names every way past it.
```
