{
  description = "exobrain-tech knowledge-base dev shell";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    # The Rust toolchain that rust-toolchain.toml names, so the devshell, the
    # package, and CI compile with one compiler.
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    # The documentation canon, taken as the tool that serves its own gates.
    # The tag in this URL is the version and flake.lock is the content pin, so
    # a lock entry is mandatory (ADR-a-flake-pinned-tool-input-is-a-tool-dependency).
    # Freshness is the manager's own verb: nix flake update spec-driven-docs,
    # with the tag moved to match, followed by sdd upgrade.
    spec-driven-docs = {
      url = "github:gubasso/spec-driven-docs/v0.20.3";
      inputs.nixpkgs.follows = "nixpkgs";
      inputs.spec-driven-docs.follows = "";
      inputs.release-kit.follows = "release-kit";
      inputs.rust-overlay.follows = "rust-overlay";
    };
    # The release-kit convention's own binary, `rk`. The workflow hooks of the
    # release-kit block call it by name, and `rk integrate` lands a branch on
    # the trunk. The same tool-input reading as spec-driven-docs applies. The
    # `exobrain outdated` line of .envrc warns when a newer release is out, and
    # `flake-edit update release-kit`, run from a shell, moves the tag and the
    # lock together.
    release-kit = {
      url = "github:gubasso/release-kit/v0.12.5";
      inputs.nixpkgs.follows = "nixpkgs";
      inputs.release-kit.follows = "";
      inputs.spec-driven-docs.follows = "spec-driven-docs";
      inputs.rust-overlay.follows = "rust-overlay";
    };
  };

  outputs =
    {
      self,
      nixpkgs,
      rust-overlay,
      spec-driven-docs,
      release-kit,
    }:
    let
      # One system, declared here rather than mapped over a default set. This
      # checkout's only required check runs natively on x86_64 Linux, and a
      # flake that offered more would advertise support nothing proves
      # (ADR-linux-is-the-only-supported-project-target). This binds the
      # toolchain. The library's own subject matter stays platform-neutral.
      system = "x86_64-linux";
      pkgs = import nixpkgs {
        inherit system;
        overlays = [ (import rust-overlay) ];
      };
      toolchain = pkgs.rust-bin.fromRustupToolchainFile ./rust-toolchain.toml;
      # A tree with a change that no commit holds has no `rev`.
      commit = self.rev or "";
      date =
        let
          part = start: length: builtins.substring start length self.lastModifiedDate;
        in
        "${part 0 4}-${part 4 2}-${part 6 2}";
    in
    {
      devShells.${system}.default = pkgs.mkShell {
        packages = [
          # The documentation canon's own binary. It serves every delivered
          # gate the hook block wires and the offline instance check,
          # so the projection holds configuration and no scripts.
          spec-driven-docs.packages.${system}.default
          release-kit.packages.${system}.default

          pkgs.just                    # task runner
          pkgs.dprint                  # markdown formatter
          # The runtime of the markdownlint-cli2 hook, a node hook that
          # .pre-commit-config.yaml runs under `language_version: system`.
          # Under `system`, prek takes the node on PATH and downloads none
          # (https://prek.j178.dev/reference/language-support/).
          pkgs.nodejs

          # A hook tool that the hook runner can build an environment for, such as
          # typos, committed, md-toc, or editorconfig-checker, is pinned in
          # .pre-commit-config.yaml and has no package here. A language
          # library never enters this shell
          # (project-platform:the-most-specific-native-owner-holds-each-dependency).

          # rg runs the Verify commands of the specs that sdd ships, such as
          # SPEC-docs-specs.md and SPEC-spec-to-code.md, which call it from PATH.
          pkgs.ripgrep

          # jq reads the evaluated system set in .hooks/check-one-system.sh,
          # which the one-system pre-push hook and `just test-one-system` run.
          pkgs.jq

          # yq reads the reference hook sets in .hooks/hook-sets.sh, which the
          # hook-sets hook and `just test-hook-sets` run, and in
          # .hooks/hook-sets-evidence.sh, which refreshes their evidence.
          pkgs.yq-go

          # The link checker behind the `lychee-system` pre-push hook.
          pkgs.lychee

          # The two tools behind `knowledge-base-boundary:a-shipped-script-is-gated`.
          # Its hook is `language: system`, and `just test-gates` runs the gate
          # against a deliberate violation outside the hook runner, so both tools
          # need a provider here.
          pkgs.shellcheck
          pkgs.shfmt

          # The Rust toolchain of the `exobrain` workspace in crates/, from
          # rust-toolchain.toml. A toolchain is no language library. prek
          # also builds the rust hook (ripsecrets) with this cargo.
          toolchain
          # owner: devshell. The cargo subcommands that the push-stage hooks
          # and the justfile run. No hook language builds a cargo subcommand.
          pkgs.cargo-nextest
          pkgs.cargo-deny
          # owner: devshell. The release tools: release-plz proves the
          # release configuration with its dry run, and cargo-dist plans and
          # renders the release workflow that the dist-plan hook checks.
          pkgs.release-plz
          pkgs.cargo-dist
        ];
        shellHook = ''
          echo "dev shell ready"
        '';
      };

      # The `exobrain` binary, built under Nix from the committed lock with
      # the toolchain that rust-toolchain.toml pins.
      packages.${system}.default = pkgs.callPackage ./nix/package.nix {
        buildCommit = commit;
        buildDate = date;
        rustPlatform = pkgs.makeRustPlatform {
          cargo = toolchain;
          rustc = toolchain;
        };
      };
      checks.${system} = {
        package = self.packages.${system}.default;
        # The built binary answers at all. nix flake check builds only the
        # checks output, so the package is named there as well.
        # It names the commit (`cli-program:the-version-names-the-commit`).
        # The first line calls the package with no argument, as another flake
        # can. It only evaluates that call, and builds nothing for it.
        smoke = pkgs.runCommand "exobrain-smoke" { } ''
          test -z "${(pkgs.callPackage ./nix/package.nix { }).EXOBRAIN_BUILD_COMMIT}"
          line="$(${pkgs.lib.getExe self.packages.${system}.default} --version)"
          echo "$line"
          test "$line" = "exobrain ${self.packages.${system}.default.version}${
            pkgs.lib.optionalString (commit != "") " (${builtins.substring 0 7 commit} ${date})"
          }"
          touch $out
        '';
        # Each installed completion loads in its shell and completes, and the
        # man page has no fault that groff names
        # (`cli-program:completion-and-man-follow-the-commands`).
        shells =
          pkgs.runCommand "exobrain-shells"
            {
              nativeBuildInputs = [
                pkgs.bashInteractive
                pkgs.fish
                pkgs.groff
                pkgs.zsh
              ];
            }
            ''
              share=${self.packages.${system}.default}/share
              export HOME=$TMPDIR
              bash --norc -c "source $share/bash-completion/completions/exobrain.bash
                COMP_WORDS=(exobrain git-save cr); COMP_CWORD=2
                _exobrain exobrain cr git-save; echo \"\''${COMPREPLY[*]}\"" | grep -x create
              zsh -f -c "autoload -U compinit; fpath+=($share/zsh/site-functions)
                compinit -u; autoload +X _exobrain; echo \$_comps[exobrain]" | grep -x _exobrain
              fish -N -c "source $share/fish/vendor_completions.d/exobrain.fish
                complete -C 'exobrain git-save cr'" | grep ^create
              zcat $share/man/man1/exobrain.1.gz > page
              test -z "$(groff -man -ww -z page 2>&1)"
              groff -man -Tascii -P-cbou page | grep 'exobrain git-save create'
              touch $out
            '';
      };
      formatter.${system} = pkgs.nixfmt-rfc-style;
    };
}
