"""Compares the schematic with docs/schematic-plan.md. Run it in this folder, inside hardware's nix-shell.

KiCad's own check finds pins without a wire, but not a wire to the wrong pin.
"""

import re
import subprocess
import sys
import tempfile

# Everything that is connected to each of these, and nothing else. J1 is the bay, U2 the Daisy.
PLAN = {
    "ID0": "J1.P64 R1.1",
    "ID1": "J1.S73 R2.1",
    "I2C_SCL": "J1.P60 U1.6 R4.2",
    "I2C_SDA": "J1.P61 U1.5 R5.2",
    "+3V3_ALW": "J1.P34 J1.P35 J1.P36 J1.P37 U1.8 C1.1 R3.1 R4.1 R5.1 TP10.1",
    "+5V_ALW": "J1.P27 J1.P28 J1.P29 J1.P30 FB1.1 FB2.1 JP2.1 C7.1 C8.1 U3.4 U3.5 R6.1 TP9.1",
    # AFC58: 1 power, 2 speed, 3 control, 4 ground
    "+12V_FAN": "J1.P65 J2.1 J3.1 C2.1",
    "FAN0_SPEED": "J1.P68 J2.2",
    "FAN0_PWM": "J1.P66 J2.3",
    "FAN1_SPEED": "J1.P69 J3.2",
    "FAN1_PWM": "J1.P67 J3.3",
    "USB_LAPTOP_P": "J1.P56 J4.3",
    "USB_LAPTOP_N": "J1.P57 J4.2",
    "USB_LAPTOP_5V": "J4.1 JP2.2",
    "+5V_DAISY": "U2.39 FB1.2 C3.1 C4.1",
    "+3V3_DAISY": "U2.38 U5.6 R8.1 C11.1",
    "MIDI_IN": "U2.15 U5.4 R8.2",
    # type A: the ring brings the current, the tip takes it back
    "MIDI_SOURCE": "J6.R R7.1",
    "MIDI_LED": "R7.2 U5.1 D1.1",
    "MIDI_SINK": "J6.T U5.2 D1.2",
    "USB_KORG_N": "U2.36 J5.A7 J5.B7 U4.1 U4.6",
    "USB_KORG_P": "U2.37 J5.A6 J5.B6 U4.3 U4.4",
    "VBUS_KORG": "U3.1 J5.A4 J5.A9 J5.B4 J5.B9 U4.5 C9.1 C10.1 R10.1 R11.1",
    # these two tell the Korg that it is plugged into a host with 0.5 A
    "KORG_CC1": "J5.A5 R10.2",
    "KORG_CC2": "J5.B5 R11.2",
    "AUDIO_L": "U2.18 J7.T RV1.3",
    "AUDIO_R": "U2.19 J7.R RV1.6",
    "WIPER_L": "RV1.2 C12.1",
    "WIPER_R": "RV1.5 C13.1",
    "HP_IN_L": "C12.2 U6.1",
    "HP_IN_R": "C13.2 U6.4",
    "HP_L": "U6.16 J8.T",
    "HP_R": "U6.5 J8.R",
}
# The rest of the ground is checked by KiCad, these are the ones that matter most.
GROUND = "U2.20 U2.40 J2.4 J3.4 J4.4 J5.A1 J5.A12 J5.B1 J5.B12 J5.SH J7.S J8.S RV1.1 RV1.4 R1.2 R2.2 U6.2 U6.3".split()


def nets():
    with tempfile.NamedTemporaryFile(suffix=".net") as file:
        command = ["kicad-cli", "sch", "export", "netlist", "-o", file.name, "card.kicad_sch"]
        subprocess.run(command, check=True, stdout=subprocess.DEVNULL)
        text = open(file.name).read()
    found = {}
    for part in re.split(r'\(net\s+\(code "\d+"\)', text[text.index("(nets") :])[1:]:
        name = re.search(r'\(name "([^"]*)"', part)[1]
        pins = re.findall(r'\(ref "([^"]+)"\)\s*\(pin "([^"]+)"\)(?:\s*\(pinfunction "([^"]*)"\))?', part)
        found[name] = {f"{ref}.{pin}": function for ref, pin, function in pins}
    return found


def main():
    found = nets()
    problems = []
    for name, pins in PLAN.items():
        wanted, real = set(pins.split()), set(found.get(name, {}))
        if wanted != real:
            problems.append(f"{name}: missing {sorted(wanted - real)}, unexpected {sorted(real - wanted)}")
    ground = found.get("GND", {})
    problems += [f"{pin} is not on ground" for pin in GROUND if pin not in ground]
    for name, pins in found.items():
        for pin, function in pins.items():
            is_ground = function.split("_P")[0].split("_S")[0] == "GND"
            if pin.startswith("J1.") and is_ground != (name == "GND"):
                problems.append(f"{pin} ({function}) is on {name}")
    print("\n".join(problems) or f"all {len(PLAN)} planned connections are right")
    sys.exit(bool(problems))


main()
