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


def doom_picture(width: int, height: int, pixel_at) -> bytes:
    """Original Doom patch/picture: one full-height post per column."""
    header = 8 + 4 * width
    offsets = []
    columns = bytearray()
    for x in range(width):
        offsets.append(header + len(columns))
        columns += bytes([0, height, 0])
        columns += bytes(pixel_at(x, y) for y in range(height))
        columns += bytes([0, 255])
    return struct.pack("<HHhh", width, height, 0, 0) + b"".join(struct.pack("<I", o) for o in offsets) + bytes(columns)


def doom_texture_name(value: str) -> bytes:
    return value.encode("ascii")[:8].ljust(8, b"\0")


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
    base_palette = bytearray(768)
    for index, rgb in PALETTE.items():
        base_palette[index * 3:index * 3 + 3] = bytes(rgb)
    playpal = bytes(base_palette) * 14
    patch1 = doom_picture(4, 4, lambda x, y: 1 + (x + y) % 4)
    patch2 = doom_picture(4, 4, lambda x, y: 2 + (x * 2 + y) % 4)
    # Composite 4x4 textures made from one original patch each.
    def texture_entry(name: str, patch_index: int) -> bytes:
        # maptexture_t (32 bytes): name8, masked i32, width,height i16,
        # columndirectory i32, patchcount i16, mappatch(10).
        return (doom_texture_name(name) + struct.pack("<ihhih", 0, 4, 4, 0, 1)
                + struct.pack("<hhhhh", 0, 0, patch_index, 1, 0))
    first_offset = 4 + 2 * 4
    entry_len = 32
    texture1 = struct.pack("<iii", 2, first_offset, first_offset + entry_len) + texture_entry("OZAWALL0", 0) + texture_entry("OZADECK", 1)
    pnames = struct.pack("<i", 2) + texname("OZAPAT1") + texname("OZAPAT2")
    sprite = doom_picture(4, 4, lambda x, y: 5 + (x + 2 * y) % 4)
    tone = struct.pack("<HHI", 3, 11025, 32) + bytes((120 + int(60 * ((i * 7) % 32) / 31)) for i in range(32))
    lumps = [("MAP01", b""), ("THINGS", things), ("LINEDEFS", bytes(linedefs)),
             ("SIDEDEFS", bytes(sidedefs)), ("VERTEXES", vertices_bytes),
             ("SECTORS", bytes(sectors)), ("PLAYPAL", playpal), ("PNAMES", pnames),
             ("TEXTURE1", texture1), ("OZAPAT1", patch1), ("OZAPAT2", patch2),
             ("S_START", b""), ("OZMSA1", sprite), ("S_END", b""), ("DSOZMAT", tone)]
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


def pack_parallax_wad2() -> bytes:
    # One original uncompressed Quake WAD2 miptex with four embedded mip levels.
    name = b"OZAWALL0".ljust(16, b"\0")
    width = height = 16
    pixels = bytes(1 + ((x * 3 + y * 5) % 8) for y in range(height) for x in range(width))
    mips = [pixels]
    size = 8
    while size > 1:
        size //= 2
        mips.append(bytes(size * size))
    offset = 40
    offsets = []
    payload = bytearray()
    for mip in mips:
        offsets.append(offset)
        payload += mip
        offset += len(mip)
    lump = name + struct.pack("<II4I", width, height, *offsets) + bytes(payload)
    directory = struct.pack("<IIIBBBB16s", 12 + 32, len(lump), len(lump), 0x44, 0, 0, 0, name)
    return b"WAD2" + struct.pack("<II", 1, 12) + directory + lump


