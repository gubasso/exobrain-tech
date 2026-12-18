# Nix: canonical reference

Nix is the source of truth for developer tools on my machines. The distro package manager, zypper on openSUSE, handles system integration beside it. This directory is the canonical step-by-step reference: install Nix once per host, add a flake devShell per project, and let direnv activate it on `cd`.

## The boundary: three package managers, three jobs

| Manager                  | Owns                                                                                                     | Examples                                                                       |
| ------------------------ | -------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------ |
| zypper (distro)          | Kernel, drivers, DE, system services, the Nix daemon itself, ABI and build libraries                     | `gcc`, `glibc-devel`, `libopenssl-3-devel`, Playwright browser libraries       |
| Nix (this)               | Global user CLIs in a lean profile, plus the toolchain and dev tools of each project in a flake devShell | global: `ripgrep`, `neovim`, `starship`. Per project: `rust`, `just`, `dprint` |
| Language package manager | The dependency graph of the project, run inside the devShell                                             | `cargo`, `uv`, `pnpm` own their lock files                                     |

The rule of thumb:

- A need for root, boot, hardware, or display goes to zypper.
- A user CLI or a project runtime goes to Nix.
- A library that your code imports goes to the manager of the language, run inside the Nix devShell.

Nix does not replace the language package manager. Use no uv2nix or cargo2nix unless you deliberately want Nix to build the app, as in [05-package-a-uv-project](./05-package-a-uv-project.md). uv is the exception to "inside the devShell". It builds Python environments, so the host supplies it, beside `nix` and `direnv`.

Within Nix there is a second split: a lean global profile and a rich per-project devShell. The global profile, through `nix profile` or Home Manager, holds only the CLIs you want in every shell: `ripgrep`, `neovim`, `starship`, and agent CLIs. Everything a specific project needs lives in the flake devShell of that project, pinned per repository. That is its language toolchain, its task runner, and the tools that no other owner declares, such as `just` and `statix`.

The git hook runner, prek, is the other exception. Git runs a hook from every shell, so the host supplies prek beside git. A hook tool that prek can build an environment for stays in `.pre-commit-config.yaml` ([Who owns each dependency](../../programming/project-bootstrap/03-local-dev-environment.md#who-owns-each-dependency)). Keep the global profile lean. If only some projects need a tool, or a tool needs a version pinned per project, it belongs in their flake, not in the profile.

## Read in order

1. [00-overview](./00-overview.md): concepts, the three files, and the mental model.
2. [01-install-opensuse](./01-install-opensuse.md): the host install, with the openSUSE daemon and NixOS.
3. [02-per-project-devshell](./02-per-project-devshell.md): the flake, `.envrc`, and direnv, and the uv venv layer.
4. [03-rust-toolchain](./03-rust-toolchain.md): the hybrid of `rust-toolchain.toml` and the oxalica overlay.
5. [04-migrate-a-project](./04-migrate-a-project.md): the steps to move one repository off mise or rustup.
6. [05-package-a-uv-project](./05-package-a-uv-project.md): build a uv project from `uv.lock` with uv2nix, and install it on a host.

Copy-paste starting points live in [`templates/`](./templates/): python, rust, node, zig, and generic.

## Binary caches

[Nix binary caches](./binary-cache.md): what a cache serves and what it is not, the public, native private, managed, and self-hosted options, signing and publish rights kept apart from read rights, and the checks a cold client runs.

## Related

- [Nix language](../../languages/nix/README.md): the reference for the expression language and the flake syntax. This shelf is the tool and workflow side, and that shelf is the language side.
- [development-tools-workflow](../../workflows/development-tools-workflow.md): the three-role split of environment, dependencies, and tasks.
- [mise](../../workflows/mise.md): the fallback tool version manager for hosts where a flake is too much.
- Language notes: [rust](../../languages/rust/), [python](../../languages/python/), [zig](../../languages/zig/).
