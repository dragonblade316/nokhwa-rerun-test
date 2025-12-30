with (import <nixpkgs> {});
#copied from evosoft with modifications
  mkShell {
    buildInputs = [
      perf
      clang
      rustPlatform.bindgenHook
      rerun
      pkg-config
      cargo
      rustc
    ];
  }
