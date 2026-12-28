# 14 — Configuration inspection

A CLI merges its configuration from several levels, as [03 — Config precedence](./03-config-precedence.md) states: the defaults, the user file, the project file, the environment, and the flags. This chapter states the commands that show the result. A person or an agent reads which value is in use, which level set it, and which other values are available.

## Which commands a CLI needs

The size of the configuration decides. An element that discriminates nothing does not exist, as [08 — Naming and documentation](./08-naming-and-docs.md#does-the-element-exist-at-all) states.

| The CLI has                                                                                       | It carries                                                      |
| ------------------------------------------------------------------------------------------------- | --------------------------------------------------------------- |
| Several configuration files, or many settings                                                     | The full set of commands below                                  |
| One configuration file and few settings                                                           | One bare `config` command that prints what `config list` prints |
| No configuration file and a few variables, and a `doctor` that already reports what a person asks | No configuration command                                        |

A `config` command in the last case only looks complete. It repeats what `doctor` prints, and the project must then test it and keep it working. If `doctor` does not report a variable that a person asks about, add that variable to `doctor`.

The CLI moves up one row when it gains its first configuration file, or its first setting that two levels above the default can set. "Which level won?" is then a real question.

## The commands

| The user asks                                  | Command                               |
| ---------------------------------------------- | ------------------------------------- |
| Which values are in use in this context?       | `<app> config list`                   |
| What is the value of this setting?             | `<app> config get <key>`              |
| Which levels set it, and which value won?      | `<app> config get <key> --all-levels` |
| Which settings exist, and what do they accept? | `<app> config options [<key>]`        |
| Is the configuration of this context correct?  | `<app> doctor config`                 |

These rules bind every one of them:

- Each command only reads. The user owns the file, as [Configuration and state ownership](../design-decisions/config-state-ownership/README.md) states, so the set has no `config set`.
- Each command has `--json`.
- No command prints a secret, in any form of its output. It prints that the secret is set, and where from. The configuration type marks the setting as a secret, so no command keeps its own list of secret names. A parser error can quote the wrong value or its source line, so build the message from the key and the expected type.
- `config list`, `config get`, and `doctor config` call the loader of the program itself. A second resolver can disagree with the program, and then the command reports a value that nothing uses.

### The context

The context is the set of user and project settings that apply. By default, it is the context of the current folder.

Project settings live in a file inside the project, or in a table for that project in the user's own file. With the table, a file in a repository changes nothing. The level of these settings is `project` in both cases, and the flags select the settings, not the place that holds them.

- `--general` applies no project settings, also where the user file holds a table for the current project.
- `--project <name>` applies the settings of that project.
- A CLI with another kind of context, such as a service or a profile, adds one flag for each kind.

`config list`, `config get`, and `doctor config` take the same context flags. `config options` takes none, because the settings that exist do not depend on the folder.

A flag of another command is in no context. `pigeon sync --timeout-secs 5` sets the timeout of that one call, and `pigeon config list` does not see it.

### The output of `config list` and `config get`

Each line holds three fields with a tab between them: the level, the origin, and `key=value`. `git config --list --show-scope --show-origin` is the model for the level and the file. The level is always there, and so is the file where a file holds the value. The line is there where the parser of the program gives it.

| Level     | Origin                                                                                                                            |
| --------- | --------------------------------------------------------------------------------------------------------------------------------- |
| `flag`    | The name of the flag                                                                                                              |
| `env`     | The name of the variable                                                                                                          |
| `project` | The path of the file that holds the project settings, then `:` and the line                                                       |
| `user`    | The path of the file, then `:` and the line                                                                                       |
| `default` | `-` for a default inside the program. The path of the file, then `:` and the line, for a default that a file of the program holds |

- If the parser gives no line, the origin holds the path alone. Do not add a second resolver to find the line. A program gets the line from a parser that keeps the span of each key, as [the Rust configuration page](../../languages/rust/cli-spec/05-config.md) shows.
- A program can ship its defaults in a file, such as a catalog, and let the user replace that file. The level of such a value stays `default`, and the origin is the file that the program read. That file holds no secret.
- Where the user file holds the project settings, the levels `user` and `project` have the same file as origin. The level tells them apart.
- A value prints as a TOML value, so a string carries its quotes. A secret prints as `<set>`, with no quotes.
- `config list` prints one line for each setting. The order is the order of `config options`.
- `config get <key>` prints the line of that setting.
- `config get <key> --all-levels` prints one line for each level that sets the key, the highest level first. The first line is the value in use.
- A setting with no value and no default prints as `<unset>`, with the level `default` and the origin `-`. A reader can then tell a secret that is set from one that is not.
- An unknown key is a usage error, and the message names `config options`.

`--json` prints one object with at least these keys:

| Key              | Holds                                                                                                                                                                                                                   |
| ---------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `schema_version` | The version of this form, as [05 — Designing for LLM agents](./05-designing-for-llm-agents.md#22-machine-readable-output-everywhere) asks                                                                               |
| `context`        | An object whose key `project` holds the root of the project whose settings apply, or `null` where none applies, as with `--general`. The root is the folder of the project, also where the user file holds its settings |
| `settings`       | One object for each setting line of the plain output, in the same order                                                                                                                                                 |

Each object in `settings` has at least these six keys: `key`, `value`, `secret`, `level`, `origin`, and `line`. None of the six is ever left out. These cases hold `null`:

- `value`, for a secret and for a setting with no value. A secret has `secret` as `true`, and it is set when its level is not `default`.
- `origin`, for a default inside the program and for a setting with no value.
- `line`, where the origin is not a file or the parser gives no line.

### What a CLI can add

A CLI can add its own keys to each JSON object of these commands, and its own lines after the settings, such as the variables of a session. An added line starts with a word that is not the name of a level.

- Never rename, remove, or change the meaning of a key that this chapter names.
- A reader ignores a key or a line that it does not know. An added key therefore leaves `schema_version` as it is.

### The output of `config options`

`config options` prints one line for each setting, with a tab between the fields: the key, the type, the accepted values, the default, and the meaning. An empty field prints as `-`. With a key, it prints that setting only. `--json` prints one object with `schema_version` and the key `options`, which holds one object for each setting, with the keys `key`, `type`, `accepted`, `default`, `description`, and `secret`.

The configuration types own all five, as they own the example file in [12 — Config generation from types](./12-config-generation-from-types.md). Embed the generated JSON Schema in the binary as a file, and let the command read it. The generator and its schema library then stay out of the binary. The one exception is a default that a file of the program holds: the command reads that default through the loader.

### The output of `doctor config`

`doctor config` runs the configuration category of the full `doctor`, with the same probes, as [06 — Preflight and health checks](./06-preflight-and-health-checks.md#4-one-source-of-truth) states. It prints the context, the configuration in use, and each problem with its next step. `--json` prints the object of `config list` with one more key, `problems`. Each problem holds `origin`, `line`, `message`, and `next`. With a problem, the command exits with the code for a bad configuration, 78, as [02 — Error messages](./02-error-messages.md#exit-codes--bsd-sysexits) states.

It also runs when the configuration is broken, because the user needs it then. `config list`, `config get`, and each command that needs the configuration refuse to start in that state, and their error names `doctor config`. `doctor config` prints the values that it can still read, and says that no command uses them.

## Worked example: `pigeon`

`pigeon` sends messages. It has two configuration files, and one secret that comes from the environment.

The user file, `/home/user/.config/pigeon/config.toml`:

```toml
endpoint = "https://roost.example.com"
timeout_secs = 45

[log]
format = "text"
```

The project file, `/home/user/work/aviary/.pigeon/config.toml`:

```toml
timeout_secs = 60
```

The environment holds `PIGEON_TOKEN`. The setting `retries` has the default 3, and no file and no variable sets it.

### Which values are in use here

```text
$ cd /home/user/work/aviary
$ pigeon config list
user	/home/user/.config/pigeon/config.toml:1	endpoint="https://roost.example.com"
project	/home/user/work/aviary/.pigeon/config.toml:1	timeout_secs=60
default	-	retries=3
user	/home/user/.config/pigeon/config.toml:5	log.format="text"
env	PIGEON_TOKEN	token=<set>
```

The same answer for a program:

```text
$ pigeon config list --json
```

```json
{
  "schema_version": 1,
  "context": { "project": "/home/user/work/aviary" },
  "settings": [
    {
      "key": "endpoint",
      "value": "https://roost.example.com",
      "secret": false,
      "level": "user",
      "origin": "/home/user/.config/pigeon/config.toml",
      "line": 1
    },
    {
      "key": "timeout_secs",
      "value": 60,
      "secret": false,
      "level": "project",
      "origin": "/home/user/work/aviary/.pigeon/config.toml",
      "line": 1
    },
    {
      "key": "retries",
      "value": 3,
      "secret": false,
      "level": "default",
      "origin": null,
      "line": null
    },
    {
      "key": "log.format",
      "value": "text",
      "secret": false,
      "level": "user",
      "origin": "/home/user/.config/pigeon/config.toml",
      "line": 5
    },
    {
      "key": "token",
      "value": null,
      "secret": true,
      "level": "env",
      "origin": "PIGEON_TOKEN",
      "line": null
    }
  ]
}
```

### Which value did the project file replace

```text
$ pigeon config get timeout_secs --all-levels
project	/home/user/work/aviary/.pigeon/config.toml:1	timeout_secs=60
user	/home/user/.config/pigeon/config.toml:2	timeout_secs=45
default	-	timeout_secs=30
```

The project file won. It replaced the 45 of the user file, which replaced the default 30. Without the project, the user file wins:

```text
$ pigeon config get timeout_secs --general
user	/home/user/.config/pigeon/config.toml:2	timeout_secs=45
```

### What does the setting accept

```text
$ pigeon config options timeout_secs
timeout_secs	integer	1 to 600	30	The time limit of one request, in seconds.
```

### Is the configuration correct

```text
$ pigeon doctor config
context: project /home/user/work/aviary

user	/home/user/.config/pigeon/config.toml:1	endpoint="https://roost.example.com"
project	/home/user/work/aviary/.pigeon/config.toml:1	timeout_secs=60
default	-	retries=3
user	/home/user/.config/pigeon/config.toml:5	log.format="text"
env	PIGEON_TOKEN	token=<set>

config  OK  2 files read, and every value is valid
```

A person then types `timeut_secs = 60` in the project file. `pigeon config list` refuses to start, with the file and the line in its error. `pigeon doctor config` still runs:

```text
$ pigeon doctor config
context: project /home/user/work/aviary

No command uses these values until the failure below is fixed:
user	/home/user/.config/pigeon/config.toml:1	endpoint="https://roost.example.com"
user	/home/user/.config/pigeon/config.toml:2	timeout_secs=45
default	-	retries=3
user	/home/user/.config/pigeon/config.toml:5	log.format="text"
env	PIGEON_TOKEN	token=<set>

config  FAIL  /home/user/work/aviary/.pigeon/config.toml:1: unknown key timeut_secs

Next:
  In /home/user/work/aviary/.pigeon/config.toml, line 1, rename timeut_secs to timeout_secs.
  To list every key, run: pigeon config options
```

## Checklist

- [ ] The CLI carries the row of commands that fits its configuration, and no command that repeats `doctor`.
- [ ] `config list` and `config get` print the level and the origin of each value.
- [ ] `config get <key> --all-levels` prints each level that sets the key, with the value in use first.
- [ ] `config options` reads the type, the accepted values, the default, and the meaning from the configuration types.
- [ ] `doctor config` uses the probes of the full `doctor`, and it runs when the configuration is broken.
- [ ] `config list`, `config get`, and `doctor config` use the loader of the program and take the same context flags.
- [ ] Each command has `--json` with a `schema_version`, and the plain output and the JSON output agree.
- [ ] A test sets a secret, runs each command in both forms, and does not find the secret in the output.
- [ ] A key that the CLI adds changes no key that this chapter names.
- [ ] No command writes to a configuration file.

## See also

- [03 — Config precedence](./03-config-precedence.md): the order of the levels, and the loader that tracks the source of each value.
- [06 — Preflight and health checks](./06-preflight-and-health-checks.md): the probes and the report of `doctor`.
- [12 — Config generation from types](./12-config-generation-from-types.md): the schema that `config options` reads.
- [`git config`](https://git-scm.com/docs/git-config): `--show-scope` and `--show-origin`.
