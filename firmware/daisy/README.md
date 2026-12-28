# The Daisy's program

It plays patches that arrive over the Daisy's own USB socket, and MIDI from there, from a round MIDI socket on pin 15,
and from a USB device such as a Korg nano on pins 36 and 37. **It has not run on a real board yet.**
It is made for the Daisy Seed3; add `--no-default-features --features seed_1_2` for a Seed Rev7.

## The first test of a new board

Connect the Daisy over USB, and pins 18, 19 and 20 to the speakers as in [the plan](../../docs/hardware-plan.md#wiring).
Turn the speakers down.

1. Put the Daisy into its installer: hold BOOT, press and release RESET, release BOOT.
2. In this folder, inside `nix-shell ../../shell.nix`:

   ```sh
   cargo run --profile small --features alone
   ```

3. The light on the board goes on, and `patches/sequence.json` starts by itself. A fast blinking light
   means that the program stopped with an error.
4. In the main folder, play something else. A MIDI keyboard on the computer plays along:

   ```sh
   cargo run -p rack-send -- patches/poly.json
   ```

It shows how busy the Daisy is once a second. Above 100 % the sound breaks up.

## The normal program

It is faster but too big for the chip's own flash, so the Daisy bootloader has to load it.

1. Once for each board: put the Daisy into its installer as above, and run `./install-bootloader.sh`.
2. Press RESET, and then BOOT while the light pulses. The bootloader now waits.
3. `cargo run --release`

From then on, step 3 is enough: the running program restarts into the installer by itself. If a program is broken, use
the buttons again. Without them, for example inside the laptop, start `cargo run --release` and then switch the Daisy
off and on: the bootloader listens for 2 seconds after each start.

## The stored patch

The Daisy keeps the last patch and plays it at the next start. A patch is stored after it has played for 5 seconds, so
one that stops the program does not come back. While it is stored, notes may come up to about half a second late.

## Not there yet

- The small program does not listen to the USB device on pins 36 and 37. A hub does not work with either program.
- Echo and Reverb keep their sound in the 64 MB memory chip. The program tests the chip at the start. If the test fails,
  everything else still plays, but a patch with one of these modules stops the program (fast blinking light).
  A stored patch does not play then; `sequence.json` does.
- The small program knows only the modules of `sequence.json` and `poly.json`, and refuses other patches.
