---
digest-of: languages/nix/project-bootstrap-spec
last-synced: 2026-12-30
token-estimate: 700
---

# AGENTS

## Scope

Nix binding of the general `programming/project-bootstrap/` shelf, for authoring **a Nix codebase itself** — a flake that provides `packages`, `devShells`, and optionally NixOS / Home Manager modules, where the flake **is the deliverable**. It **overlays** the general spine (repo, license, governance, dev env, CI, security) and never restates it; it owns only the Nix ecosystem choices and the flake implementation kind. Not for using a devShell to host another language — that is general `03-local-dev-environment.md` and `tools/nix`.

## Key Points

- **Scaffold:** `nix flake init` drops a minimal `flake.nix`; `nix flake init -t <flake>#<name>` starts from a template.
- **`flake.nix` shape:** one attribute set with `description`, `inputs`, `outputs` (a function). The bootstrap choice is the **outputs harness** — `flake-utils` (`eachDefaultSystem`, minimal ceremony, small flakes) vs `flake-parts` (module-system structure, step up as the flake grows multiple packages/modules/overlays). Add `inputs.<x>.inputs.nixpkgs.follows = "nixpkgs"` on every input carrying its own nixpkgs. Two tools that name each other as inputs each follow the other one, with an empty `follows` on themselves, so `flake.lock` holds one copy of each.
- **Pin + lock:** pin `inputs.nixpkgs.url` to a branch (`nixos-unstable` for dev/tooling flakes, a release branch like `nixos-24.11` when targeting machines), run `nix flake lock`, and **commit `flake.lock`** — the lockfile is what makes builds reproducible. `nix flake update` bumps all; `--update-input nixpkgs` bumps one. Flakes only see **git-tracked** files, so `git add` sources before a `src = ./.;` build.
- **Layout:** tiny flake lives entirely in `flake.nix`; as it grows, split outputs into `nix/` (`packages/` one file per derivation, `modules/`, `overlays/`) so the top-level flake stays a readable index. Bootstrap owns the ordering (get an evaluable, `nix flake check`-clean flake first).
- **Quality gates:** pick one canonical formatter — `nixpkgs-fmt` (conservative default) or `alejandra` (opinionated, faster) — exposed as `formatter.<sys>` so `nix fmt` uses it (`treefmt-nix` for multi-language repos); `statix` (Nix anti-patterns, `statix fix`); `deadnix --fail` (unused bindings/args). Expose all as `checks.<sys>.*` derivations so **`nix flake check`** validates the whole flake — the "one command fails fast" gate CI runs.
- **Git hooks:** `.pre-commit-config.yaml` pins the hooks and the host prek runs them: `deadnix` through its upstream hook, the formatter and `statix` as `language: system` hooks on the devshell tools with an `# owner:` comment. No devshell holds the runner, and `no-hook-runner-in-flake` refuses one in `flake.nix` or `nix/`. CI runs `nix flake check` and both hook stages.
- **flake-project kind:** the standard shape; layer onto an evaluable flake in order — `packages.default` (`stdenv.mkDerivation` or `buildRustPackage`/`buildGoModule`/`buildNpmPackage`), `devShells.default` (`mkShell` with formatter/`statix`/`deadnix`/`nix`), `apps.default` (`{ type; program; }` for `nix run`, if it ships an executable), `checks` for the gates, and optional `nixosModules` / `homeManagerModules`. Overlay-only and module-only are followup kinds.
- Place, cost, and kind of each test, linter, or other check: `../../../programming/testing/check-classification.md`.

## Maintenance Notes

- General spine: `../../../programming/project-bootstrap/`. Language detail (flake syntax, output schema, modules): the Nix language shelf `../README.md` (`02-flakes.md`, `03-flake-outputs.md`, `04-nixos-and-modules.md`, `05-tooling-gotchas-resources.md`). Nix-as-a-tool: `../../../tools/nix/`.
- `overlay-project.md` (overlay-only) and `module-project.md` (module-only) are declared followup kinds; add them when they land.
- Re-verify default-tool choices (`nixpkgs-fmt` vs `alejandra`, the upstream `deadnix` hook) against upstream on a cadence when regenerating.
- No conflicts among the current source files.
  </content>
  </invoke>
