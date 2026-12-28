# Hardware plan

Written 2026-12-27. This is a plan: nothing in it has been bought, wired or run on a real board. Prices are
snapshots without shipping and tax.

The order of work:

1. **Desk, sound only:** one Daisy Seed3 on a breadboard plays a patch.
2. **Desk, complete:** an ESP32-S3 adds switches, knobs, lights and MIDI, and passes patches on to the Daisy.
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
| `balcony.json` | 23,000 | 7–21 % | 16 KB |
| `sequence.json` | 22,000 | 7–21 % | 13 KB |

**Safe limit: 107,000 instructions per block,** which holds even at 3 cycles each. `poly.json` is just below it, so one
Daisy is enough to start with, and the second footprint stays empty. The first measurement will probably raise the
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
| Balcony | 8,900 |
| Voice Sum, once | 1,900 |
| Output, once | 4,000 |

MIDI In, Balcony and Mixer cost more than their jobs should. They are the first places to look if we run short.

### The program does not fit the chip's own flash

The Daisy's processor has 128 KB of flash inside. The finished program takes 294 KB when built for speed, and
about 10 KB more for each new module. There are two builds (see `firmware/daisy/README.md`):

- **Normal, for speed:** the Daisy bootloader copies it into fast memory. There is room for 327 KB. The bootloader is
  made for C++ programs; that it also starts this one is not proven yet.
- **Small, without the bootloader:** 115 KB of the 131 KB. It needs about 75 % more instructions, and it knows only the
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

Step 2, about $87 more.

