# The circuit board

The schematic of the bay board, `card/card.kicad_pro`, for KiCad 10. [The plan](../docs/schematic-plan.md) explains it.
The board has all parts in place, but no copper traces yet.

Claude changes the KiCad files with the Konnect tools and never as text.

After a change of the schematic, from `nix-shell` in this folder:

```sh
cd card
kicad-cli sch erc --exit-code-violations -o /dev/stdout card.kicad_sch
python3 check_wiring.py    # compares it with the plan
```

`card/lib` has the parts that KiCad lacks. The bay connector and the fan connector come from the FPGA card's project.

Two footprints are our own, drawn from the datasheets and not yet tried with the real parts: the USB-C socket and the
volume wheel. The wheel's two slots are not fully dimensioned in its datasheet, so measure a real one before ordering
boards. The Daisy's is from its datasheet too, and `Bay_board` holds the outline and the big holes, because Konnect can
only draw rectangular boards.

KiCad's board check still reports the bay connector's own pads, the amplifier's small holes and the two jumpers: they
need finer limits than KiCad's defaults. Set those when a board maker is chosen. It also reports label overlaps.
