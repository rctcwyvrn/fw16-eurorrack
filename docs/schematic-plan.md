# The bay board: blocks and pins

Written 2026-12-28. The schematic is in [`hardware/card`](../hardware/README.md). Nothing has been built.

## The slot in the back

Framework's bay shell has a slot in its rear wall, closed by a separate clip-in "IO cover". Our sockets go there, behind
a printed cover with holes. Measured in Framework's 3D model (`FW_UMA_MODULE_REF_0.stp`), not on a real laptop:

- 112 mm wide, 6.9 mm high: from 0.9 mm below to **6.0 mm above the top of a 1.2 mm board**. The wall is 2 mm thick.
- The board starts 4 mm inside the outer face, so sockets have to stand out over its edge.
- Inside, there are 10 mm or more above the first 10 mm of the board. A rubber filler lies there in an empty shell and
  has to come out.

Checked against drawings on 2026-12-28. Heights are above the top of the board; "stock" is JLCPCB's that day.

| Part | Fits? |
| --- | --- |
| 3.5 mm socket: SJ-3523-SMT, three times | yes: 5.0 mm high, and its 2.5 mm nose reaches into the wall. 1401 in stock |
| Volume wheel: ALPS RK10J12R0A0B, two times 10 kΩ, 15A curve | yes: 2.5 mm high, 14 mm across. 329 in stock. Its rim ends about 1 mm inside the outer face, so it needs a printed disc of about 19 mm on top |
| USB-A for the Korg | only with the middle of the opening 1.4 to 3.7 mm high, see below |

The metal of a USB-A plug is 4.5 mm high and has to pass the slot, which gives those limits. The socket itself can stay
behind the wall: a plug that is fully in still leaves 2.3 to 2.9 mm between its handle and the socket, and the wall is
2 mm.

- Sockets sunk deep into the board are too low: Walta D02-0857-04001 has its middle at 0.7 mm, D02-0863-04002 at −0.8 mm.
- Usual sockets on top of the board are too high: Kycon KUSBX has it at about 4.2 mm.
- A 6.3 mm high socket on top of the board would be at about 3.6 mm, with 0.1 to 0.2 mm to spare. SHOU HAN AF 10.0 HC6.3
  (C456017) seems to be one, going by its name only. Its drawing has not been read.

## Blocks

| Block | Parts | Connects to |
| --- | --- | --- |
| Bay connector | the two FXBeam fields, from the FPGA card's library | see below |
| Identity | 330 kΩ from ID0 and from ID1 to ground; 24LC32 memory at 0x50, 100 nF, write-protect jumper | 3V3_ALW, I2C_*_ALW |
| Fans | two AFC58-S04FIA-R1, 10 µF | straight through |
| Power | filter for the Daisy, a second one for the headphone amplifier | 5V_ALW |
| Daisy | one Seed3, soldered flat | |
| Laptop USB | small plug on the board, short cable to the Daisy's own USB-C socket; its 5 V wire is dead unless a jumper is soldered | USB+, USB− |
| Korg USB | USB-A socket, TPS2051C switch with a 0.5 A limit, USBLC6-2 protection | pins 36, 37, 5V_ALW |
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

## To prove on the desk first

- The Daisy's own USB socket must work with a cable that carries no 5 V, also in both installers. The board already
  powers the Daisy, and two sources should not meet.
- The Korg's USB socket.
- 5 V from the laptop may hum. If the filter is not enough, the board needs a separate quiet supply.
