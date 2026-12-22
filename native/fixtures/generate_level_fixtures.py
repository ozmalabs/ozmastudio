#!/usr/bin/env python3
"""Generate original, deterministic playable-import level fixtures (CC0-1.0).

Relay Lock is a classic sector-map structure dedicated to the public domain.
Parallax Atrium is an original BSP29 structure. These fixtures contain no
third-party game assets or copied maps and are intended for Ozma Native tests.
"""
import argparse
import hashlib
import struct
from pathlib import Path

ROOT = Path(__file__).resolve().parent

# Original procedural palette indices 1..8 from LEVEL_DESIGN.md.
PALETTE = {
    1: (0x26, 0x36, 0x45), 2: (0x42, 0x53, 0x5E), 3: (0x0E, 0x15, 0x20),
    4: (0x6F, 0x85, 0x8C), 5: (0x40, 0xDE, 0xE6), 6: (0xFF, 0xB5, 0x42),
    7: (0x66, 0xF1, 0xA0), 8: (0xFF, 0x4C, 0x37),
}


def texname(name: str) -> bytes:
    return name.encode("ascii")[:8].ljust(8, b"\0")


def wad(lumps: list[tuple[str, bytes]]) -> bytes:
    table_offset = 12
    data_offset = table_offset + 16 * len(lumps)
    body = bytearray()
    directory = bytearray()
    for name, payload in lumps:
        directory += struct.pack("<II", data_offset + len(body), len(payload)) + name.encode("ascii").ljust(8, b"\0")[:8]
        body += payload
    return b"PWAD" + struct.pack("<II", len(lumps), table_offset) + directory + body


# Rectangular sectors: x0, y0, x1, y1, floor, ceiling, light, special, tag.
SECTORS = [
    (0, 0, 256, 192, 0, 160, 176, 0, 0),       # 0 Intake
    (256, 32, 320, 160, 16, 160, 176, 0, 0),    # 1 Tread
    (320, 32, 384, 160, 32, 160, 176, 0, 0),    # 2 Tread
    (384, 32, 512, 160, 48, 160, 176, 0, 0),    # 3 Key landing
    (512, 32, 544, 160, 48, 48, 176, 0, 0),     # 4 Blue shutter
    (544, 0, 800, 256, 48, 256, 176, 0, 0),     # 5 Relay bay
    (608, 256, 736, 384, 144, 256, 176, 0, 7),   # 6 Lift
    (544, 384, 800, 576, 144, 256, 176, 0, 0),  # 7 Dispatch
]
THINGS = [
    (64, 96, 0, 1, 7),       # Player 1 start
    (128, 96, 0, 2011, 7),   # Stimpack -> mint kit
    (192, 96, 0, 2007, 7),   # Clip -> amber cells
    (432, 64, 0, 5, 7),      # Blue keycard -> relay credential
    (688, 96, 180, 3004, 7), # Zombieman -> survey sentry
    (672, 496, 270, 9, 7),   # ShotgunGuy -> pulse guard
]


def sector_at(x: float, y: float):
    for index, (x0, y0, x1, y1, *_rest) in enumerate(SECTORS):
        if x0 < x < x1 and y0 < y < y1:
            return index
    return None


