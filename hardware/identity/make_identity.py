"""Writes identity.bin, the contents of the card's memory chip (24LC32). It tells the laptop what is in the bay.

The format is Framework's: github.com/FrameworkComputer/ExpansionBayConfigurationGenerator, config_definition.h.
"""

import struct
import sys
import zlib
from pathlib import Path

# Kinds of block. A kind that the laptop does not know makes it switch the card off.
GPIO, PCIE, VENDOR = 1, 6, 10

PCIE_ACCESSORY = 4  # Framework's word for a card that is neither graphics nor SSDs
ONE_LINK_OF_8 = 0

# The laptop's own switches that a card can ask for
FAN_POWER, POWER_3V3_AND_5V = 18, 19
ON = 1
OUTPUT_LOW = 1 << 17 | 1 << 18  # off until the laptop is in the state below

# How far the laptop must be switched on
ASLEEP, RUNNING = 3, 4

SERIAL = "RACKBAY00000000001"
HEADER_SIZE = 48


def block(kind, data):
    return struct.pack("<BB", kind, len(data)) + data


def switch(which, state):
    return struct.pack("<BBIB", which, ON, OUTPUT_LOW, state)


def image(blocks, serial):
    """The header and the blocks, each with a checksum."""
    body = b"".join(blocks)
    name = serial.encode("ascii")
    assert len(name) <= 18, "the serial number has at most 18 characters"
    header = struct.pack("<4sIHHHH20sI", b"\x32\xac\0\0", HEADER_SIZE, 0, 1, 8, 0, name, len(body))
    header += struct.pack("<I", zlib.crc32(body))
    return header + struct.pack("<I", zlib.crc32(header)) + body


def identity():
    return image(
        [
            block(PCIE, bytes([ONE_LINK_OF_8])),
            block(VENDOR, bytes([PCIE_ACCESSORY])),
            # No block for the fans' speeds, so they stay as they are with an empty bay.
            # Nothing asks for VSYS, the strong supply for graphics cards. The card has no use for it.
            block(GPIO, switch(FAN_POWER, RUNNING) + switch(POWER_3V3_AND_5V, ASLEEP)),
        ],
        SERIAL,
    )


if __name__ == "__main__":
    target = Path(sys.argv[1] if len(sys.argv) > 1 else Path(__file__).with_name("identity.bin"))
    target.write_bytes(identity())
    print(f"{target}: {len(identity())} bytes")
