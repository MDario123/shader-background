{
  description = "A very basic flake";

  inputs = {
    nixpkgs.url = "github:nixos/nixpkgs?ref=nixos-unstable";
  };

  outputs =
    { self, nixpkgs }:
    let
      system = "x86_64-linux";
      pkgs = import nixpkgs {
        inherit system;
      };
    in
    {
      devShells.${system}.default = pkgs.mkShell {
        buildInputs = with pkgs; [
          rustc
          clippy
          rustfmt
          rust-analyzer

          watchexec

          pkg-config
          lua5_4
          libxkbcommon
          wayland

          vulkan-loader
          vulkan-tools

          mesa
        ];

        LD_LIBRARY_PATH = pkgs.lib.makeLibraryPath [
          pkgs.wayland
          pkgs.vulkan-loader
          pkgs.mesa
        ];

        shellHook = ''
          export SHELL=$(which zsh)
          zsh; exit $?
        '';
      };
    };
}
