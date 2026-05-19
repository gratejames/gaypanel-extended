# Flake implementation based on: https://github.com/noctalia-dev/noctalia-shell/blob/v5/flake.nix
# MIT License: https://github.com/noctalia-dev/noctalia-shell/blob/v5/LICENSE
{
  description = "Nix flake for Gaypanel";
  inputs = {
    nixpkgs.url = "https://channels.nixos.org/nixos-unstable/nixexprs.tar.xz";
  };
  outputs = {
    self,
    nixpkgs,
  }: let
    inherit (nixpkgs) lib;
    systems = [
      "x86_64-linux"
      "aarch64-linux"
    ];

    forEachSystem = perSystem:
      lib.genAttrs systems (
        system: let
          pkgs = nixpkgs.legacyPackages.${system};
        in
          perSystem {inherit pkgs system;}
      );
  in {
    overlays.default = final: prev: {
      gaypanel = final.callPackage ./nix/package.nix {inherit lib;};
    };

    packages = forEachSystem (
      {pkgs, ...}: {
        default = pkgs.callPackage ./nix/package.nix {inherit lib;};
      }
    );
    devShells = forEachSystem (
      {pkgs, ...}: {
        default = pkgs.callPackage ./nix/shell.nix {inherit lib;};
      }
    );
    apps = forEachSystem (
      {system, ...}: {
        default = {
          type = "app";
          program = lib.getExe self.packages.${system}.default;
        };
      }
    );
  };
}