def pack_parallax_bsp() -> bytes:
    static_faces = parallax_faces()
    shuttle_faces = parallax_shuttle_faces()
    lumps = [bytearray() for _ in range(15)]
    entities = b'''{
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
'''
    lumps[0] = bytearray(entities + b'\0')
    # One original clip plane; room interior is positive/front.
    lumps[1] += struct.pack("<4fi", 1.0, 0.0, 0.0, -1.0, 0)

    vertex_index = {}

    def vertex_id(v):
        if v not in vertex_index:
            vertex_index[v] = len(vertex_index)
            lumps[3] += struct.pack("<fff", *v)
        return vertex_index[v]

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
            xs = [v[0] for v in face["verts"]]
            ys = [v[1] for v in face["verts"]]
            bmin_s, bmax_s = int(min(xs) // 16), int(-(-max(xs) // 16))
            bmin_t, bmax_t = int(min(ys) // 16), int(-(-max(ys) // 16))
            width = max(1, bmax_s - bmin_s + 1)
            height = max(1, bmax_t - bmin_t + 1)
            level = 160 if face["material"] == 1 else 80 if face["material"] == 2 else 112
            light_offset = len(lumps[8])
            lumps[8] += bytes([level]) * (width * height)
            # BSP29 dface_t (20 bytes): planenum i16, side i16, firstedge i32,
            # numedges i16, texinfo i16, styles[4], lightofs i32.
            lumps[7] += struct.pack("<hhihh4Bi", 0, 0, first_surf, len(ids), face["material"], 0, 255, 255, 255, light_offset)
        model_ranges.append((first_face, len(model_faces)))
        first_face += len(model_faces)

    static_face_count = len(static_faces)
    lumps[4] += bytes([0x01])  # BSP PVS bit zero denotes leaf 1 (leaf 0 is solid)
    # BSP29 dnode_t (24 bytes): planenum i32, children[2] i16 (negative =
    # -(leaf+1)), mins[3]/maxs[3] i16, firstface u16, numfaces u16.
    # Root node: front -> leaf 1 (inside), back -> leaf 0 (solid).
    lumps[5] += struct.pack("<ihh3h3hHH", 0, -2, -1, 0, 0, 0, 768, 640, 384, 0, static_face_count)
    # BSP29 dclipnode_t (8 bytes): planenum i32, children[2] i16 contents.
    lumps[9] += struct.pack("<ihh", 0, -1, -2) * 3  # one per player hull
    def leaf(contents, vis, first_mark, marks, ambient):
        return struct.pack("<ii3h3hHH4B", contents, vis, 0, 0, 0, 768, 640, 384, first_mark, marks, ambient, ambient, ambient, ambient)
    lumps[10] += leaf(-2, -1, 0, 0, 0)
    lumps[10] += leaf(0, 0, 0, static_face_count, 160)
    for i in range(static_face_count):
        lumps[11] += struct.pack("<H", i)

    # Models: *0 static world with BSP root/hulls, *1 moving shuttle brush (no node).
    for model_index, (start, count) in enumerate(model_ranges):
        bounds = ((544, 512, 112, 672, 640, 128) if model_index else (0, 0, 0, 768, 640, 384))
        x0, y0, z0, x1, y1, z1 = bounds
        lumps[14] += struct.pack("<9f", x0, y0, z0, x1, y1, z1, (x0 + x1) / 2, (y0 + y1) / 2, (z0 + z1) / 2)
        heads = (0, 0, 1, 2) if model_index == 0 else (-1, -1, -1, -1)
        lumps[14] += struct.pack("<4i3i", *heads, 1 if model_index == 0 else 0, start, count)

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


def pack_parallax_pak(bsp: bytes, wad2: bytes) -> bytes:
    palette = bytearray(768)
    for index, rgb in PALETTE.items():
        palette[index * 3:index * 3 + 3] = bytes(rgb)
    files = {"gfx/palette.lmp": bytes(palette), "maps/parallax.bsp": bsp,
             "textures/parallax.wad2": wad2}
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
    wad2 = pack_parallax_wad2()
    targets = {
        "relay_lock.pwad": pack_relay_lock(),
        "parallax.bsp": parallax,
        "parallax.pak": pack_parallax_pak(parallax, wad2),
        "parallax.wad2": wad2,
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
