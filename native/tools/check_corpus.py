"""Verify the N12 publication; private archives are opt-in and never copied."""
import argparse
from collections import Counter
import hashlib
import json
from pathlib import Path
import re
import struct
import subprocess

ROOT = Path(__file__).resolve().parents[1]
FIX = ROOT / 'fixtures'
PRIVATE = ROOT / 'corpus' / 'local-results.json'
TABLE = ROOT / 'corpus' / 'RESULTS.md'
# Explicit allowlist: never crawl the caller's game library or publish host paths.
LOCAL = {
    'DOOM.WAD': ('doomengines/iwads/DOOM.WAD', '6fdf361847b46228cfebd9f3af09cd844282ac75f3edbb61ca4cb27103ce2e7f', 36),
    'DOOM2.WAD': ('doomengines/iwads/DOOM2.WAD', '10d67824b11025ddd9198e8cfc87ca335ee6e2d3e63af4180fa9b8a471893255', 32),
    'Quake pak0.pak': ('quake/quakepaks/pak0.pak', '13e7532da066ab19d951f1ca1d2314af94ab75c7e156bd76006d339e12cb52ed', 70),
}
ROUTES = {
    ('relay_lock.pwad', 'MAP01'): ('relay_lock_route.trace', 1422),
    ('parallax.pak', 'maps/parallax.bsp'): ('parallax_route.trace', 843),
    ('parallax.bsp', ''): ('parallax_route.trace', 843),
}


def digest(path):
    with path.open('rb') as f:
        return hashlib.file_digest(f, 'sha256').hexdigest()


def directory_entries(path):
    """Independent inventory for the three pinned inputs, not a general importer."""
    with path.open('rb') as source:
        magic, first, second = struct.unpack('<4sII', source.read(12))
        if magic == b'IWAD':
            offset, count = second, first
            record = struct.Struct('<8x8s')
            pattern = re.compile(rb'E[0-9]M[0-9]|MAP[0-9]{2}')
        elif magic == b'PACK' and second % 64 == 0:
            offset, count = first, second // 64
            record = struct.Struct('<56s8x')
            pattern = re.compile(rb'.+\.bsp', re.IGNORECASE)
        else:
            raise SystemExit(f'Unexpected directory format: {path.name}')
        source.seek(offset)
        entries = set()
        for index in range(count):
            raw, = record.unpack(source.read(record.size))
            name = raw.split(b'\0', 1)[0]
            if pattern.fullmatch(name):
                entries.add((index, name.decode('ascii')))
        return entries


def inspect(path, expected, *, audit_directory=False):
    if digest(path) != expected:
        raise SystemExit(f'Unexpected source digest: {path.name}')
    rows = json.loads(subprocess.check_output([ROOT / 'target/debug/ozma-native', 'inspect', path]))
    if audit_directory:
        expected_entries = directory_entries(path)
        reported = {(r['index'], r['entry']) for r in rows}
        if expected_entries != reported or len(rows) != len(reported):
            raise SystemExit(f'Native inspector omitted, duplicated or misidentified entries: {path.name}')
        print(f'{path.name}: {len(reported)} directory positions and names independently matched')
    if digest(path) != expected or not rows or any(r['sha256'] != expected for r in rows):
        raise SystemExit(f'Changed source: {path.name}')
    return rows


