# Hardware plan

Written 2026-12-27, changed 2026-12-28: no switches, knobs or lights on the card, and no ESP32. Nothing in it has been
bought, wired or run on a real board. Prices are snapshots without shipping and tax.

The card is a Daisy with sockets at the back of the laptop. It is played with MIDI, and it works without the laptop's
help as long as the bay has power.

```
laptop ──USB── Daisy Seed3 ──┬── headphone amplifier ── headphones, with a volume knob
                  │          └── line out
                  ├── USB socket: a Korg nano
                  └── round MIDI, 3.5 mm: an Arturia KeyStep
```

The order of work:

1. **Desk, sound only:** one Daisy Seed3 on a breadboard plays a patch.
2. **Desk, complete:** round MIDI and the USB keyboard socket.
3. **Bay board:** a PCB with the same parts, after the open questions at the end are settled.

## Can one Daisy run the rack?

Probably. The rack's real engine was compiled for the Daisy's processor (Cortex-M7) and run in QEMU, which counts
instructions exactly. It does not count clock cycles. RackKit has measured its own parts
[on a Daisy Seed](https://rackkit.dev/guides/embedded-fit/) at about 1 to 3 cycles for each instruction, so the
percentages use that range until our program runs on a board.

The engine works in blocks of 32 samples, 2/3 ms. The Daisy has 320,000 cycles for each.

| Patch | Instructions per block | Estimated load | Memory |
| --- | --- | --- | --- |
| `poly.json`, 4 voices held | 95,000 | 30–89 % | 30 KB |
| `pads.json` | 21,000 | 6–19 % | 16 KB |
| `sequence.json` | 22,000 | 7–21 % | 13 KB |

**Safe limit: 107,000 instructions per block,** which holds even at 3 cycles each. `poly.json` is just below it, so one
Daisy is enough to start with. The board has one, with no place for a second. The first measurement will probably raise the
limit: the parts of RackKit that `poly.json` uses most, the oscillator and the filter, are near the fast end.

What each module adds, for one voice (a module in a 4-voice cable costs four times this):

| Module | Instructions per block |
| --- | --- |
| VCO | 2,800 with a steady pitch, 5,600 with a moving one |
| VCF | 2,900 |
| ADSR | 1,800–2,400 |
| VCA | 1,600 |
| Mixer | 4,200 |
| LFO | 2,800 |
| Sequencer | 3,200 |
| Clock | 1,600 |
| Divider | 4,500–5,100 |
| Euclid | 2,700 |
| Quantizer | 1,400 with a steady pitch, 5,800 with a moving one |
| Folder | 2,800 |
| Sample & Hold | 1,900 |
| Noise, Glide | 1,500 |
| Offset | 1,300 |
| Kick | 5,300 |
| Snare | 6,500 |
| Hi-Hat | 12,600 |
| Echo, once | 7,000 |
| Reverb, once | 35,600 |
| MIDI In, once for all voices | 14,600 |
| MIDI Pads | 6,900 |
| Voice Sum, once | 1,900 |
| Output, once | 4,000 |

MIDI In, MIDI Pads and Mixer cost more than their jobs should. They are the first places to look if we run short.

### The program does not fit the chip's own flash

The Daisy's processor has 128 KB of flash inside. The finished program takes 284 KB when built for speed, and
about 10 KB more for each new module. There are two builds (see `firmware/daisy/README.md`):

- **Normal, for speed:** the Daisy bootloader copies it into fast memory. There is room for 360 KB. The bootloader is
  made for C++ programs; that it also starts this one is not proven yet.
- **Small, without the bootloader:** 116 KB of the 131 KB. It needs about 75 % more instructions, and it knows only the
  modules of `sequence.json` and `poly.json`. It is for the first test of a new board.

### Echo and reverb need the memory chip

Their sound is in the Daisy's 64 MB memory chip, because an echo takes 384 KB and a reverb 544 KB. RackKit measured its
reverb on a real Daisy with the same chip: 24 % of the processor. So a patch has space for one, and `poly.json` with a
reverb may be too much. The echo took 1 %.

### Test on the first board

Send each patch in `patches/` with `rack-send`. The program measures itself with the processor's own cycle counter, and
`rack-send` shows the average and the worst block. The result replaces the estimates above.

## Which Daisy

**Daisy Seed3, the 65 MB version.** It came out in July 2026 and has the original Seed's pins and footprint, the
same processor, a newer audio chip and USB-C. The Rust library `daisy-embassy` 0.3.0 lists it as tested.

- The older Seed Rev7 also works and is the fallback, but that library's Rev7 support was last tested on 0.2.2.
- Its datasheet (v2.2, 2026-12-17) gives 51 × 18 mm, and 4.85 mm from the bottom of the board to the top of the
  USB socket. That fits under the bay's 7.8 mm ceiling if it is soldered flat, without its pin headers.
- Both headers must be soldered on for the breadboard, so check whether the shop's version comes with them.

## What to buy

Step 1, about $48. Buy this first: it proves that the engine makes sound on a real Daisy before the rest is ordered.

| Part | Price | Notes |
| --- | --- | --- |
| Daisy Seed3, 65 MB | $34.99 | [daisy.audio](https://daisy.audio/products/seed3). The store page has shown it as out of stock with a restock due; live stock could not be read on 2026-12-27 |
| Breadboard, 830 points | $5.95 | [Adafruit 239](https://www.adafruit.com/product/239) |
| 3.5 mm stereo jack for a breadboard | $0.95 | [Adafruit 1699](https://www.adafruit.com/product/1699) |
| Jumper wires, short and long | $5.90 | [Adafruit 759](https://www.adafruit.com/product/759) and [1957](https://www.adafruit.com/product/1957) |

Step 2, about $9 more.

| Part | Price | Notes |
| --- | --- | --- |
| MIDI board with isolated 3.3 V input | $6.95 | [Adafruit 4740](https://www.adafruit.com/product/4740). Round 5-pin sockets; has places for 3.5 mm ones |
| USB-A socket with loose wires, for the Korg nano | $1.95 | [Adafruit 4449](https://www.adafruit.com/product/4449). It also needs 5 V, for example from an old USB cable cut open |

Also needed: a soldering iron, a USB-C cable that carries data, and **powered speakers or an audio interface**. The
Daisy's output is line level; headphones need an amplifier, which the bay board will have.

## What plays the card

- **A Korg nano, over USB.** Which one is not decided. All of them have only USB.
  - nanoKONTROL: any knob in the rack can follow a MIDI knob, and the patch stores that. The module MIDI Buttons turns a
    row of 8 buttons into gates. Its first controller is 32 for the S buttons of a nanoKONTROL2, 48 for M and 64 for R,
    according to [Overtone](https://github.com/overtone/overtone/blob/master/src/overtone/device/midi/nanoKONTROL2.clj).
    The first R button is also the sustain pedal, and the second slider the modulation wheel. A module MIDI In on the
    same channel obeys them too.
  - nanoPAD: the module MIDI Pads turns 16 notes into 16 gates. Its first note may have to be set to match.
  - nanoKEY: the module MIDI In.
- **An Arturia KeyStep, over round MIDI.** That cable carries no power, so it also needs a USB charger or its adapter.
- Two USB devices at once need a hub, which the first version will not support.

## Wiring

On the desk the Daisy gets its power from its own USB cable.

| Daisy pin | Goes to |
| --- | --- |
| 15 (D14, receives) | MIDI board RX |
| 18, 19 (audio out left, right) | jack tip, ring |
| 20 (audio ground) | jack sleeve, and pin 40 |
| 36 (D29), 37 (D30) | USB-A socket D−, D+ |
| 38 (3.3 V out) | MIDI board power |
| 40 (ground) | the ground of everything |

The USB-A socket's 5 V must come from somewhere else: pin 39 (VIN) only takes power in. Join the grounds, but do not
connect that 5 V to the Daisy.

### The Korg's USB socket

The Daisy has a second USB port on pins 36 and 37 that can act as the computer's side of the cable. **This is the least
proven part of the plan, and a nano cannot be used without it.** The Daisy's program for it is written,
but only tested with a pretend Korg on the computer: see [the plan for it](korg-usb-plan.md).

The fallback is a USB chip beside the Daisy, the MAX3421E, for example [Adafruit 5858](https://www.adafruit.com/product/5858)
for $14.95. Until then a USB keyboard can play the card through the computer (`rack-send`).

## How a patch reaches the Daisy

- `rack-send` or the rack window sends it over the Daisy's own USB socket. The Daisy builds the new engine beside the old
  one and fades over. A refused patch leaves the old one playing.
- Each message has a checksum and ends with a zero byte, which appears nowhere else. After a damaged message the receiver
  is in step again at the next zero.
- The Daisy keeps the last patch in its flash chip and plays it after a start. It stores a patch after 5 seconds of
  playing, so one that stops the program does not come back. If the power fails in the middle, the patch before it is
  still there.

## Tools

- **Daisy:** our compiler already builds for it, and nixpkgs has `dfu-util` to install programs over USB. No debug
  probe is needed at first.
- **USB access:** Linux gives USB serial ports only to certain users, so the computer needs a rule for the Daisy. In the
  NixOS configuration (the number in the name matters: the rule has to come before 73):

  ```nix
  services.udev.packages = [
    (pkgs.writeTextDir "lib/udev/rules.d/70-rack.rules" ''
      SUBSYSTEMS=="usb", ATTRS{idVendor}=="1209", ATTRS{idProduct}=="0001", TAG+="uaccess"
      SUBSYSTEMS=="usb", ATTRS{idVendor}=="0483", ATTRS{idProduct}=="df11", TAG+="uaccess"
    '')
  ];
  ```

  These are the Daisy's program and the Daisy's installer.

## To settle before the PCB

1. **The sockets.** The bay's shell has a slot of 112 × 6.9 mm at the back, behind a clip-in cover. Chosen: 3.5 mm
   sockets, a flat volume wheel, and USB-C for the Korg, because no USB-A socket fits well. See
   [the plan of the board](schematic-plan.md).
2. **The laptop's fans.** The bay's shell holds two of the laptop's fans, and they get their power and control through
   the card. So the board needs both fan connectors and passes their wires straight through (12 V, speed, control).
   The FPGA card's project has a drawing of the connector.
3. **Power.** The bay stays off until the card has two ID resistors (330 kΩ) and a small memory chip that
   describes it. According to the laptop's firmware source, the 5 V rail then stays on while the laptop sleeps, so the
   card should play with the lid closed. We ask for it to go off at shutdown; the chip could also ask for it to stay on.
   That rail gives 2.5 A, so the 7–20 V rail isn't needed. The USB socket needs its own current limit.
4. **The USB cable inside.** The bay has one USB 2.0 port for the laptop. The Daisy's USB-C socket is not on its pins, so
   a short cable has to lead there from the board. Whether a plug fits beside the Daisy and under the ceiling is not
   checked.
5. **Updates inside the bay.** With that cable the laptop can install programs directly. The running program goes into
   its installer when the computer asks. After a broken program the bootloader still listens for 2 seconds after each
   start, so switching the bay off and on should be enough. Prove both on the desk without touching the buttons.
6. **Height.** 7.8 mm above the board and about 1.4 mm below it, less near the rear edge. The Seed3 fits when soldered
   flat.
7. **Noise.** The laptop's power may be audible. Listen for a hum on the desk with the laptop charging; the bay board
   may need filtering and an isolated audio output.

The bay facts come from the notes in `~/code/fw16/fpga/bay`. None of them has been checked on a real laptop.

## Sources

- [Daisy Seed3 datasheet](https://daisy.nyc3.cdn.digitaloceanspaces.com/products/seed3/Daisy_Seed3_datasheet.pdf) v2.2
  and [documentation](https://docs.daisy.audio/hardware/Seed3/)
- [daisy-embassy 0.3.0](https://docs.rs/crate/daisy-embassy/0.3.0/source/README.md)
- [Daisy bootloader guide](https://github.com/daisyaudio/libDaisy/blob/master/doc/md/_a7_Getting-Started-Daisy-Bootloader.md)
- Adafruit prices from its public catalogue, 2026-12-27
