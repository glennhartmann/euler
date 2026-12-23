{
  inputs = {
    nixpkgs.url = github:NixOS/nixpkgs;
    flake-compat.url = "https://flakehub.com/f/edolstra/flake-compat/1.tar.gz";
    flake-utils.url = "github:numtide/flake-utils";
  };
  outputs = { self, nixpkgs, flake-compat, flake-utils }:
    flake-utils.lib.eachDefaultSystem (system:
      let
        pkgs = import nixpkgs { inherit system; };
        manifest = (pkgs.lib.importTOML ./Cargo.toml).package;
        euler = pkgs.rustPlatform.buildRustPackage {
          pname = manifest.name;
          version = manifest.version;
          src = builtins.path { path = ./.; name = "euler"; };

          cargoLock = {
            lockFile = ./Cargo.lock;

            outputHashes = {
              "aoclib-rs-0.0.21" = "sha256-uelSZZtRZ/S7fqnNw7lcffQFB6KJRivTMegOdYNMUxk=";
            };
          };
        };
        euler-shell = pkgs.mkShell {
          inputsFrom = [ euler ];
          packages = with pkgs; [
            clippy
            rustfmt
          ];
        };
      in
      {
        packages = {
          inherit euler;
          default = euler;
        };
        devShells = {
          inherit euler-shell;
          default = euler-shell;
        };
      }
    );
}