| Part | Price | Notes |
| --- | --- | --- |
| ESP32-S3-DevKitC-1, any memory size | about $15 | DigiKey, Mouser or Amazon. Adafruit no longer sells it |
| Key grid with a light under each key | $29.95 | [Adafruit 5157](https://www.adafruit.com/product/5157), 5 × 6 keys; snap off 3 rows of 6 and use 16 |
| Key switches, 2 packs of 10 | $13.90 | [Adafruit 4953](https://www.adafruit.com/product/4953) or any MX type |
| See-through keycaps, 2 packs of 10 | $9.90 | [Adafruit 4956](https://www.adafruit.com/product/4956) |
| 10K potentiometers, 4 | $3.80 | [Adafruit 562](https://www.adafruit.com/product/562) |
| MIDI board with isolated 3.3 V input | $6.95 | [Adafruit 4740](https://www.adafruit.com/product/4740). Round 5-pin sockets; has places for 3.5 mm ones |
| USB-A socket with loose wires, for a USB keyboard | $1.95 | [Adafruit 4449](https://www.adafruit.com/product/4449) |
| Second breadboard | $5.95 | as above |

Also needed: a soldering iron, two USB cables that carry data (USB-C for the Seed3), and **powered speakers or an
audio interface**. The Daisy's output is line level; headphones need an amplifier, which the bay board will have.

The card takes a keyboard both ways, without the laptop's help: a round MIDI socket and a USB-A socket. The keyboard
to test with is an Arturia KeyStep, which has both. Its round MIDI cable carries no power, so it then also needs a USB
charger or its own adapter. Over the USB socket, one cable carries its notes and its power.

The desk uses full-size MX switches because the ready-made low-profile boards were out of stock. The balcony itself
would use low-profile Kailh Choc switches.

## Wiring

```
laptop ──USB── ESP32-S3 ──serial── Daisy Seed3 ── line out ── speakers
                  │                    │
   switches, lights, knobs,       USB-A socket for a keyboard,
   round MIDI socket              and its own USB for installs and tests
```

On the desk each board gets power from its own USB cable. Join their grounds, but not their 5 V.

| Daisy pin | Goes to |
| --- | --- |
| 14 (D13, sends) | ESP32 GPIO 18 |
| 15 (D14, receives) | ESP32 GPIO 17 |
| 18, 19 (audio out left, right) | jack tip, ring |
| 20 (audio ground) | jack sleeve, and pin 40 |
| 40 (ground) | ESP32 ground |
| 36 (D29), 37 (D30) | USB-A socket D−, D+ |

The USB-A socket gets its 5 V from the ESP32 board's 5V pin and its ground from the common ground.

| ESP32-S3 pin | Goes to |
| --- | --- |
| GPIO 1, 2, 4, 5 | the middle pins of the 4 knobs; their outer pins go to 3.3 V and ground |
| GPIO 6 to 11 | the 6 key columns, from the left (they read) |
| GPIO 12, 13, 14 | the 3 key rows, from the top (they send) |
| GPIO 16 | MIDI board RX |
| GPIO 17, 18 | the Daisy, as above |
| GPIO 21 | the lights' data input, at the right end of the top row |
| 3.3 V | knobs, MIDI board, and the lights at low brightness |

Snap off the **top** three rows of the key grid, seen from above with its label upright. Its lights form one chain that
runs back and forth, and in other rows it runs the other way. The diodes and the chain were read from
[Adafruit's board file](https://github.com/adafruit/Adafruit-NeoKey-Snap-Apart-PCB). The switches count from the left,
row by row, and the last two keys stay empty.

Leave these ESP32 pins free: 0, 3, 45, 46 (read at start-up), 19, 20 (USB), 26 to 37 (memory on some versions),
38, 48 (the board's own light) and 43, 44 (its log).

### The USB keyboard socket

The Daisy has a second USB port on pins 36 and 37 that can act as the computer's side of the cable. The ESP32 can't
take this job, because its only USB port is busy with the laptop.

This is the least proven part of the plan, and the Daisy's program does not do it yet. The driver for this job only
exists in the unreleased version of the Rust library, so it is best written when it can be tried on a board. The
fallback is a MAX3421E USB chip on the ESP32, for example [Adafruit 5858](https://www.adafruit.com/product/5858) for
$14.95. Until then a USB keyboard can play the card through the computer (`rack-send`).

## How a patch reaches the Daisy

- `rack-send` sends the patch over USB to the ESP32, which passes it to the Daisy and stores it once the Daisy accepts
  it. There is room for one patch.
- After a start of either board the ESP32 sends the stored patch, the switches and the knobs again, so the card plays
  without the laptop. If the power fails while a patch is being stored, the one before it is still there.
- The serial link runs at 1 Mbit/s. `poly.json` takes 422 bytes, so it arrives in about 4 ms.
- Each message has a checksum and ends with a zero byte, which appears nowhere else. After a damaged message the receiver
  is in step again at the next zero.
- The Daisy builds the new engine beside the old one and fades over, as the rack window does. A refused patch leaves
  the old one playing.
- The messages are in the crate `rack-link`, which the computer, the ESP32 and the Daisy share.
- The Daisy also takes the same messages over its own USB socket, so the desk needs no ESP32 at first.

## Tools

- **Daisy:** our compiler already builds for it, and nixpkgs has `dfu-util` to install programs over USB. No debug
  probe is needed at first.
- **ESP32-S3:** standard Rust can't compile for this chip. Espressif publishes its own build of the same version,
  1.100.0, and it needs Espressif's linker too. nixpkgs has neither, so `nix/espressif-rust.nix` fetches both as pinned
  downloads. nixpkgs does have `espflash` for installing programs.
- **USB access:** Linux gives USB serial ports only to certain users, so the computer needs a rule for the boards. In the
  NixOS configuration (the number in the name matters: the rule has to come before 73):

  ```nix
  services.udev.packages = [
    (pkgs.writeTextDir "lib/udev/rules.d/70-rack.rules" ''
      SUBSYSTEMS=="usb", ATTRS{idVendor}=="303a", ATTRS{idProduct}=="1001", TAG+="uaccess"
      SUBSYSTEMS=="usb", ATTRS{idVendor}=="1209", ATTRS{idProduct}=="0001", TAG+="uaccess"
      SUBSYSTEMS=="usb", ATTRS{idVendor}=="0483", ATTRS{idProduct}=="df11", TAG+="uaccess"
    '')
  ];
  ```

  These are the ESP32, the Daisy's program and the Daisy's installer.
- RackKit has not been tested on the ESP32. That doesn't matter here: the ESP32 makes no sound.

## To settle before the PCB

The bay facts come from the notes in `~/code/fw16/fpga/bay`. None of them has been checked on a real laptop.

1. **Playing position.** The balcony is behind the hinge, so the laptop is turned around to play, best with the lid
   closed: an open screen leans over the shelf. Switch 1 is therefore on the left as seen from the back. Framework's
   graphics module reaches about 20 mm behind the laptop, enough for one row of 16 switches at 18 mm spacing (288 mm).
   Tape a cardboard strip that size to the back and try it. The knobs and the sockets for headphones, line out,
   MIDI and USB need room too. A round MIDI socket is too tall for a slim shelf, so the bay uses the 3.5 mm kind with an
   adapter cable.
2. **Power.** The bay stays off until the card has two ID resistors (probably 330 kΩ) and a small memory chip that
   describes it. According to the laptop's firmware source, the 5 V rail then stays on while the laptop sleeps, and
   perhaps when it is shut down; playing with the lid closed depends on this. That rail gives 2.5 A, which should be
   plenty even with a USB keyboard on it, so the 7–20 V rail isn't needed. The USB socket needs its own current limit.
   Measure the real current on the desk.
3. **Updates inside the bay.** The bay's single USB 2.0 port goes to the ESP32, so Daisy updates must travel over the
   serial link. The Daisy's built-in installer uses its own USB socket, which can't be reached inside the bay, so this
   update path must be proven on the desk first.
4. **Height.** 7.8 mm above the board and about 1.4 mm below it, less near the rear edge. The Seed3 fits when soldered
   flat. Jacks, switches and knobs must go on the balcony.
5. **Wireless.** The metal around the bay may block the ESP32's antenna. Put the antenna on the balcony, or leave
   wireless MIDI out.
6. **Noise.** The laptop's power may be audible. Listen for a hum on the desk with the laptop charging; the bay board
   may need filtering and an isolated audio output.

## Sources

- [Daisy Seed3 datasheet](https://daisy.nyc3.cdn.digitaloceanspaces.com/products/seed3/Daisy_Seed3_datasheet.pdf) v2.2
  and [documentation](https://docs.daisy.audio/hardware/Seed3/)
- [daisy-embassy 0.3.0](https://docs.rs/crate/daisy-embassy/0.3.0/source/README.md)
- [Daisy bootloader guide](https://github.com/daisyaudio/libDaisy/blob/master/doc/md/_a7_Getting-Started-Daisy-Bootloader.md)
- [ESP32-S3-DevKitC-1 v1.1 guide](https://docs.espressif.com/projects/esp-dev-kits/en/latest/esp32s3/esp32-s3-devkitc-1/user_guide_v1.1.html)
- [Espressif's Rust builds](https://github.com/esp-rs/rust-build/releases)
- Adafruit prices from its public catalogue, 2026-12-27
