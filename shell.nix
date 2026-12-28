# The dev environment for the whole repo: the single source of truth for tools.
# Rust *crate* dependencies are managed by Cargo (Cargo.lock), not this file.
let
  # nixos-unstable, 2026-12-16. Same commit as the host system's flake, so GL and audio
  # libraries match the running drivers once the desktop app needs them. Bump both together.
  nixpkgs = builtins.fetchTarball {
    url = "https://github.com/NixOS/nixpkgs/archive/23bf3288d87fd6d46b0f2ef6e7050b770839f5d6.tar.gz";
    sha256 = "sha256-NxW4dvb9hbBje56jymYsBWiG0ychvcbDJknuLDnO7zE=";
  };

  # Plain nixpkgs rustc has no core library for the Daisy's chip. This is the commit RackKit
  # itself pins (2026-11-18), so we build with a toolchain RackKit is tested on.
  rustOverlay = import (builtins.fetchTarball {
    url = "https://github.com/oxalica/rust-overlay/archive/6b05b928a40211beecaaa294e6f719aa2145a2a8.tar.gz";
    sha256 = "1ymhdc8xpv3m5xwry1wxiynpgxbhf52f36k7p284i0swrhg9ss2x";
  });
in
{ pkgs ? import nixpkgs { overlays = [ rustOverlay ]; } }:

let
  # The rack window opens these at run time, so the linker does not know them.
  windowLibraries = with pkgs; [
    wayland
    libxkbcommon
    libGL
    vulkan-loader
    libx11
    libxcursor
    libxi
    libxcb
  ];

  # Loads programs that are too big for the Daisy's own flash. libDaisy, 2026-12, MIT license.
  # "intdfu" listens on the Daisy's own USB socket, for 2 seconds after each start.
  daisyBootloader = pkgs.fetchurl {
    url = "https://raw.githubusercontent.com/daisyaudio/libDaisy/d74d16d43e4b3079725552ea9bbabc0114292ce7/core/dsy_bootloader_v6_4-intdfu-2000ms.bin";
    sha256 = "0dgcp6wa0r0ay26jb69s18nax47dl0cichx2xgdybr95srmnnabn";
  };
in
pkgs.mkShell {
  DAISY_BOOTLOADER = daisyBootloader;
  LD_LIBRARY_PATH = pkgs.lib.makeLibraryPath windowLibraries;
  packages = [
    (pkgs.rust-bin.stable."1.100.0".default.override {
      extensions = [ "rust-src" "rustfmt" "clippy" "llvm-tools" ];
      # Cortex-M7, the Daisy Seed: checked now so rack-graph stays portable.
      targets = [ "thumbv7em-none-eabihf" ];
    })
    pkgs.gcc
    pkgs.pkg-config
    pkgs.alsa-lib # sound and MIDI of the desktop app
    pkgs.cargo-binutils # rust-objcopy, for the Daisy's program file
    pkgs.dfu-util # installs it over USB
  ];
}
