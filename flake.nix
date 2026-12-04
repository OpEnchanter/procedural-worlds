{
  description = "Rust + SDL2 dev environment";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
  };

  outputs = { self, nixpkgs }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      runtimeLibs = with pkgs; [
        SDL2
        wayland
        libxkbcommon
        libGL # Useful if you add OpenGL/3D rendering later
      ];
    in
    {
      devShells.${system}.default = pkgs.mkShell {
        nativeBuildInputs = with pkgs; [
          rustc
          cargo
          rust-analyzer
          pkg-config
        ];

        buildInputs = runtimeLibs;

        # Helps Cargo's linker find libSDL2.so at compile time
        LIBRARY_PATH = pkgs.lib.makeLibraryPath runtimeLibs;
        # Helps SDL2 dynamically load Wayland & OpenGL at runtime
        LD_LIBRARY_PATH = pkgs.lib.makeLibraryPath runtimeLibs;

        RUST_SRC_PATH = "${pkgs.rust.packages.stable.rustPlatform.rustLibSrc}";
      };
    };
}