def relay_lock_geometry():
    # Special exit segment endpoints must be explicit grid cuts.
    cuts_x = sorted({v for s in SECTORS for v in (s[0], s[2])} | {640, 704})
    cuts_y = sorted({v for s in SECTORS for v in (s[1], s[3])})
    raw_segments = set()
    for x0, y0, x1, y1, *_rest in SECTORS:
        for a, b in [((x0, y0), (x1, y0)), ((x1, y0), (x1, y1)),
                     ((x1, y1), (x0, y1)), ((x0, y1), (x0, y0))]:
            if a[0] == b[0]:
                lo, hi = sorted((a[1], b[1]))
                points = [lo] + [y for y in cuts_y if lo < y < hi] + [hi]
                for p, q in zip(points, points[1:]):
                    raw_segments.add(tuple(sorted(((a[0], p), (a[0], q)))))
            else:
                lo, hi = sorted((a[0], b[0]))
                points = [lo] + [x for x in cuts_x if lo < x < hi] + [hi]
                for p, q in zip(points, points[1:]):
                    raw_segments.add(tuple(sorted(((p, a[1]), (q, a[1])))))
    lines = []
    for p, q in sorted(raw_segments):
        dx, dy = q[0] - p[0], q[1] - p[1]
        length = (dx * dx + dy * dy) ** 0.5
        mx, my = (p[0] + q[0]) / 2, (p[1] + q[1]) / 2
        # left normal of p->q
        nx, ny = -dy / length * 0.1, dx / length * 0.1
        left = sector_at(mx + nx, my + ny)
        right = sector_at(mx - nx, my - ny)
        if left is None and right is None:
            continue
        if right is None:
            p, q, left, right = q, p, None, left
        special, tag, front_mid = 0, 0, None
        if {p, q} == {(512, 160), (512, 32)}:
            p, q = (512, 160), (512, 32)
            left, right = 3, 4
            special = 32
            front_mid = "OZAGUIDE"
        if {p, q} == {(640, 576), (704, 576)}:
            p, q = (640, 576), (704, 576)
            if left is not None and right is None:
                right, left = left, None
            special, front_mid = 11, "OZAGUIDE"
        lines.append({"p": p, "q": q, "right": right, "left": left,
                      "flags": 4 if left is not None else 1,
                      "special": special, "tag": tag, "front_mid": front_mid})
    # Internal walk-trigger line: both sides are sector 5; no wall geometry.
    lines.append({"p": (608, 224), "q": (736, 224), "right": 5, "left": 5,
                  "flags": 4, "special": 88, "tag": 7, "front_mid": None})
    return lines


def pack_relay_lock() -> bytes:
    vertices = []
    vertex_index = {}

    def vertex(p):
        if p not in vertex_index:
            vertex_index[p] = len(vertices)
            vertices.append(p)
        return vertex_index[p]

    linedefs = bytearray()
    sidedefs = bytearray()
    for line in relay_lock_geometry():
        start, end = vertex(line["p"]), vertex(line["q"])
        right_side = len(sidedefs) // 30
        for side, sector in [("right", line["right"]), ("left", line["left"])]:
            if sector is None:
                continue
            if side == "right" and line["front_mid"]:
                upper, middle, lower = ("-" if line["front_mid"] == "-" else line["front_mid"]), line["front_mid"], "-"
                # Exit/door front uses the highlighted middle/upper strip.
                if line["special"] == 32:
                    upper, middle = "OZAGUIDE", "-"
                else:
                    upper, middle = "-", "OZAGUIDE"
            elif side == "right":
                upper, middle, lower = "-", "OZAHULL", "-"
            else:
                upper, middle, lower = "OZAHULL", "-", "OZATRIM"
            sidedefs += struct.pack("<hh", 0, 0) + texname(upper) + texname(lower) + texname(middle) + struct.pack("<H", sector)
        left_value = 0xFFFF
        if line["left"] is not None:
            left_value = right_side + 1
        linedefs += struct.pack("<HHHHHHH", start, end, line["flags"], line["special"], line["tag"], right_side, left_value)

    things = b"".join(struct.pack("<hhhHH", x, y, angle, kind, flags) for x, y, angle, kind, flags in THINGS)
    vertices_bytes = b"".join(struct.pack("<hh", x, y) for x, y in vertices)
    sectors = bytearray()
    for _x0, _y0, _x1, _y1, floor, ceiling, light, special, tag in SECTORS:
        sectors += struct.pack("<hh", floor, ceiling) + texname("OZADECK") + texname("OZACEIL") + struct.pack("<hhh", light, special, tag)
    palette = bytearray(768)
    for index, rgb in PALETTE.items():
        palette[index * 3:index * 3 + 3] = bytes(rgb)
    lumps = [("MAP01", b""), ("THINGS", things), ("LINEDEFS", bytes(linedefs)),
             ("SIDEDEFS", bytes(sidedefs)), ("VERTEXES", vertices_bytes),
             ("SECTORS", bytes(sectors)), ("PLAYPAL", bytes(palette))]
    return wad(lumps)


def face_quad(v0, v1, v2, v3, material, model):
    return {"verts": [v0, v1, v2, v3], "material": material, "model": model}


def face_tri(v0, v1, v2, material, model):
    return {"verts": [v0, v1, v2], "material": material, "model": model}


