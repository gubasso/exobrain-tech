# 15 — Install, update, and uninstall

A package manager removes only the files of its package. This chapter is for each program that also creates files outside its package, such as agent skills, systemd units, or completions. The program records what it creates, and one script removes all of it, the program included. [`uninstall.sh`](./templates/uninstall/uninstall.sh) is the template of that script.

## What each program gives

| Part                                   | Contract                                                                                                       |
| -------------------------------------- | -------------------------------------------------------------------------------------------------------------- |
| `<name> uninstall --yes`               | Asks nothing, removes what the program created, leaves the program, and exits 0, or 3 if the program must stay |
| `$XDG_STATE_HOME/<name>/created-files` | The list of every created file, in the form of `sha256sum`                                                     |
| `$XDG_DATA_HOME/<name>/uninstall.sh`   | The uninstall script, which the list names too                                                                 |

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

The program has the command `<name> uninstall`. It stops the services of the program and deletes the files that the list proves. It can also delete secrets that the program itself stored. It does not remove the program, the list, or the script. Without `--yes`, it names what it stops and deletes, such secrets included, and it asks. With `--yes`, it asks nothing. The script always calls it with `--yes`, because the program knows best how to stop itself.

The script expects the exit code 0, also where the files are gone already, because a second run calls the command again. With another one except 3, it prints one line and goes on with the list. If the program is already gone, it works from the list alone.

Exit code 3 means that the program must stay. A program needs it where a file that calls the program cannot go, such as a wrapper that stands in front of another command. The program removes that file first, so that nothing is gone at this point, and it prints the reason. The script then says that nothing was removed, and stops with exit code 1.

## The uninstall script

The binary carries the template. At install, it writes its own name in the line `name=` and puts the result in `$XDG_DATA_HOME/<name>/uninstall.sh`, by default below `~/.local/share`. Only that line differs between two programs. The recipe `just uninstall` of the project calls the installed script, so the steps stand in one place.

End each agent session before you run the script. A small gap stays between the last look at a file and its delete, and a running session can use that gap. The script prints this and does not look for open sessions.

The script shows the whole plan, asks once, and then works in this order:

1. It runs the removal command of the program.
2. It disables each systemd unit of the list, the services last. A path unit that still watches can see the removal and start its service again. If `systemctl` cannot stop a unit, the script stops with exit code 1.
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

A unit file that the user changed stays too, and so does one outside the home folder, but the script stops and disables its unit. Without the program, that service has no use. `systemctl disable` also removes a link that stands in place of a unit file. The target of the link stays.

If `systemctl` fails for a unit, the script still tries the others and then stops. It deletes nothing itself, because a service can run on with nothing left to stop it. The message names each unit that did not stop, and two ways out:

- Stop the service, and run the script again.
- If systemd does not run there, delete the named unit file, and run the script again.

On a host with no `systemctl`, the script prints a line for each unit and goes on.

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

The script starts every other program in the folder `/`. A project can hold a file that chooses what `cargo` runs, and `cargo` looks for it from the current folder upward. To find the source, it runs `cargo` and `nix` from the `PATH` of the user before the question, and prints their full paths. So it has no protection from a `PATH` that somebody changed, and neither has any other command of the user.

What is left of the configuration and the other state of the user stays, such as stored login tokens. The script names the configuration, state, and data folders at the end, because no list names what the user or the program stored there.

## A service after an update

A program with a service restarts it after an update. The kernel reports the change of the program file to a path unit of systemd, so nothing polls. Three user units do it.

The service starts the path unit:

```ini
# demo.service
[Unit]
Wants=demo.path

[Service]
ExecStart=%h/.cargo/bin/demo service run
Restart=on-failure
```

The path unit stops and starts together with the service, so a service that the user stopped stays stopped:

```ini
# demo.path
[Unit]
PartOf=demo.service
StartLimitIntervalSec=0

[Path]
PathChanged=%h/.cargo/bin/demo
Unit=demo-restart.service
```

Through `PartOf=`, each automatic restart of the service also restarts the path unit, and systemd counts each one. With its default start limit, the path unit fails after a bad program and watches nothing. `StartLimitIntervalSec=0` turns that limit off. The service keeps its own start limit, so nothing tries without end.

A oneshot unit restarts the service. A path unit only starts its unit, and a start changes nothing where the service already runs:

```ini
# demo-restart.service
[Service]
Type=oneshot
ExecStart=%h/.cargo/bin/demo service restart
```

`<name> service restart` runs `systemctl --user reset-failed` for all three units in one call. Then it restarts the service, also where `reset-failed` fails. After too many failed starts, systemd refuses each new start until its start limit ends. `reset-failed` clears that limit, so a good program starts directly after a bad one. A missing program file is a failed start like a bad file. When the file comes back, the path unit restarts the service.

The path unit sees a file that a rename replaces and a file that is written in place. By their source, `cargo install` and the shell installer use a rename.

The path unit does not see a link that gets a new target. A Nix profile updates a program that way. After such an update, the user runs `<name> service restart`, or their Nix configuration restarts the service.

The new service then updates the skills once, at its start. The service never writes its own program file, because each such change restarts it again.

If an agent can write the program file, such as `target/debug/demo` in a project, the agent chooses what the service runs outside its sandbox: at the next start, and with this trigger after each change. The guide of the program names this, and tells the user to install a copy that no agent can write.
