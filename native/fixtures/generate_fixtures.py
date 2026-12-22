#!/usr/bin/env python3
"""Generate two original, deterministic archive-format fixtures.

These bytes are authored here and dedicated to the public domain under CC0-1.0.
They exercise the bounded catalogue readers; they are not playable levels and
contain no third-party game content.
"""
import argparse
import hashlib
import json
import struct
from pathlib import Path

ROOT = Path(__file__).resolve().parent


def pwad() -> bytes:
    lumps: list[tuple[str, bytes]] = []
    lumps.append(("MAP01", b""))
    lumps.append(("THINGS", struct.pack("<hhhHH", 64, 64, 0, 1, 7)))
    lumps.append(("VERTEXES", b"".join(struct.pack("<hh", x, y) for x, y in ((-64, -64), (64, -64), (64, 64), (-64, 64)))))
    linedefs = b""
    sidedefs = b""
    for i in range(4):
        linedefs += struct.pack("<HHHHHHH", i, (i + 1) % 4, 1, 0, 0, i, 0xFFFF)
        sidedefs += struct.pack("<hh", 0, 0) + b"-\0\0\0\0\0\0\0"[:8] + b"-\0\0\0\0\0\0\0"[:8] + b"OZAWALL0" + struct.pack("<H", 0)
    lumps.append(("LINEDEFS", linedefs))
    lumps.append(("SIDEDEFS", sidedefs))
    lumps.append(("SECTORS", struct.pack("<hh", 0, 128) + b"OZAFLOOR" + b"OZACEIL1" + struct.pack("<hhh", 160, 0, 0)))
    table_offset = 12
    data_offset = table_offset + 16 * len(lumps)
    body = bytearray()
    directory = bytearray()
    offset = data_offset
    for name, payload in lumps:
        directory += struct.pack("<II", offset, len(payload)) + name.encode("ascii").ljust(8, b"\0")[:8]
        body += payload
        offset += len(payload)
    return b"PWAD" + struct.pack("<II", len(lumps), table_offset) + bytes(directory) + bytes(body)


def pak() -> bytes:
    header_only_bsp = struct.pack("<i", 29) + b"\0" * (15 * 8)
    palette = bytes((i * 37 + channel * 73) % 256 for i in range(256) for channel in range(3))
    files = {
        "README.txt": b"Original Ozma synthetic archive fixture. CC0-1.0. Catalogue/header seed only; not playable.\n",
        "gfx/original.meta": json.dumps({"fixture": "ozma-original-pak", "license": "CC0-1.0", "original": True, "kind": "catalogue-seed"}).encode() + b"\n",
        "maps/original_atrium.bsp": header_only_bsp,
        "palette/original.pal": palette,
    }
    directory = bytearray()
    body = bytearray()
    offset = 12 + 64 * len(files)
    for name in sorted(files):
        payload = files[name]
        directory += name.encode("ascii").ljust(56, b"\0") + struct.pack("<II", offset, len(payload))
        body += payload
        offset += len(payload)
    return b"PACK" + struct.pack("<II", 12, 64 * len(files)) + bytes(directory) + bytes(body)


def fixtures():
    return {"original_room_catalogue.pwad": pwad(), "original_resource_catalogue.pak": pak()}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    mismatches = []
    lines = []
    for name, data in fixtures().items():
        path = ROOT / name
        digest = hashlib.sha256(data).hexdigest()
        lines.append(f"{digest}  {name}")
        if args.check:
            if not path.exists() or path.read_bytes() != data:
                mismatches.append(name)
        else:
            path.write_bytes(data)
    sums = "\n".join(lines) + "\n"
    if args.check:
        if (ROOT / "SHA256SUMS").read_text(encoding="utf-8") != sums:
            mismatches.append("SHA256SUMS")
        if mismatches:
            raise SystemExit("fixture mismatch: " + ", ".join(mismatches))
        print("Original fixtures and checksums match the generator")
    else:
        (ROOT / "SHA256SUMS").write_text(sums, encoding="utf-8")
        print(sums, end="")


if __name__ == "__main__":
    main()
