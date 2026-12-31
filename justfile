# Justfile — task runner for the exobrain-tech knowledge base.
# Every recipe runs inside the pinned Nix devShell (see flake.nix) so every
# host runs one toolchain.
#
# This is mostly a markdown KB, but not only: a bucket may ship an executable
# artifact a reader is expected to copy and run, and
# ADR-executable-artifacts-in-the-library requires such an
# artifact to be gated here rather than asserted. `test` is where that gate
# lives. `build` compiles the `exobrain` CLI of the Rust workspace in crates/.

# List available recipes.
default:
    @just --list

# Lint: both hook stages over every file, the whole gate of this repository
# (project-platform:the-hooks-are-the-only-gate).
lint:
    nix develop --command prek run --all-files
    nix develop --command prek run --all-files --hook-stage pre-push

# Verify what this repository ships
# (ADR-executable-artifacts-in-the-library).
#
# The library ships documents and, in a few buckets, a shell script a reader is
# expected to copy and run. Every one of those is linted and formatted here.
test: test-gates test-shipped-scripts test-rust-envrc test-direnvrc-template test-uninstall-template test-one-system test-hook-sets test-spec-templates test-skill-sources verify-instance test-crates

# Hold the reference hook sets to their rules, offline
# (`hook-sets:reference-hook-sets-hold-their-evidence`). The hook-sets
# hook runs the same script when a set changes.
test-hook-sets:
    nix develop --command .hooks/hook-sets.sh

# Hold the spec templates of programming/greenfield-migration/ to the hooks of
# sdd (`docs-specs:a-spec-follows-the-heading-shape`). The spec-templates hook
# runs the same script when a template or a pin that judges it changes.
test-spec-templates:
    nix develop --command .hooks/spec-templates.sh

# Hold each set and chapter of exobrain-tech that a skill of the CLI names to
# an existing path (`cli:skill-prints-the-embedded-skills`). The skill-sources
# hook runs the same script when a skill or the tree it names changes.
test-skill-sources:
    nix develop --command .hooks/skill-sources.sh

# Run the test suite of the Rust workspace in crates/.
test-crates:
    nix develop --command cargo nextest run

# Lint and format-check every shell script the buckets ship
# (`knowledge-base-boundary:a-shipped-script-is-gated`).
#
# The pre-commit hook runs the same script. This recipe lets a reader check one
# bucket's drop-in after editing it, without a hook run.
test-shipped-scripts:
    nix develop --command .hooks/shipped-scripts.sh

# Run the Rust `.envrc` example of chapter 03 in a fixture project with stub
# commands, and hold each relative link of the chapter to an existing file
# (`project-platform:a-rust-project-builds-through-the-host-compile-cache`).
# The rust-envrc-example hook runs the same script.
test-rust-envrc:
    nix develop --command .hooks/rust-envrc-example.sh

# Run the direnv loader of infra/secrets-management/templates/direnv-sops/ with
# the functions of the host direnv, a throwaway home, and fake values
# (ADR-executable-artifacts-in-the-library). The direnvrc-template hook runs
# the same script.
test-direnvrc-template:
    nix develop --command .hooks/direnvrc-template.sh

# Run the uninstall script of programming/cli-design/templates/uninstall/ on a
# made-up program, in throwaway homes and with stubs of the package managers
# (ADR-executable-artifacts-in-the-library). The uninstall-template hook runs
# the same script.
test-uninstall-template:
    nix develop --command .hooks/uninstall-template.sh

# Hold the flake's evaluated output set to the one supported system
# (ADR-linux-is-the-only-supported-project-target).
#
# The claim is about what the flake exposes, so the check evaluates it rather
# than reading flake.nix as text.
test-one-system:
    nix develop --command .hooks/check-one-system.sh

# Prove that each gate this repository adds can be made to fail.
#
# A new gate is demonstrated failing against an intentional violation before it
# is trusted (ADR-executable-artifacts-in-the-library), and `.hooks/test-gates.sh`
# is where every one of those violations is written. It runs the gates that ship
# rather than a copy of them, so each tool that a gate calls outside the hook runner
# has its provider in the devShell or on the host.
test-gates:
    nix develop --command .hooks/test-gates.sh

# Verify the local documentation-canon projection without network access.
verify-instance:
    nix develop --command sdd verify --target .

# Build the `exobrain` CLI into target/debug, which .envrc puts on PATH.
build:
    nix develop --command cargo build

# Install the `exobrain` CLI into the cargo bin folder.
install:
    nix develop --command cargo install --path crates/exobrain --locked

# Remove the `exobrain` CLI and the files that it created. The saves stay
# (`uninstall:the-recipe-calls-the-script`).
#
# .envrc puts target/debug on the PATH, so the cargo bin folder goes in front of
# it. A version that wrote no uninstall script still has the skills to remove.
uninstall:
    #!/usr/bin/env bash
    set -eu
    export PATH="${CARGO_INSTALL_ROOT:-${CARGO_HOME:-$HOME/.cargo}}/bin:$PATH"
    script=${XDG_DATA_HOME:-$HOME/.local/share}/exobrain/uninstall.sh
    if [[ -e $script ]]; then
      exec nix develop --command bash "$script"
    fi
    nix develop --command exobrain uninstall
    nix develop --command cargo uninstall exobrain

# Format the markdown tree with dprint, and the shipped shell scripts with
# shfmt. shfmt takes no layout flags: `.editorconfig` carries them.
fmt:
    nix develop --command dprint fmt
    nix develop --command .hooks/shipped-scripts.sh --fix
    nix develop --command cargo fmt

# Format, then lint, then verify the shipped artifacts.
check: fmt lint test
