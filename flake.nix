# Flake implementation based on: https://github.com/noctalia-dev/noctalia-shell/blob/main/flake.nix
# MIT License: https://github.com/noctalia-dev/noctalia-shell/blob/main/LICENSE
{
  description = "An opinionated panel for Wayland compositors";
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-unstable";

  outputs = {
    self,
    nixpkgs,
  }: let
    inherit (nixpkgs) lib;
    revision = self.shortRev or self.dirtyShortRev or "unknown";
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
      gaypanel = final.callPackage ./gaypanel.nix {inherit revision;};
    };
    packages = forEachSystem (
      {pkgs, ...}: {
        default = pkgs.callPackage ./gaypanel.nix {inherit revision;};
      }
    );
    devShells = forEachSystem (
      {pkgs, system, ...}: {
        default = pkgs.mkShell {
          inputsFrom = [ self.packages.${system}.default ];
        };
      }
    );
  };
}
