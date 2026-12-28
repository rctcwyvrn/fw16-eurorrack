"""Checks make_identity.py. Run it in this folder: python3 -m unittest"""

import struct
import unittest
import zlib
from pathlib import Path

import make_identity as make

# What Framework's own generator writes for "-t PCIE -s FRAPCIE000000TEST8" (commit a0812da)
FRAMEWORKS_EXAMPLE = bytes.fromhex(
    "32ac000030000000000001000800000046524150434945303030303030544553543800005c0000003134d0e4a95374c6"
    "060100030c0000e8030000e803740e0000030c0100e8030000e803740e00000a0104"
    "0138010100000600030201000006000303000000010000040000000100000f010000060003"
    "100100000600031201000006000413010000060001"
)


class Identity(unittest.TestCase):
    def test_the_format_is_frameworks(self):
        """Built from the same settings, the example comes out byte for byte."""
        fan = lambda which: make.block(3, struct.pack("<BBHHHHH", which, 0, 1000, 0, 1000, 3700, 0))
        unused = lambda which: struct.pack("<BBIB", which, 0, 1 << 16, 0)
        switches = make.switch(1, 3) + make.switch(2, 3) + unused(3) + unused(4)
        switches += make.switch(15, 3) + make.switch(16, 3) + make.switch(18, 4) + make.switch(19, 1)
        blocks = [make.block(6, b"\0"), fan(0), fan(1), make.block(10, b"\4"), make.block(1, switches)]
        self.assertEqual(make.image(blocks, "FRAPCIE000000TEST8"), FRAMEWORKS_EXAMPLE)

    def test_the_checksums_are_right(self):
        image = make.identity()
        body_sum, header_sum = struct.unpack_from("<II", image, 40)
        self.assertEqual(header_sum, zlib.crc32(image[:44]))
        self.assertEqual(body_sum, zlib.crc32(image[48:]))

    def test_the_graphics_supply_stays_off(self):
        vsys, vadp = 16, 17
        asked_for = {which for which, *_ in struct.iter_unpack("<BBIB", make.identity()[56:])}
        self.assertEqual(asked_for, {make.FAN_POWER, make.POWER_3V3_AND_5V})
        self.assertTrue(asked_for.isdisjoint({vsys, vadp}))

    def test_the_file_is_up_to_date(self):
        self.assertEqual(Path(make.__file__).with_name("identity.bin").read_bytes(), make.identity())


if __name__ == "__main__":
    unittest.main()
