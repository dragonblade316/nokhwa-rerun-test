with (import <nixpkgs> {});
#copied from evosoft
  mkShell {
    buildInputs = [
      perf
      protobuf
      zenoh
      clang
      rustPlatform.bindgenHook
      rerun
      opencv4
      pkg-config

      #needed for a temp package
      libx11
      wayland
    ];
  }
