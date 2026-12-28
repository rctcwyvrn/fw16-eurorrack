# The ESP32's program

It reads the switches, the knobs and the round MIDI socket for the Daisy, lights the pressed switches, and stores one
patch, so that the card plays without the laptop. **It has not run on a real board yet**, but most of it has run in
Espressif's emulator. The knobs, the lights, real key presses and the USB port have not.

## Install it

Wire the boards as in [the plan](../../docs/hardware-plan.md#wiring). Connect the ESP32 board's socket marked **USB**,
not the one marked UART. Then, in this folder:

```sh
nix-shell
cargo run --release
```

The first `nix-shell` downloads Espressif's compiler, about 1.3 GB on disk. If the board is not found, hold BOOT,
press and release RESET, release BOOT, and try again. Installing the program again keeps the stored patch.

## Use it

In the main folder, in its own `nix-shell`:

```sh
cargo run -p rack-send -- patches/balcony.json
```

The card plays the patch and stores it. From then on it plays the patch by itself after each start. Another patch
replaces it, and a patch that the Daisy refuses is not stored. The switches do not react for a moment while it is stored.

## Where things are

The decisions are in `crates/rack-panel`, which has its tests on the computer. The files here only connect it to the
pins. Both boards must have the same version of the messages; `rack-send` says so if they don't.
