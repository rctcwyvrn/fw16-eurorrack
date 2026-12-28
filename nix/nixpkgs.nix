# nixos-unstable, 2026-12-16. Same commit as the host system's flake, so GL and audio libraries
# match the running drivers. Bump both together.
import (builtins.fetchTarball {
  url = "https://github.com/NixOS/nixpkgs/archive/23bf3288d87fd6d46b0f2ef6e7050b770839f5d6.tar.gz";
  sha256 = "sha256-NxW4dvb9hbBje56jymYsBWiG0ychvcbDJknuLDnO7zE=";
})
