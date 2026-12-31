# Development secrets

A developer often needs a secret of a project for one command, such as a deploy or a database migration. This page states where that secret goes, which designs hold, and which tools give the command form.

## The practice

An environment loader, such as direnv, loads tools and plain values. It never loads a secret. A secret goes only to the one command that needs it, for the life of that command.

The reason is inheritance. Each program that starts from a shell receives the environment of that shell. [The fnox manual](https://fnox.jdx.dev/guide/shell-integration.html#keep-secrets-out-of-the-shell) names editors, language servers, and AI agents as examples.

The practice forbids one thing: the secret in the environment of the shell. The environment of the one started command is allowed, and a wrapper such as `sops exec-env` puts the secret there. A fetch at the time of use needs no variable at all, so it is the stricter form.

The practice binds the committed configuration of each project that follows this canon and has a loader. The wrapper, the secret tool, and the loader stay a free choice. A user keeps the same practice in a loader of their own, outside the committed files.

The rule is `project-platform:a-loader-loads-no-secret`. The skill `exobrain-dev-secrets`, which `exobrain skill view exobrain-dev-secrets` prints, helps a user land the practice.

## What the project commits

The project states which variables it needs, for example in a tracked template with empty values. Each user decides where the values come from. A committed file names no private folder of a user, because another maintainer can manage the values in another way.

As an example, one user keeps two files for each project in `~/.config/project-env/`, where `<owner>/<repo>` names the repository:

- `<owner>/<repo>.env` holds plain values, and the loader of that user reads it.
- `<owner>/<repo>.secrets.env` holds encrypted secrets, and no loader reads it. A wrapper gives it to one command.

[The template for direnv and sops](./templates/direnv-sops/README.md) is one working setup of this kind, with a loader that picks the file by project.

### Values that several projects use

The same user keeps a value that several projects use in a shared file. The value file of a project names each shared file that it wants, and nothing loads the shared folder automatically. This is part of the example, not a rule.

With direnv, the value file names a shared file through [`source_env`](https://github.com/direnv/direnv/blob/master/man/direnv-stdlib.1.md#source_env-file_or_dir_path):

```bash
# ~/.config/project-env/<owner>/<repo>.env
source_env ../_shared/aws.env

export AWS_REGION=eu-west-1
```

The path is relative to the file that holds the line. The later line wins, so a project can replace a shared value. The loader must read the value file with `source_env` or [`source_env_if_exists`](https://github.com/direnv/direnv/blob/master/man/direnv-stdlib.1.md#source_env_if_exists-filename), which run it as shell code. `dotenv` and `dotenv_if_exists` read `NAME=value` lines and refuse a `source_env` line.

If a shared file is missing, direnv prints `referenced <file> does not exist`, and the next lines still run. A user who hides the log, with [`log_filter = "^$"`](https://github.com/direnv/direnv/blob/master/man/direnv.toml.1.md#log_filter) or [`log_format = "-"`](https://github.com/direnv/direnv/blob/master/man/direnv.toml.1.md#log_format), sees no message, and the next lines run all the same. With [`strict_env = true`](https://github.com/direnv/direnv/blob/master/man/direnv.toml.1.md#strict_env), the load stops there. direnv does not watch a missing file, so a file that appears later loads after `direnv reload`.

A shared secret stands in its own encrypted file, and no loader reads it. For two secrets files, start one wrapper inside another:

```bash
sops exec-env ~/.config/project-env/_shared/aws.secrets.env \
  "sops exec-env ~/.config/project-env/<owner>/<repo>.secrets.env '<command>'"
```

If both files hold the same name, the command receives the value of the inner file. A single quote inside `<command>` breaks this form, and the calling shell expands a `$` in it, so put a longer command into a script.

## Valid designs

### A wrapper for one command

A wrapper resolves the secret, starts one command with it, and leaves the calling shell unchanged. This is the default design, because an application that reads its environment needs no change.

```bash
sops exec-env dev.secrets.env './deploy.sh'
```

Its limit: the started command and all its children can read the secret. An editor or an agent that starts through the wrapper holds the secret too. Other processes of the same user can also [read the environment of the command](https://developer.1password.com/docs/cli/secrets-environment-variables/) while it runs. So a wrapper is no boundary against a process that can reach the decryption key or the unlocked store.

If the command crashes, the system can store its memory and its variables. [Crash files](../../systems/security/crash-files.md) states how to turn the storage off, and what stays.

### A fetch at the time of use

The application reads the secret when it needs it, and no environment variable holds the value. It calls [an SDK of the secret store](https://developer.1password.com/docs/sdks/load-secrets/), or it reads a file. `sops exec-file` passes the content through [a FIFO by default](https://getsops.io/docs/usage/advanced/), a pipe with a file name, so the plaintext never touches the disk.

Its limit: the application must support the SDK or the file. An SDK also needs its own login, and that login follows the same practice.

### A credential gateway

A program outside the command holds the credential and does the credentialed part of the work. The command never receives the secret. [Credential gateways](../../programming/agent-integration/credential-gateways.md) states the design and its remaining risks for a coding agent.

Its limit: the gateway must run as a separate service, and each process that reaches it can use what it allows.

### A clean start

One program starts without the environment that the loader added. The direnv wiki recommends this form [for tmux](https://github.com/direnv/direnv/wiki/Tmux):

```bash
direnv exec / tmux
```

Its limit: it treats the symptom. Each program needs its own clean start, and every other program from that shell still inherits the secret. Use it until the secret leaves the loader.

## The form to avoid

Do not export a secret from the loader, for example with a decryption command in `.envrc`. Every program from that shell then receives the secret, although one command needs it. An encrypted source file does not change this, because the loader puts the plaintext into the shell.

The same holds for the shell integration of a secret tool. fnox loads secrets into the shell by default, and [`env = "exec"`](https://fnox.jdx.dev/guide/running-commands.html#choose-which-secrets-reach-a-command) keeps them for `fnox exec`. mise gives a decrypted `[env]` value to [the activated shell and every task](https://mise.jdx.dev/environments/secrets/fnox.html#why-not-env).

## Tools

The limit of the wrapper holds for every row. The last column adds the limit of the tool itself.

Legend: `CMD` is the one command that needs the secret. `FILE`, `KEY`, and `PROFILE` are names that the project chooses.

Verified: 2026-12-29, in the documentation of each tool. Only the sops row was also run.

| Tool          | Command form                                                                                               | Limit of the tool                                                                             |
| ------------- | ---------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------- |
| sops          | [`sops exec-env FILE 'CMD'`](https://getsops.io/docs/usage/advanced/)                                      | It passes every value of the file, so a separate file holds each set of secrets.              |
| fnox          | [`fnox exec --only KEY -- CMD`](https://fnox.jdx.dev/guide/running-commands.html)                          | Without `--only`, the command receives every secret of the profile that `env` allows.         |
| mise and fnox | [`mise x --secrets KEY -- CMD`](https://mise.jdx.dev/environments/secrets/fnox.html#grant-for-one-command) | The feature is experimental, and it needs fnox as the source.                                 |
| secretspec    | [`secretspec run -- CMD`](https://secretspec.dev/reference/cli/#run)                                       | Without `--scope`, the command receives every secret of the profile.                          |
| varlock       | [`varlock run --inject vars -- CMD`](https://varlock.dev/reference/cli/load-and-run/#run)                  | Without `--inject vars`, one more variable holds all resolved values.                         |
| aws-vault     | [`aws-vault exec PROFILE -- CMD`](https://byteness.github.io/aws-vault/docs/managing-sessions/)            | It serves only AWS credentials. With `--no-session`, a user profile passes its long-term key. |
| 1Password CLI | [`op run --env-file=FILE -- CMD`](https://developer.1password.com/docs/cli/reference/commands/run/)        | It needs a 1Password account. `FILE` holds references, not values.                            |
| teller        | [`teller run --reset --shell -- CMD`](https://github.com/tellerops/teller#running-running-subprocesses)    | The latest release is 2.0.7, of 2024-05-20.                                                   |

For aws-vault, use [the ByteNess repository](https://github.com/ByteNess/aws-vault). The README of [the 99designs repository](https://github.com/99designs/aws-vault) calls that project abandoned, and its latest release is 7.2.0, of 2023-03-26.

## What the test shows

The test ran on 2026-12-29 with sops 3.13.3 and the functions of `direnv stdlib` 2.38.2 on Linux, a throwaway age key, and fake values:

- `sops exec-env` gave the value to the command and to a child of the command. The calling shell stayed empty.
- Another process of the same user read the value from `/proc/<pid>/environ` while the command ran.
- `sops exec-file` passed a FIFO, and the environment of the command held no value.
- Exit status 7 of the command passed through.
- With no key, sops failed with status 128 and did not start the command.
- With one `sops exec-env` inside another, the command received the values of both files, and the inner file won for a name in both. A single quote inside the command made sops fail before the command started. With the full path of both files, the command ran in the folder of the project, and the calling shell stayed there.
- `source_env` loaded a shared file by its relative path from another working folder, and a later line replaced its value. With a missing shared file, direnv named it and the next lines ran. With `log_filter = "^$"` or `log_format = "-"`, direnv printed nothing, and the next lines still ran. Under `set -euo pipefail`, which `strict_env` sets, the load stopped.
- `dotenv_if_exists` loaded a file of plain `NAME=value` lines, and refused a file with a `source_env` line. `source_env_if_exists` loaded that file, and it exported no value that had no `export`.

Every other statement about a tool comes from its documentation.