def box_quads(x0, y0, z0, x1, y1, z1, material, model, top_material=None):
    """Six outward/independent quads (renderer and collision use two-sided depth)."""
    top = material if top_material is None else top_material
    return [
        face_quad((x0, y0, z0), (x0, y1, z0), (x1, y1, z0), (x1, y0, z0), material, model),
        face_quad((x0, y0, z1), (x1, y0, z1), (x1, y1, z1), (x0, y1, z1), top, model),
        face_quad((x0, y0, z0), (x1, y0, z0), (x1, y0, z1), (x0, y0, z1), material, model),
        face_quad((x1, y0, z0), (x1, y1, z0), (x1, y1, z1), (x1, y0, z1), material, model),
        face_quad((x1, y1, z0), (x0, y1, z0), (x0, y1, z1), (x1, y1, z1), material, model),
        face_quad((x0, y1, z0), (x0, y0, z0), (x0, y0, z1), (x0, y1, z1), material, model),
    ]


def parallax_faces():
    faces = []
    # Interior room shell 768 x 640 x 384 (original Parallax Atrium CC0 fixture).
    faces += [
        face_quad((0, 0, 0), (768, 0, 0), (768, 640, 0), (0, 640, 0), 1, 0),
        face_quad((0, 0, 384), (0, 640, 384), (768, 640, 384), (768, 0, 384), 2, 0),
        face_quad((0, 0, 0), (0, 0, 384), (768, 0, 384), (768, 0, 0), 0, 0),
        face_quad((768, 0, 0), (768, 0, 384), (768, 640, 384), (768, 640, 0), 0, 0),
        face_quad((768, 640, 0), (768, 640, 384), (0, 640, 384), (0, 640, 0), 0, 0),
        face_quad((0, 640, 0), (0, 640, 384), (0, 0, 384), (0, 0, 0), 0, 0),
    ]
    # Ramp x=32..160, y=128..512, top z=(y-128)/3. It starts at the floor and reaches gallery.
    faces += [
        face_quad((32, 128, 0), (160, 128, 0), (160, 512, 128), (32, 512, 128), 1, 0),
        face_tri((32, 128, 0), (32, 512, 128), (32, 512, 0), 3, 0),
        face_tri((160, 128, 0), (160, 512, 0), (160, 512, 128), 3, 0),
    ]
    # Gallery top at z=128, walkable above floor clearance; exposed underside and front lip.
    faces += [
        face_quad((32, 512, 128), (544, 512, 128), (544, 640, 128), (32, 640, 128), 1, 0),
        face_quad((32, 512, 112), (32, 640, 112), (544, 640, 112), (544, 512, 112), 2, 0),
        face_quad((32, 512, 112), (544, 512, 112), (544, 512, 128), (32, 512, 128), 3, 0),
        face_quad((544, 512, 112), (544, 640, 112), (544, 640, 128), (544, 512, 128), 3, 0),
    ]
    # High return deck z=240..256; exit trigger sits on its top.
    faces += box_quads(544, 192, 240, 672, 512, 256, 0, 0, top_material=1)
    return faces


def parallax_shuttle_faces():
    faces = box_quads(544, 512, 112, 672, 640, 128, 0, 1, top_material=1)
    # Cyan destination inlay on the shuttle top.
    faces.append(face_quad((560, 528, 128.2), (656, 528, 128.2), (656, 624, 128.2), (560, 624, 128.2), 4, 1))
    return faces


