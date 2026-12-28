# The circuit board

The schematic of the bay board, `card/card.kicad_pro`, for KiCad 10. [The plan](../docs/schematic-plan.md) explains it.
The board file is still empty.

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
boards. The Daisy has no footprint yet.
