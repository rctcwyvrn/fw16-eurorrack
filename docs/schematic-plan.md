# The bay board: blocks and pins

Written 2026-12-28. The schematic is in [`hardware/card`](../hardware/README.md). Nothing has been built.

## The slot in the back

Framework's bay shell has a slot in its rear wall, closed by a separate clip-in "IO cover". Our sockets go there, behind
a printed cover with holes. Measured in Framework's 3D model (`FW_UMA_MODULE_REF_0.stp`), not on a real laptop:

- 112 mm wide, 6.9 mm high: from 0.9 mm below to **6.0 mm above the top of a 1.2 mm board**. The wall is 2 mm thick.
- Framework's board starts 4 mm inside the outer face. Nothing is in the way up to the wall, so **our board edge goes
  to 2.4 mm** where the sockets are. The floor is 1.8 mm below the board's top, so 0.6 mm is left under the board.
- Inside, there are 10 mm or more above the first 10 mm of the board. A rubber filler lies there in an empty shell and
  has to come out.

Checked against drawings on 2026-12-28. Heights are above the top of the board; "stock" is JLCPCB's that day.

| Part | Fits? |
| --- | --- |
| 3.5 mm socket: SJ-3523-SMT, three times | yes: 5.0 mm high. Its 2.5 mm nose ends level with the outer face, which it has to, because the handle of a plug is too thick for the slot. 1401 in stock |
| Volume wheel: ALPS RK10J12R0A0B, two times 10 kΩ, 15A curve | yes: 2.5 mm high, 14 mm across. 329 in stock. Its rim ends about 1 mm inside the outer face, so it needs a printed disc of about 19 mm on top |
| USB-C for the Korg: Same Sky UJ20-C-H-G-SMT-15B-P16-TR-X7 | yes: 4.7 mm high, opening 2.35 mm above the board, 0.8 mm inside the outer face. Not at JLCPCB; other shops not checked |

The handle of a USB-C plug comes almost up to the socket, so it has to pass the slot too. It may be 6.5 mm high, and
then fills the slot from 0.9 mm below to 5.6 mm above the board: no room to spare at the bottom. Most plugs are thinner.
Usual USB-C sockets have their opening at 1.6 mm and would stop thick plugs.

USB-A was dropped: sunk sockets sit too low for the slot, usual ones too high, and a 6.3 mm high one would have had 0.1
to 0.2 mm to spare. The Korg needs an adapter from USB-C to USB-A, or a cable with USB-C at the end.

## How the laptop recognises the card

- **ID resistors, 330 kΩ:** the laptop wants to read board type 12 on both pins. Framework's table for input modules
  pairs 12 with 330 kΩ, and [a builder's card](https://community.frame.work/t/framework-16-pcie-x-16-slot-for-expansion-bay/77257?page=4)
  read 12 with it. A reading of 15 means no contact: then check the screws at the bay connector.
- **Memory chip:** [what is in it and how to write it](../hardware/README.md#the-memory-chips-contents).
- Not known: how the laptop's BIOS treats a card of this type that has no PCIe device on it.

## Blocks

| Block | Parts | Connects to |
| --- | --- | --- |
| Bay connector | the two FXBeam fields, from the FPGA card's library | see below |
| Identity | 330 kΩ from ID0 and from ID1 to ground; 24LC32 memory at 0x50, 100 nF, write-protect jumper | 3V3_ALW, I2C_*_ALW |
| Fans | two AFC58-S04FIA-R1, 10 µF | straight through |
| Power | filter for the Daisy, a second one for the headphone amplifier | 5V_ALW |
| Daisy | one Seed3, soldered flat | |
| Laptop USB | small plug on the board, short cable to the Daisy's own USB-C socket; its 5 V wire is dead unless a jumper is soldered | USB+, USB− |
| Korg USB | USB-C socket, TPS2051C switch with a 0.5 A limit, two 56 kΩ that announce a host with 0.5 A, USBLC6-2 protection. Its 5 V is always on | pins 36, 37, 5V_ALW |
| Round MIDI | 3.5 mm socket type A, 220 Ω, 1N4148, H11L1M, pull-up | pin 15 |
| Line out | 3.5 mm socket | pins 18, 19 |
| Headphones | stereo thumbwheel, TPA6132A2 amplifier at 0 dB, 3.5 mm socket | pins 18, 19 |

The wheel sits before the amplifier, so the line out stays at full level. The TPA6130A2 from the earlier plan sets its
volume by commands from a program and is not needed for that.

## Bay connector

| Pads | Signal | Goes to |
| --- | --- | --- |
| P27–P30 | 5V_ALW | power, Korg USB |
| P34–P37 | 3V3_ALW | memory only |
| P56, P57 | USB+, USB− | laptop USB |
| P60, P61 | I2C_CLK_ALW, I2C_DAT_ALW | memory |
| P64, S73 | ID0, ID1 | 330 kΩ each |
| P65 | 12V_FAN | both fan connectors, pin 1 |
| P68, P66 | Fan0_SPEED, Fan0_PWM | fan connector 0, pins 2, 3 |
| P69, P67 | Fan1_SPEED, Fan1_PWM | fan connector 1, pins 2, 3 |
| P59, P62, P63, P72, P73 and others that may help | | test pads |
| all other signals, VSYS_GPU too | | not connected |

## Daisy pins

| Pin | Use |
| --- | --- |
| 14 | nothing, but the program sets it as MIDI output |
| 15 | round MIDI in |
| 18, 19 | sound, left and right |
| 20, 40 | sound ground and ground, joined at the Daisy |
| 36, 37 | Korg USB D−, D+ |
| 38 | 3.3 V for the MIDI input |
| 39 | 5 V in |

## Where the parts sit

Seen from above, with the back of the laptop at the top. From left to right along the back edge: volume wheel,
headphones, line out, a gap for a part of the shell, round MIDI, USB-C for the Korg.

- The Daisy lies on the left behind the wheel, with its USB socket to the right and its sound pins near the wheel. There
  are 30 mm between it and the plug on the board for the short USB cable.
- Framework puts a metal plate 0.1 mm under the first 15 mm of the board, and leaves 0.3 mm up to 23 mm. So the Daisy's
  pins start at 24 mm. Below them are 1.4 mm: cut them short.
- The Daisy is 4.9 mm high soldered flat, about 7.4 mm on the pins it may come with. There is room for 8.6 mm.
- One fan connector at each side, where Framework's model has the ends of the fan cables. Which fan is "0" is not known
  yet, and neither is which side of the cable has its contacts.

## To prove on the desk first

- The Daisy's own USB socket must work with a cable that carries no 5 V, also in both installers. The board already
  powers the Daisy, and two sources should not meet.
- The Korg's USB socket.
- 5 V from the laptop may hum. If the filter is not enough, the board needs a separate quiet supply.
