# 15 — Install, update, and uninstall

A package manager removes only the files of its package. This chapter is for each program that also creates files outside its package, such as agent skills, systemd units, or completions. The program records what it creates, and one script removes all of it, the program included. [`uninstall.sh`](./templates/uninstall/uninstall.sh) is the template of that script.

## What each program gives

| Part                                   | Contract                                                                        |
| -------------------------------------- | ------------------------------------------------------------------------------- |
| `<name> uninstall --yes`               | Asks nothing, removes what the program created, leaves the program, and exits 0 |
| `$XDG_STATE_HOME/<name>/created-files` | The list of every created file, in the form of `sha256sum`                      |
| `$XDG_DATA_HOME/<name>/uninstall.sh`   | The uninstall script, which the list names too                                  |

## The list of created files

The program writes one list of every file that it creates, in `$XDG_STATE_HOME/<name>/created-files`. Where the variable is not set, the folder is `~/.local/state`. The list has the form of `sha256sum`: the checksum, two spaces, and the full path.

```text
9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08  /home/user/.claude/skills/demo-setup/SKILL.md
```

These rules bind the program:

- One list holds everything, the skills and the uninstall script included. With two lists, each new skill makes the second one wrong.
- The list stands in the state folder. A sandbox usually closes that folder, so an agent cannot change the list.
- The list names no file that the setup created for the user to write in. An empty file there still has its first checksum, and it can already belong to the user.
- An update that finds an edited file keeps the file and its old checksum. The file then never counts as unedited.
- The program writes the list whole, through a temporary file and a rename.

A program that lands only skills can carry a record of its own format, as [Skills follow the install scope](../agent-integration/skills-follow-the-install-scope.md) states. The uninstall script reads only `created-files`, so a program that carries the script writes that list too.

## The removal command

The program has the command `<name> uninstall`. It stops the services of the program and deletes the files that the list proves. It does not remove the program, the list, or the script. Without `--yes`, it names what it stops and deletes, and it asks. With `--yes`, it asks nothing. The script always calls it with `--yes`, because the program knows best how to stop itself.

The script expects the exit code 0. With another one, it prints one line and goes on with the list. If the program is already gone, it works from the list alone.

## The uninstall script

The binary carries the template. At install, it writes its own name in the line `name=` and puts the result in `$XDG_DATA_HOME/<name>/uninstall.sh`, by default below `~/.local/share`. Only that line differs between two programs. The recipe `just uninstall` of the project calls the installed script, so the steps stand in one place.

End each agent session before you run the script. A small gap stays between the last look at a file and its delete, and a running session can use that gap. The script prints this and does not look for open sessions.

The script shows the whole plan, asks once, and then works in this order:

1. It runs the removal command of the program.
2. It disables each systemd unit of the list, the services last. A path unit that still watches can see the removal and start its service again.
3. It deletes the files of the list. If it deleted a unit file, it runs `systemctl --user daemon-reload`.
4. It removes the program with the tool that installed it.
5. It deletes the list and itself.

The list is input, not truth. The script deletes a path only if all of this is true:

- The path is a plain file, and its checksum is right.
- The real folder of the file is below the home folder.
- No link stands in place of the file, or of a folder with the name `<name>` or `<name>-...`.

The script looks again directly before each delete, and the real path must be the one that the plan showed. It deletes a folder only if the folder is empty and carries the name of the program.

The other folders on the way can be links, because many users link `~/.config` or the skills folder of an agent into a dotfiles folder. A developer who links `~/.claude/skills/<name>-setup` to its source keeps the source.

Each other file of the list stays, and the script names it. Before the question, the plan calls such a file `open` where the command of the program runs first. That command has its own rules and can delete the file. Where the script works alone, the plan calls it `keep`.

A unit file that the user changed stays too, but the script stops and disables its unit. Without the program, that service has no use.

If the list is missing, empty, broken, or not readable, the script deletes nothing. It names the list, the script, and the program.

### How it finds the source of the program

| What the script finds                                                          | What it does                                                   |
| ------------------------------------------------------------------------------ | -------------------------------------------------------------- |
| `cargo install --list` names the program                                       | Runs `cargo uninstall`                                         |
| The receipt of the shell installer names the folder of the program             | Deletes the program and the receipt                            |
| A Nix profile holds the store path of the program                              | Runs `nix profile remove`                                      |
| The program is in a profile of `nix-env`                                       | Keeps the program, and names the command `nix-env --uninstall` |
| The program is in the Nix store, and no entry of the profile is its store path | Keeps the program, and names the entry of the configuration    |
| Nothing of these                                                               | Keeps the program, and prints its path                         |

The receipt of the shell installer holds no checksum, so the script deletes that program without one. This is safe enough: the receipt names exactly this program, its folder agrees, the path is a plain file below the home folder, and the plan shows it before the question. The installer can also write a line in the shell profile that reads a file of the installer. That file therefore stays, and the script names it. The layout `flat` puts `env.sh` and `env.fish` beside the receipt. The other layouts, and older installers, put `env` and `env.fish` in the folder of the installation.

A profile of `nix-env` is a limit. `nix profile remove` converts such a profile, and `nix-env` then refuses it, so the script leaves the removal to the user.

`rk method setup` names the publishers of a release, and so the sources that a project needs. A new publisher needs a new row here and a new case in the test of the template.

The script starts every other program in the folder `/`. A project can hold a file that chooses what `cargo` runs, and `cargo` looks for it from the current folder upward. The script finds each package manager on the `PATH` of the user and prints its full path before the question. It has no other protection from a `PATH` that a project changed, so read that path before you answer.

The configuration and the other state of the user stay, such as stored login tokens. The script names the configuration, state, and data folders at the end, because no list names what the user or the program stored there.

## A service after an update

A program with a service restarts it after an update. The kernel reports the change of the program file to a path unit of systemd, so nothing polls. Three user units do it.

The service starts the path unit, and it starts only where the program file exists:

```ini
# demo.service
[Unit]
ConditionFileIsExecutable=%h/.cargo/bin/demo
Wants=demo.path

[Service]
ExecStart=%h/.cargo/bin/demo service run
```

The path unit stops and starts together with the service:

```ini
# demo.path
[Unit]
PartOf=demo.service

[Path]
PathChanged=%h/.cargo/bin/demo
Unit=demo-restart.service
```

A oneshot unit restarts the service. A path unit only starts its unit, and a start changes nothing where the service already runs:

```ini
# demo-restart.service
[Service]
Type=oneshot
ExecStart=%h/.cargo/bin/demo service restart
```

The new service then updates the skills once, at its start.

The kernel refuses to write into a running compiled program and reports "Text file busy". An update that writes in place is therefore real only for a script. An installer replaces a compiled program with a rename.

Install no such trigger for a program file that an agent can write, such as `target/debug/demo` in a project. The service runs that file again after each change, so the agent chooses what runs outside its sandbox.
