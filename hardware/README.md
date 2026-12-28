# The circuit board

So far only the schematic of the 16 switches on the balcony: `balcony/balcony.kicad_pro`, for
KiCad 10. The board file is still empty. Its size waits for the cardboard test and the rest of
the wiring for the desk test, see `docs/hardware-plan.md`.

Claude changes these files with the Konnect tools and never as text.

After a change of the schematic, from `nix-shell` in this folder:

```sh
cd balcony
kicad-cli sch erc --exit-code-violations -o /dev/stdout balcony.kicad_sch
python3 check_wiring.py    # compares it with the ESP32's program
```

The footprint of the Kailh Choc V1 switch is in `balcony/balcony.pretty`, because KiCad has none.
Its holes are those of the [kiswitch](https://github.com/kiswitch/kiswitch) library. Try it with a
real switch on a paper print before ordering a board.
