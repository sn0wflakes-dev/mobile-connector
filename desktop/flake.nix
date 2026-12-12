{
  description = "flakes for tauri projects";

  inputs = {
    nixpkgs.url = "github:nixos/nixpkgs/nixos-26.05";
  };

  outputs =
    { nixpkgs, ... }:
    let
      system = "x86_64-linux";
      pkgs = import nixpkgs { inherit system; };
      runtimeLibs = with pkgs; [
        vulkan-loader
        wayland
        libxkbcommon
        libxcb
        libx11
        libxcursor
        libxi
        libxrandr
        fontconfig
        freetype
        openssl
      ];
    in
    {
      devShells.${system}.default = pkgs.mkShell {
        nativeBuildInputs = with pkgs; [
          pkg-config
          cmake
        ];

        buildInputs = runtimeLibs;

        env = {
          LD_LIBRARY_PATH = pkgs.lib.makeLibraryPath runtimeLibs;
          RUST_BACKTRACE = "1";
        };

        shellHook = "";
      };
    };
}
