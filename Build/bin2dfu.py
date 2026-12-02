#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-or-later
"""Wrap a raw firmware .bin into an ST DfuSe .dfu file (UM0391).

The layout matches upstream's .dfu files: one target "Internal Flash",
one element at 0x08000000, suffix VID 0483 / PID DF11 / bcdDevice 0x0200.

usage: bin2dfu.py input.bin output.dfu [address]
"""
import struct
import sys
import zlib


def build(data: bytes, address: int = 0x08000000) -> bytes:
    element = struct.pack("<II", address, len(data)) + data
    name = b"Internal Flash   ".ljust(255, b"\0")
    target = b"Target" + struct.pack("<BI", 0, 1) + name + struct.pack("<II", len(element), 1) + element
    body = b"DfuSe" + struct.pack("<BIB", 1, 11 + len(target), 1) + target
    suffix = struct.pack("<HHHH", 0x0200, 0xDF11, 0x0483, 0x011A) + b"UFD" + bytes([16])
    crc = zlib.crc32(body + suffix) ^ 0xFFFFFFFF  # DfuSe stores the CRC without the final inversion
    return body + suffix + struct.pack("<I", crc)


if __name__ == "__main__":
    if len(sys.argv) not in (3, 4):
        sys.exit(__doc__)
    addr = int(sys.argv[3], 0) if len(sys.argv) == 4 else 0x08000000
    with open(sys.argv[1], "rb") as f:
        out = build(f.read(), addr)
    with open(sys.argv[2], "wb") as f:
        f.write(out)
