"""Compare independent SDK preview output to native renderer uniform projections."""
import argparse
import json
import math
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import xml.etree.ElementTree as ET

ROOT = Path(__file__).resolve().parents[1]


def verify_svg(output, camera, player):
    """Check final pixel mapping too: clip-space agreement cannot detect a flipped SVG."""
    root = ET.parse(output).getroot()
    w, h = camera['width'], camera['height']
    if root.get('viewBox') != f'0 0 {w} {h}':
        raise ValueError('wrong preview viewport')
    polygons = root.findall('{http://www.w3.org/2000/svg}polygon')
    points = set()
    for polygon in polygons:
        vertices = polygon.attrib['points'].split()
        if len(vertices) < 3:
            raise ValueError('incomplete polygon')
        for vertex in vertices:
            x, y = map(float, vertex.split(','))
            if not (0 <= x <= w and 0 <= y <= h):
                raise ValueError('unclipped preview vertex')
            points.add((x, y))
    if not points:
        raise ValueError('empty wireframe')
    worst = 0
    for triangle in player:
        for x, y, z, d in triangle:
            if 0 <= z <= d and max(abs(x), abs(y)) <= d:
                px, py = (1 + x/d)*w/2, (1 - y/d)*h/2
                error = min(math.hypot(px-u, py-v) for u, v in points)
                if error > .02:
                    raise ValueError(f'missing projected SVG vertex at {px}, {py}')
                worst = max(worst, error)
    return len(polygons), worst


def compare(folder, reference, output, sdk):
    result = subprocess.run(
        [sys.executable, sdk / 'examples/cooked_preview.py', folder, output],
        env={**os.environ, 'PYTHONPATH': str(sdk / 'python')},
        check=True, text=True, stdout=subprocess.PIPE,
    )
    preview = [json.loads(line) for line in result.stdout.splitlines()]
    player = json.loads(reference.read_text())
    manifest = json.loads((folder / 'scene.json').read_text())
    if not player or len(player) != manifest['mesh']['triangles']:
        raise ValueError('empty or incomplete player geometry')
    camera = manifest['camera']
    polygons, svg_error = verify_svg(output, camera, player)
    worst = pixel_error = count = 0
    for tri, other in zip(player, preview, strict=True):
        for a, b in zip(tri, other, strict=True):
            for x, y in zip(a, b, strict=True):
                if not math.isclose(x, y, rel_tol=0, abs_tol=2e-5):
                    raise ValueError(f'{folder.name}: clip mismatch {a} vs {b}')
                worst = max(worst, abs(x-y))
            if 0 <= a[2] <= a[3] and max(abs(a[0]), abs(a[1])) <= a[3]:
                count += 1
                for axis, size in enumerate((camera['width'], camera['height'])):
                    delta = abs(a[axis]/a[3] - b[axis]/b[3]) * size/2
                    pixel_error = max(delta, pixel_error)
    if not count or pixel_error > .02:
        raise ValueError(f'{folder.name}: {count} in-frustum vertices, error {pixel_error}px')
    print(f'{folder.name}: {len(player)*3} vertices, {polygons} polygons, '
          f'max clip delta {worst:.6g}, {count} in-frustum, max delta {pixel_error:.6g}px, '
          f'max nearest SVG vertex error {svg_error:.6g}px')


def run(sdk, output):
    for polarity in ('positive', 'negative'):
        name = f'cooked-view-v1-{polarity}.json'
        if (ROOT / 'tests/vectors' / name).read_bytes() != (sdk / 'conformance/golden' / name).read_bytes():
            raise ValueError(f'local vector drift: {name}')
    subprocess.run(['cargo', 'run', '--locked', '--offline', '--example', 'cooked_gate', '--', output],
                   cwd=ROOT, check=True)
    for name in ('relay-spawn', 'relay-turn', 'atrium-spawn', 'atrium-turn'):
        compare(output / name, output / f'{name}.json', output / f'{name}.svg', sdk)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('sdk', type=Path)
    parser.add_argument('--output', type=Path, help='retain snapshots in a new directory')
    args = parser.parse_args()
    if args.output:
        args.output.mkdir(parents=True)
        run(args.sdk.resolve(), args.output.resolve())
    else:
        with tempfile.TemporaryDirectory() as tmp:
            run(args.sdk.resolve(), Path(tmp))
