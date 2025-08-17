{
  description = "Project health check CLI tool";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    rust-overlay.url = "github:oxalica/rust-overlay";
    flake-utils.url = "github:numtide/flake-utils";
  };

  outputs = { self, nixpkgs, rust-overlay, flake-utils, ... }:
    flake-utils.lib.eachDefaultSystem (system:
      let
        overlays = [ (import rust-overlay) ];
        pkgs = import nixpkgs {
          inherit system overlays;
        };
        
        rustToolchain = pkgs.rust-bin.stable.latest.default;
        
        projectHealthCheck = pkgs.rustPlatform.buildRustPackage rec {
          pname = "project-health-check";
          version = "0.1.0";
          
          src = ./.;
          
          cargoHash = "sha256-FDT2VFqOOplULbTx9z33d/Xskq8wtEFvOf1+ssu/n3Y=";
          
          nativeBuildInputs = with pkgs; [ pkg-config ];
          buildInputs = with pkgs; [ ];
          
          meta = with pkgs.lib; {
            description = "CLI tool to check project health (lint, typecheck, test)";
            homepage = "https://github.com/decoy/project-health-check";
            license = licenses.mit;
            maintainers = [ ];
          };
        };
      in
      {
        packages.default = projectHealthCheck;
        
        devShells.default = pkgs.mkShell {
          buildInputs = with pkgs; [
            rustToolchain
            rust-analyzer
            cargo-watch
            nodejs_20
            gh
          ];
          
          shellHook = ''
            echo "Project Health Check development environment"
            echo "Run 'cargo build' to build the project"
            echo "Run 'cargo run' to test the CLI"
          '';
        };
      });
}