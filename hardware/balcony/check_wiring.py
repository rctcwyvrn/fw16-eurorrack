"""Compares the wires of the schematic with the order that the ESP32's program expects.

Run it in this folder. It takes the connections from kicad-cli, so it sees what KiCad sees.
crates/rack-panel/src/grid.rs has the order and firmware/esp32/src/keys.rs the direction.
"""

import subprocess
import sys
import tempfile
import xml.etree.ElementTree as xml

ROWS, COLUMNS, SWITCHES = 3, 6, 16


def nets_by_pin(schematic):
    with tempfile.NamedTemporaryFile(suffix=".xml") as file:
        command = ["kicad-cli", "sch", "export", "netlist", "--format", "kicadxml"]
        subprocess.run([*command, "-o", file.name, schematic], check=True, stdout=subprocess.DEVNULL)
        nets = xml.parse(file.name).getroot().iter("net")
        return {
            (node.get("ref"), node.get("pin")): net.get("name") for net in nets for node in net.iter("node")
        }


def main(schematic):
    pins = nets_by_pin(schematic)
    assert len(pins) == SWITCHES * 4 + ROWS + COLUMNS, f"{len(pins)} pins"
    lines = [pins["J1", str(pin + 1)] for pin in range(ROWS + COLUMNS)]
    assert len(set(lines)) == ROWS + COLUMNS, "two pins of the header are connected"
    for number in range(SWITCHES):
        row, column = divmod(number, COLUMNS)
        switch, diode = f"SW{number + 1}", f"D{number + 1}"
        assert pins[switch, "1"] == lines[row], f"{switch}: wrong row"
        # pin 2 of a diode is its anode, where the current goes in
        between = pins[diode, "2"]
        assert pins[switch, "2"] == between, f"{diode} is the wrong way round or not at {switch}"
        assert pins[diode, "1"] == lines[ROWS + column], f"{diode}: wrong column"
        users = [pin for pin, net in pins.items() if net == between]
        assert len(users) == 2, f"{switch}: something else is connected: {users}"
    print(f"all {SWITCHES} switches are connected correctly")


main(sys.argv[1] if len(sys.argv) > 1 else "balcony.kicad_sch")
