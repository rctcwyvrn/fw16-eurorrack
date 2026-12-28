# The Korg on the Daisy's second USB port

A Korg nano has only USB, and expects a computer at the other end. The Daisy has to play that part on pins 36 and 37.
This is the plan for that program. It is written and passes its tests on the computer. **It has not run on a board.**

## What a trial build showed (2026-12-28)

- **The parts are released now.** `embassy-usb` 0.7.0 finds devices and reads USB MIDI, and
  `embassy-usb-synopsys-otg` 0.5.0 drives this kind of port. Both came out on 2026-12-07.
- **Only the start of the port is missing** in the library for our chip, `embassy-stm32` 0.6.0: about 40 lines, which its
  development version has. We write them ourselves until its next release.
- **No upgrade of the rest.** A trial with all of this compiles beside the versions we use. The Daisy's own socket keeps
  its older `embassy-usb` 0.6.0.
- **It needs more room.** The program grows from 295 to 338 KB, and its region holds 328 KB (320 KiB).
- Daisy's own C library uses the same port, pins and speed for MIDI devices, so the hardware can do it.

## What gets built

| File | Purpose |
| --- | --- |
| `crates/rack-usb-midi/src/listen.rs` | Waits for a device, reads its MIDI, starts again when it is pulled out. Knows no hardware |
| `crates/rack-usb-midi/src/sounding.rs` | Remembers which keys, pedal and pitch bend the device holds, to let them go when it is pulled out |
| `crates/rack-usb-midi/tests/` | A pretend Korg on the computer, see below |
| `firmware/daisy/src/host_port.rs` | Starts the port: pins, power, clock, interrupt |
| `firmware/daisy/src/korg.rs` | Joins the two and hands the notes to the card, like `round_midi.rs` |

Changed: `Cargo.toml` (the new libraries, `embassy-sync` 0.9.0), `main.rs`, and `memory/bootloader.x`.

## Decisions

- **The program's region grows from 320 to 352 KiB, and the heap shrinks from 192 to 160 KiB.** That leaves 20 KB for new
  modules. Making only the USB libraries small was tried, and saved 1 KB. Every patch in
  `patches/` has to fit the smaller heap twice, because the old engine is still there while the new one is built. The
  largest one, `poly.json`, needs 86 KB for that; a test in `rack-player` watches it.
- **The small program goes without the Korg.** It is for the first sound of a new board and has only 128 KB. The Korg needs
  the Daisy bootloader.
- **The port's interrupt ranks below the sound.** The driver asks an idle device for news without a pause. That uses up
  the processor's free time, so it must never delay the sound.
- **Waiting for the unplugging runs beside the reading.** The driver reports it only to someone who waits for it.
- **System exclusive messages are dropped.** Their pieces would look like short messages.
- **One device, no hub.** A device without MIDI is ignored until it is pulled out.

## Tests on the computer

The driver sits behind an interface, so a pretend port with a pretend Korg can take its place:

1. Notes, knobs and pitch bend arrive in the right order, also several in one packet.
2. Pulled out with a key and the pedal down: both are let go.
3. Plugged in again: it plays again.
4. A device without MIDI, a damaged description and a failed transfer do not stop the program.
5. A system exclusive message passes without a sound.

Five mistakes were planted in copies of the program, and the tests caught each one.

They cannot show whether the port itself starts.

## Test on the desk

Needs step 2 of [the parts](hardware-plan.md#what-to-buy), 5 V for the socket, and the Korg.

1. The Daisy alone: note the load that `rack-send` shows.
2. Plug the Korg in: with `patches/poly.json` (nanoKEY) or `patches/pads.json` (nanoPAD) it plays.
3. Listen for crackling while it is idle, and compare the load with step 1.
4. Pull it out with a key held: the note ends. Plug it in ten times: it works each time.
5. Start the Daisy with the Korg already plugged in.

**If it does not work:** compare with Daisy's C example `MIDI_USBH_Input` on the same wires. If that works, the fault is in
our program. If not, it is in the wiring, the power or the port, and the USB chip MAX3421E is the way out. That chip would
change the board, so no copper is drawn before this test.

## Later

- A module that turns the nanoKONTROL's buttons into gates.
- Replace `host_port.rs` when `embassy-stm32` has released its own.
