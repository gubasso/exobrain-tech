# Plain values from direnv, secrets from sops

This template is one example of a setup of a user, not a rule. [`direnvrc.sh`](./direnvrc.sh) makes direnv load the plain values of each project from one private folder. direnv loads no secret, and sops gives each secret to one command. [Development secrets](../../development-secrets.md) states the reason and the limits.

## Layout

```text
~/.config/project-env/
  .sops.yaml           the rule that encrypts each <name>.secrets.env
  demo.env             plain values of the project folder demo
  demo.secrets.env     encrypted secrets of demo, which direnv never loads
  client-a/shop.env    plain values of ~/Projects/client-a/shop
  client-b/shop.env    plain values of ~/Projects/client-b/shop
  _shared/bot.env      plain values that several projects use
```

A plain file holds `export NAME=value` lines. It runs as shell code, so write only plain values in it, and no secret. To load a file of `_shared/`, name it in the file of the project, as [the owner page shows](../../development-secrets.md#values-that-several-projects-use).

A secrets file holds `NAME=value` lines. Write no `export` and no quotes there, because sops takes both as part of the name or the value.

## The loader

Append the text of `direnvrc.sh` to `~/.config/direnv/direnvrc`. direnv reads that file before each `.envrc`, so a value of the `.envrc` wins.

In Home Manager, [`programs.direnv.stdlib`](https://github.com/nix-community/home-manager/blob/master/modules/programs/direnv.nix) holds the text of `direnvrc`. Set it to `builtins.readFile ./direnvrc.sh`, because a Nix string changes `${`.

- Two projects with the same folder name share `<name>.env`. To separate them, use a subfolder for each one, such as `client-a/`.
- `demo/demo.env` also loads for the project `demo`.
- If two files match, neither loads, and the message names both.
- If no file matches, or the file is unreadable, the loader prints nothing.
- A new file, or a change to a loaded file, loads at the next prompt.
- The loader needs Bash 4 or newer, because it uses associative arrays.
- The loader reads the path of the `.envrc` from `$2`. That is an internal of direnv and no documented interface. The tested version is 2.38.2. After an upgrade of direnv, make sure that the values still load.
- Keep the quotes in `["$_dir/$_part"]`. Without them, shfmt adds spaces around the `/`, and the key changes.

## The secrets

sops finds your private age key through [its own file or variables](https://getsops.io/docs/usage/identities/age/), and [SOPS and age](../../sops-age.md) says how to keep that key. Put your public key into `~/.config/project-env/.sops.yaml`:

```yaml
creation_rules:
  - path_regex: ^([^/]+/)*[^/]+\.secrets\.env$
    age: <your age public key>
```

Edit a secrets file from the folder that holds `.sops.yaml`:

```bash
cd ~/.config/project-env
SOPS_EDITOR='nvim --clean -n' sops edit demo.secrets.env
```

`sops edit` gives the editor a temporary file in clear text. An editor with an undo file or a history can keep a copy of the secret, so use one that writes neither.

Start a command in the folder of the project, with one secrets file or with two:

```bash
cd ~/Projects/demo
sops exec-env ~/.config/project-env/demo.secrets.env '<command>'
sops exec-env ~/.config/project-env/_shared/bot.secrets.env \
  "sops exec-env ~/.config/project-env/demo.secrets.env '<command>'"
```

The owner page states the limits of the form with two files.