def pack_parallax_bsp() -> bytes:
    static_faces = parallax_faces()
    shuttle_faces = parallax_shuttle_faces()
    faces = static_faces + shuttle_faces
    lumps = [bytearray() for _ in range(15)]
    entities = '''{
"classname" "worldspawn"
"fixture" "ozma_original_parallax"
}
{
"classname" "info_player_start"
"origin" "96 48 24"
"angle" "90"
}
{
"classname" "item_health"
"origin" "96 96 16"
}
{
"classname" "item_shells"
"origin" "256 576 144"
}
{
"classname" "func_door"
"model" "*1"
"targetname" "rise"
"angle" "-1"
"lip" "-112"
"speed" "64"
"wait" "3"
}
{
"classname" "trigger_multiple"
"target" "rise"
"wait" "8"
"min" "592 560 128"
"max" "624 592 160"
}
{
"classname" "trigger_hurt"
"dmg" "5"
"min" "288 224 0"
"max" "416 352 16"
}
{
"classname" "trigger_changelevel"
"map" "parallax"
"min" "544 208 256"
"max" "672 256 336"
}
'''.encode("ascii")
    lumps[0] = bytearray(entities)

    vertex_index = {}

    def vertex_id(v):
        if v not in vertex_index:
            vertex_index[v] = len(vertex_index)
            lumps[3].extend(struct.pack("<fff", *v))
        return vertex_index[v]

    # Planes/txinfor: 5 original material descriptors (miptex 0..4).
    for material in range(5):
        # dtexinfo_t: vecs 2x4 floats, miptex int32, flags int32.
        lumps[6] += struct.pack("<8fii", 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, material, 0)

    model_ranges = []
    first_face = 0
    for model_faces in (static_faces, shuttle_faces):
        for face in model_faces:
            ids = [vertex_id(v) for v in face["verts"]]
            first_surf = len(lumps[13]) // 4
            for i in range(len(ids)):
                a, b = ids[i], ids[(i + 1) % len(ids)]
                edge = len(lumps[12]) // 4
                lumps[12] += struct.pack("<HH", a, b)
                lumps[13] += struct.pack("<i", edge)
            # dface_t: plane, side, firstedge, numedges, texinfo, styles[4], lightofs
            lumps[7] += struct.pack("<iiiii4bi", 0, 0, first_surf, len(ids), face["material"], 0, 0, 0, 0, -1)
        model_ranges.append((first_face, len(model_faces)))
        first_face += len(model_faces)

    # Models: two original models: *0 static world, *1 moving shuttle.
    for model_index, (start, count) in enumerate(model_ranges):
        bounds = ((544, 512, 112, 672, 640, 128) if model_index else (0, 0, 0, 768, 640, 384))
        x0, y0, z0, x1, y1, z1 = bounds
        lumps[14] += struct.pack("<9f", x0, y0, z0, x1, y1, z1, (x0 + x1) / 2, (y0 + y1) / 2, (z0 + z1) / 2)
        lumps[14] += struct.pack("<4i", -1, -1, -1, -1)
        lumps[14] += struct.pack("<3i", 0, start, count)

    header = bytearray(124)
    header[0:4] = struct.pack("<i", 29)
    body = bytearray()
    offset = 124
    for index in range(15):
        payload = bytes(lumps[index])
        header[4 + index * 8:12 + index * 8] = struct.pack("<II", offset, len(payload))
        body += payload
        offset += len(payload)
    return bytes(header + body)


def pack_parallax_pak(bsp: bytes) -> bytes:
    palette = bytearray(768)
    for index, rgb in PALETTE.items():
        palette[index * 3:index * 3 + 3] = bytes(rgb)
    files = {"gfx/palette.lmp": bytes(palette), "maps/parallax.bsp": bsp}
    directory = bytearray()
    body = bytearray()
    offset = 12 + 64 * len(files)
    for name in sorted(files):
        payload = files[name]
        directory += name.encode("ascii").ljust(56, b"\0") + struct.pack("<II", offset, len(payload))
        body += payload
        offset += len(payload)
    return b"PACK" + struct.pack("<II", 12, 64 * len(files)) + directory + body


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    parallax = pack_parallax_bsp()
    targets = {
        "relay_lock.pwad": pack_relay_lock(),
        "parallax.bsp": parallax,
        "parallax.pak": pack_parallax_pak(parallax),
    }
    sum_lines = []
    mismatches = []
    for name, payload in targets.items():
        path = ROOT / name
        sum_lines.append(f"{hashlib.sha256(payload).hexdigest()}  {name}")
        if args.check:
            if not path.exists() or path.read_bytes() != payload:
                mismatches.append(name)
        else:
            path.write_bytes(payload)
    digest_file = ROOT / "LEVEL_SHA256SUMS"
    digest_text = "\n".join(sum_lines) + "\n"
    if args.check:
        if not digest_file.exists() or digest_file.read_text() != digest_text:
            mismatches.append("LEVEL_SHA256SUMS")
        if mismatches:
            raise SystemExit("level fixture mismatch: " + ", ".join(mismatches))
        print("Original playable level fixtures match generator")
    else:
        digest_file.write_text(digest_text)
        print(digest_text, end="")


if __name__ == "__main__":
    main()
