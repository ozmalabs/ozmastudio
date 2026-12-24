#!/usr/bin/env python3
"""Generate deterministic negative-import fixtures from the CC0 level seeds."""
import argparse
import hashlib
import importlib.util
import struct
from pathlib import Path

ROOT = Path(__file__).resolve().parent

spec = importlib.util.spec_from_file_location("level_fixtures", ROOT / "generate_level_fixtures.py")
level = importlib.util.module_from_spec(spec)
assert spec.loader is not None
spec.loader.exec_module(level)


def read_wad(data: bytes) -> list[tuple[str, bytes]]:
    count, directory = struct.unpack_from("<II", data, 4)
    result = []
    for index in range(count):
        offset, size, raw_name = struct.unpack_from("<II8s", data, directory + 16 * index)
        result.append((raw_name.split(b"\0", 1)[0].decode("ascii"), data[offset:offset + size]))
    return result


def wad(lumps: list[tuple[str, bytes]]) -> bytes:
    directory_offset = 12
    data_offset = directory_offset + 16 * len(lumps)
    body = bytearray()
    directory = bytearray()
    for name, payload in lumps:
        directory += struct.pack("<II", data_offset + len(body), len(payload))
        directory += name.encode("ascii").ljust(8, b"\0")[:8]
        body += payload
    return b"PWAD" + struct.pack("<II", len(lumps), directory_offset) + directory + body


def unsupported_pwad() -> bytes:
    lumps = read_wad(level.pack_relay_lock())
    name, payload = next((n, p) for n, p in lumps if n == "LINEDEFS")
    changed = bytearray(payload)
    found = False
    for offset in range(0, len(changed), 14):
        special = struct.unpack_from("<H", changed, offset + 6)[0]
        if special == 11:
            struct.pack_into("<H", changed, offset + 6, 999)
            found = True
    if not found:
        raise ValueError("Relay Lock exit special 11 not found")
    return wad([(n, bytes(changed) if n == name else p) for n, p in lumps])


def missing_pwad() -> bytes:
    lumps = read_wad(level.pack_relay_lock())
    if not any(name == "PNAMES" for name, _ in lumps):
        raise ValueError("PNAMES not found")
    return wad([("XNAMES" if name == "PNAMES" else name, payload) for name, payload in lumps])


def unsupported_bsp() -> bytes:
    data = level.pack_parallax_bsp()
    old, new = b'trigger_changelevel', b'trigger_unsupported'
    if len(old) != len(new) or data.count(old) != 1:
        raise ValueError("expected one length-preserving changelevel classname")
    return data.replace(old, new)


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    corpus = {"unsupported.pwad": unsupported_pwad(), "unsupported.bsp": unsupported_bsp(),
              "missing.pwad": missing_pwad()}
    mismatches = []
    lines = []
    for name, payload in corpus.items():
        lines.append(f"{hashlib.sha256(payload).hexdigest()}  {name}")
        path = ROOT / "corpus" / name
        if args.check:
            if not path.exists() or path.read_bytes() != payload:
                mismatches.append(f"corpus/{name}")
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(payload)
    sums = "\n".join(lines) + "\n"
    sums_path = ROOT / "corpus" / "SHA256SUMS"
    if args.check:
        if not sums_path.exists() or sums_path.read_text(encoding="ascii") != sums:
            mismatches.append("corpus/SHA256SUMS")
        if mismatches:
            raise SystemExit("corpus mismatch: " + ", ".join(mismatches))
        print("Negative corpus fixtures and checksums match generator")
    else:
        sums_path.parent.mkdir(parents=True, exist_ok=True)
        sums_path.write_text(sums, encoding="ascii")
        print(sums, end="")


if __name__ == "__main__":
    main()
