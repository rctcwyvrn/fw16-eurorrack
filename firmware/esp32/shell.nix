# The tools for the ESP32's program. They have a shell of their own because Espressif's compiler
# would take the place of the normal one. Rust *crate* dependencies are managed by Cargo.
{ pkgs ? import ../../nix/nixpkgs.nix { } }:

let
  espressif = import ../../nix/espressif-rust.nix { inherit pkgs; };
in
pkgs.mkShell {
  # lets this stable compiler build the standard library, which nobody ships for this chip
  RUSTC_BOOTSTRAP = 1;
  packages = [
    espressif.rust
    espressif.linker
    pkgs.gcc # for build scripts
    pkgs.espflash # installs the program over USB
  ];
}
