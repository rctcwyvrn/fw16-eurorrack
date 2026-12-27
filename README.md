# Framework 16 rack

A modular synth for the Framework 16's expansion bay, built on [RackKit](https://rackkit.dev). So far it runs on
the computer: patches of real modules, played from a MIDI keyboard or the computer's keys. The hardware comes later.

```sh
nix-shell
cargo run --release -p rack-sim -- patches/sequence.json   # plays by itself
cargo run --release -p rack-sim -- patches/poly.json       # play a w s e d f ..., or a MIDI keyboard
cargo run --release -p rack-sim -- --list-midi
cargo test --workspace
```

- `crates/rack-graph`: the patch format and the engine. It is `no_std`, so it can also run on the Daisy.
- `crates/rack-modules`: the modules, one per file.
- `crates/rack-sim`: the player for the computer.

Licensed under the GPLv3, as RackKit's core requires.
