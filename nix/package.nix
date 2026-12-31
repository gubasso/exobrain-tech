{
  lib,
  installShellFiles,
  rustPlatform,
  # The commit of the source and its day, which `--version` prints. The source
  # of a flake has no `.git`, so the build script reads them here. Without
  # them, the line holds only the version. callPackage fills an argument with
  # the package of that name, and nixpkgs has one named `commit`.
  buildCommit ? "",
  buildDate ? "",
}:

let
  cargoToml = lib.importTOML ../crates/exobrain/Cargo.toml;
in
rustPlatform.buildRustPackage {
  pname = cargoToml.package.name;
  version = cargoToml.package.version;

  # The workspace root, without the build outputs that a local checkout
  # holds. A flake evaluated from its git tree never sees them, and a path
  # evaluation of the folder must not copy them either.
  src = lib.cleanSourceWith {
    src = ../.;
    filter =
      path: type:
      let
        base = baseNameOf path;
      in
      !(builtins.elem base [
        "target"
        "result"
        ".direnv"
      ]);
  };
  cargoLock.lockFile = ../Cargo.lock;
  buildAndTestSubdir = "crates/exobrain";
  nativeBuildInputs = [ installShellFiles ];
  env = {
    EXOBRAIN_BUILD_COMMIT = buildCommit;
    EXOBRAIN_BUILD_DATE = buildDate;
  };

  # The integration tests drive git and a stub nix in temporary folders,
  # which the build sandbox does not offer. `just test` runs them, and
  # checks.smoke carries the Nix-side signal.
  doCheck = false;

  # The program prints its own completions and its man page.
  postInstall = ''
    for shell in bash zsh fish; do
      $out/bin/exobrain completion $shell > exobrain.$shell
    done
    installShellCompletion exobrain.{bash,zsh,fish}
    $out/bin/exobrain man > exobrain.1
    installManPage exobrain.1
  '';

  meta = {
    description = "The exobrain-tech CLI: guards that enforce the rules of the knowledge base";
    license = lib.licenses.mit;
    mainProgram = "exobrain";
    platforms = [ "x86_64-linux" ];
  };
}
