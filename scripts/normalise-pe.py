#!/usr/bin/env python3
"""Zero the timestamps a PE binary embeds, so two builds compare equal.

rustc writes the linker's build time into the COFF header and into each
debug-directory entry. Everything else in the image is deterministic, so
masking those dwords makes a Windows build reproducible without touching
code. Idempotent, and it refuses to touch anything that is not a PE image.

Usage: normalise-pe.py <file.dll>
"""

import struct
import sys


def fail(message: str) -> None:
    print(f"error: {message}", file=sys.stderr)
    raise SystemExit(1)


def main() -> None:
    if len(sys.argv) != 2:
        fail("usage: normalise-pe.py <file.dll>")
    path = sys.argv[1]

    with open(path, "rb") as handle:
        data = bytearray(handle.read())

    if data[:2] != b"MZ":
        fail(f"{path} is not a PE image (no MZ header)")
    lfanew = struct.unpack_from("<I", data, 0x3C)[0]
    if data[lfanew : lfanew + 4] != b"PE\0\0":
        fail(f"{path} is not a PE image (no PE signature)")

    coff = lfanew + 4
    struct.pack_into("<I", data, coff + 4, 0)  # COFF TimeDateStamp

    size_of_optional = struct.unpack_from("<H", data, coff + 16)[0]
    optional = coff + 20
    magic = struct.unpack_from("<H", data, optional)[0]
    if magic == 0x10B:
        directories = optional + 96
    elif magic == 0x20B:
        directories = optional + 112
    else:
        fail(f"unknown optional-header magic 0x{magic:x}")

    sections = optional + size_of_optional
    section_count = struct.unpack_from("<H", data, coff + 2)[0]

    def rva_to_offset(rva: int) -> int:
        for index in range(section_count):
            entry = sections + index * 40
            virtual, = struct.unpack_from("<I", data, entry + 12)
            raw_size, = struct.unpack_from("<I", data, entry + 16)
            raw_pointer, = struct.unpack_from("<I", data, entry + 20)
            if virtual <= rva < virtual + raw_size:
                return raw_pointer + (rva - virtual)
        fail(f"RVA 0x{rva:x} is outside every section")
        return 0

    debug_rva, debug_size = struct.unpack_from("<II", data, directories + 6 * 8)
    if debug_rva and debug_size:
        debug = rva_to_offset(debug_rva)
        for offset in range(debug, debug + debug_size, 28):
            struct.pack_into("<I", data, offset + 4, 0)  # entry TimeDateStamp
            kind, size = struct.unpack_from("<II", data, offset + 12)
            pointer, = struct.unpack_from("<I", data, offset + 24)
            if kind != 2 or size < 24 or data[pointer : pointer + 4] != b"RSDS":
                continue
            # CodeView record: a 16-byte GUID rustc derives per build, then
            # the PDB path, which embeds the build machine's directories.
            # Neither ships: the PDB is not in the package. Blank both.
            data[pointer + 4 : pointer + 20] = b"\0" * 16
            data[pointer + 20 + 4 : pointer + size] = b"\0" * (size - 24)

    with open(path, "wb") as handle:
        handle.write(data)


if __name__ == "__main__":
    main()
