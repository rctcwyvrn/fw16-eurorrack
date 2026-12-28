# Framework 16 rack

A modular synth for the Framework 16's expansion bay, built on [RackKit](https://rackkit.dev). So far it runs on
the computer: a rack of real modules, patched with cables and played from the virtual balcony, a MIDI keyboard or
the computer's keys. The programs for [the Daisy](firmware/daisy/README.md) and [the ESP32](firmware/esp32/README.md) are
written but have not run on a board yet. See also [the hardware plan](docs/hardware-plan.md).

```sh
nix-shell
cargo run --release -p rack-app                            # an empty rack
cargo run --release -p rack-app -- patches/balcony.json    # play the switches with 1 to 8 and Q to I
cargo run --release -p rack-app -- patches/poly.json       # choose "Piano" or use a MIDI keyboard
cargo run --release -p rack-app -- patches/drums.json      # a beat; the switches play a bass over it
cargo run --release -p rack-app -- patches/space.json      # plays by itself, with echo and reverb
cargo run --release -p rack-sim -- patches/sequence.json   # play a patch without the window
cargo test --workspace
```

In the rack window:

- **Cables:** drag from one socket to another. Drag a cable out of an input to move it or remove it.
- **Knobs:** drag up and down, slowly with Shift. A double click resets. A right click lets a knob follow one on a
  MIDI keyboard.
- **Send to card:** plays the patch on the card, which keeps it. Later changes need another click.
- **Modules:** add them from the menu, drag them by their title, right-click the title to remove them.

The crates:

- `crates/rack-graph`: the patch format and the engine. It is `no_std`, so it can also run on the Daisy.
- `crates/rack-modules`: the modules, one per file.
- `crates/rack-player`: changing the patch while it plays, and the card's answers to messages. Also `no_std`.
- `crates/rack-panel`: switches, knobs, lights and the stored patch, for the ESP32. Also `no_std`.
- `crates/rack-link`: the messages between the computer, the ESP32 and the Daisy. Also `no_std`.
- `crates/rack-host`: sound output and MIDI input on the computer.
- `crates/rack-app`: the rack window.
- `crates/rack-sim`: a player for the terminal.
- `crates/rack-send`: the connection to the card, and a program that sends a patch and plays it from a MIDI keyboard.
- `firmware/daisy` and `firmware/esp32`: the programs for the two boards. Each is a workspace of its own.

Licensed under the GPLv3, as RackKit's core requires.
