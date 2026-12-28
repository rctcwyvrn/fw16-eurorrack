# Espressif's builds of Rust and of the GNU linker, for the ESP32-S3. Standard Rust can't compile
# for its processor (Xtensa), and nixpkgs has neither. Bump the version with the one in shell.nix.
{ pkgs }:

let
  version = "1.100.0.0";
  release = "https://github.com/esp-rs/rust-build/releases/download/v${version}";

  # Prebuilt programs look for their libraries in places that NixOS doesn't have.
  prebuilt = {
    nativeBuildInputs = [ pkgs.autoPatchelfHook ];
    buildInputs = [ pkgs.stdenv.cc.cc.lib pkgs.zlib ];
    # stripping would damage the libraries for the ESP32
    dontStrip = true;
  };
in
{
  rust = pkgs.stdenv.mkDerivation (prebuilt // {
    pname = "espressif-rust";
    inherit version;
    src = pkgs.fetchurl {
      url = "${release}/rust-${version}-x86_64-unknown-linux-gnu.tar.xz";
      sha256 = "5a9fad3e2f842dd72719e47e38d58d76dfb8e26074c641083e02d7f66a340a0c";
    };
    # `core` and `alloc` are compiled along with the program
    librarySource = pkgs.fetchurl {
      url = "${release}/rust-src-${version}.tar.xz";
      sha256 = "bec4a2e7d914c237391f9dda1f530975d92fda6fb15b3c7ccc3053cb116f9d4e";
    };
    installPhase = ''
      runHook preInstall
      patchShebangs install.sh
      ./install.sh --prefix=$out --disable-ldconfig --without=rust-docs,rust-docs-json-preview
      mkdir source
      tar -xf $librarySource -C source --strip-components=1
      patchShebangs source/install.sh
      ./source/install.sh --prefix=$out --disable-ldconfig
      runHook postInstall
    '';
  });

  linker = pkgs.stdenv.mkDerivation (prebuilt // {
    pname = "xtensa-esp-elf";
    version = "15.3.0_20261030";
    src = pkgs.fetchurl {
      url = "https://github.com/espressif/crosstool-NG/releases/download/esp-15.3.0_20261030/xtensa-esp-elf-15.3.0_20261030-x86_64-linux-gnu.tar.xz";
      sha256 = "1685bcec2f185aca63b135ca881bdcef747ac4232504c82007b49888b70976a3";
    };
    installPhase = ''
      runHook preInstall
      cp -r . $out
      runHook postInstall
    '';
  });
}