def publish(path, text, write):
    if write:
        path.parent.mkdir(exist_ok=True)
        path.write_text(text, encoding='utf8')
    elif path.read_text(encoding='utf8') != text:
        raise SystemExit(f'Stale N12 evidence: {path.name}')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--local', type=Path, help='authorized PortMaster root, read only')
    parser.add_argument('--write', action='store_true', help='regenerate after tests')
    args = parser.parse_args()
    # Publishing a change to the table always requires fresh completion proof.
    subprocess.run(['cargo', 'test', '--locked', '--offline', '--test', 'corpus'], cwd=ROOT, check=True)
    subprocess.run(['cargo', 'build', '--locked', '--offline'], cwd=ROOT, check=True)
    groups = {}
    for manifest in ('SHA256SUMS', 'LEVEL_SHA256SUMS', 'corpus/SHA256SUMS'):
        path = FIX / manifest
        for line in path.read_text().splitlines():
            sha, name = line.split()
            source = path.parent / name
            groups[str(source.relative_to(FIX))] = inspect(source, sha)
    # Fingerprint the reader, projection and gameplay sources independently of
    # Git history. CI must not silently bless stale private results on drift.
    fingerprint = hashlib.sha256()
    for name in ('compat', 'archive', 'sector', 'sector_game', 'doom_assets', 'bsp',
                 'bsp_game', 'quake_assets', 'render', 'types', 'level_geom', 'game'):
        fingerprint.update(bytes.fromhex(digest(ROOT / 'src' / f'{name}.rs')))
    revision = fingerprint.hexdigest()
    if args.local:
        observations = {label: inspect(args.local / path, sha, audit_directory=True)
                        for label, (path, sha, _) in LOCAL.items()}
    else:
        observations = json.loads(PRIVATE.read_text())['observations']
    if set(observations) != set(LOCAL):
        raise SystemExit('Expected exactly three local archives')
    for label, rows in observations.items():
        _, sha, count = LOCAL[label]
        if len(rows) != count or len({row['entry'] for row in rows}) != count or any(
                r['sha256'] != sha or r['status'] not in ('catalogued', 'viewable') or r['trace'] for r in rows):
            raise SystemExit(f'Unexpected entries or untested playability claim: {label}')
    # One line per entry so a change affects only the corresponding result.
    batches = [f'    {json.dumps(label)}: [\n' + ',\n'.join('      ' + json.dumps(row) for row in rows) + '\n    ]'
               for label, rows in observations.items()]
    private = '{\n  "reader": "' + revision + '",\n  "observations": {\n' + ',\n'.join(batches) + '\n  }\n}\n'
    publish(PRIVATE, private, bool(args.local and args.write))
    groups.update(observations)
    lines = ['# N12 map-by-map results', '', '[Method and limitations](README.md) · '
             '[Local diagnostics including substituted material IDs](local-results.json)', '',
             f'Reader fingerprint: `{revision}`. Single-source mounts. Runtime initialization is not a win.', '',
             'Only **playable** rows have recorded Studio-rules completions. No named engine profile is verified. '
             'All rendered materials use flat substitutions. Indices are zero-based directory positions.', '']
    proven = set()
    for label, rows in groups.items():
        counts = Counter(r['status'] for r in rows)
        print(label, dict(counts))
        lines += [f'## {label}', '', f"SHA-256 `{rows[0]['sha256']}` · {rows[0]['resources']}", '',
                  '| Entry | Index | Highest result | Triangles | Runtime | Missing / unsupported | Evidence |',
                  '|---|---:|---|---:|---|---|---|']
        for row in rows:
            key = (label, row['entry'])
            proof = row['reason']
            if row['status'] == 'playable':
                trace, tick = ROUTES[key]
                if row['trace'] != trace or row['runtime'] != 'initialized':
                    raise SystemExit(f'Wrong route: {key}')
                proven.add(key)
                proof = f'Won once at tick {tick} · [{trace}](../fixtures/traces/{trace})'
            details = '; '.join(', '.join(items) for items in (row['missing'], row['unsupported']) if items)
            entry = row['entry'] or ('loose BSP' if label.endswith('.bsp') else 'resources')
            index = row['index'] if row['index'] is not None else '—'
            lines.append(f"| `{entry}` | {index} | {row['status']} | {row['triangles']} | {row['runtime']} | {details or '—'} | {proof} |")
        lines.append('')
    if proven != set(ROUTES):
        raise SystemExit('Missing playable evidence')
    publish(TABLE, '\n'.join(lines), args.write)
    print('N12: verified live fixtures and', 'live local archives' if args.local else 'stored local evidence only')


if __name__ == '__main__':
    main()
