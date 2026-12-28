# The tools for the circuit board. They have a shell of their own because only the board needs them.
{ pkgs ? import ../nix/nixpkgs.nix { } }:

pkgs.mkShell {
  packages = [
    pkgs.kicad-small # KiCad 10, and kicad-cli for checks; "small" leaves out the 3D models
    pkgs.python3 # runs balcony/check_wiring.py
  ];
}
