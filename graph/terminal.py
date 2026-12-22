#!/usr/bin/env python3
"""Present an explicitly supplied, already-admitted local graph snapshot."""
import argparse
import json
import os
import stat
import sys
import time

MAX_BYTES = 10 * 1024 * 1024
MAX_NODES = 10000
MAX_EDGES = 20000


def clean(value, limit=160):
    """Render plain text only; escape controls, bidi marks and terminal escapes."""
    value = str(value)
    out = []
    for ch in value[:limit]:
        n = ord(ch)
        if n < 32 or 127 <= n < 160 or n in (0x202A, 0x202B, 0x202D, 0x202E, 0x2066, 0x2067, 0x2068, 0x2069):
            out.append('?')
        else:
            out.append(ch)
    if len(value) > limit:
        out.append('…')
    return ''.join(out)


def admit(s):
    def count(value):
        return type(value) is int and 0 <= value < 2**53
    if not isinstance(s, dict) or set(s) != {'source', 'revision', 'aperture', 'graph'}:
        raise ValueError('invalid snapshot')
    a, g = s['aperture'], s['graph']
    if not isinstance(a, dict) or not isinstance(g, dict):
        raise ValueError('invalid snapshot')
    if not isinstance(s['source'], str) or not s['source'] or not count(s['revision']):
        raise ValueError('invalid snapshot')
    if not all(k in a for k in ('id', 'generation', 'scope', 'stale')) or a['stale'] is not False or not count(a['generation']):
        raise ValueError('snapshot unavailable')
    if not isinstance(a['scope'], str) or not isinstance(a['id'], str):
        raise ValueError('invalid aperture')
    nodes, edges = g.get('nodes'), g.get('edges')
    if not isinstance(nodes, list) or not isinstance(edges, list) or len(nodes) > MAX_NODES or len(edges) > MAX_EDGES:
        raise ValueError('invalid graph')
    ids = set()
    for n in nodes:
        if not isinstance(n, dict) or not all(isinstance(n.get(k), str) for k in ('id', 'label', 'kind')) or n['id'] in ids:
            raise ValueError('invalid node')
        ids.add(n['id'])
        if 'metrics' in n:
            m = n['metrics']
            if (not isinstance(m, dict) or set(m) != {'running', 'queued', 'attempts'}
                    or not all(count(v) for v in m.values()) or m['running'] + m['queued'] > m['attempts']):
                raise ValueError('invalid counts')
    for e in edges:
        if not isinstance(e, dict) or e.get('source') not in ids or e.get('target') not in ids or not isinstance(e.get('kind'), str):
            raise ValueError('invalid edge')
    return s


def read_snapshot(path, watch=False):
    before = os.lstat(path)
    if not stat.S_ISREG(before.st_mode) or before.st_size > MAX_BYTES:
        raise ValueError('snapshot unavailable')
    flags = os.O_RDONLY | getattr(os, 'O_NOFOLLOW', 0) | getattr(os, 'O_NONBLOCK', 0)
    fd = os.open(path, flags)
    try:
        opened = os.fstat(fd)
        if watch and abs(time.time() - opened.st_mtime) > 15:
            raise ValueError('expired snapshot')
        if not stat.S_ISREG(opened.st_mode) or opened.st_size > MAX_BYTES or (before.st_ino, before.st_dev) != (opened.st_ino, opened.st_dev):
            raise ValueError('snapshot unavailable')
        data = os.read(fd, MAX_BYTES + 1)
        after = os.stat(path, follow_symlinks=False)
        if len(data) != opened.st_size or len(data) > MAX_BYTES or (after.st_ino, after.st_dev, after.st_mtime_ns) != (opened.st_ino, opened.st_dev, opened.st_mtime_ns):
            raise ValueError('snapshot unavailable')
        return admit(json.loads(data.decode('utf-8')))
    finally:
        os.close(fd)


def render(s):
    graph = s['graph']
    print('ozma graph · revision ' + str(s['revision']) + ' · scope ' + clean(s['aperture']['scope']))
    groups = {}
    for n in graph['nodes']:
        groups.setdefault(n.get('group') or 'Ungrouped', []).append(n)
    for group in sorted(groups, key=lambda x: clean(x).casefold()):
        print('\n[' + clean(group) + ']')
        for n in groups[group]:
            line = '  ' + clean(n['label']) + ' (' + clean(n['kind']) + ')'
            if isinstance(n.get('state'), str): line += ' · ' + clean(n['state'])
            m = n.get('metrics')
            if isinstance(m, dict) and all(isinstance(m.get(k), int) and m[k] >= 0 for k in ('running', 'queued', 'attempts')):
                line += ' · running ' + str(m['running']) + ' queued ' + str(m['queued']) + ' attempts ' + str(m['attempts'])
            print(line)
    print('\nLinks')
    labels = {n['id']: n['label'] for n in graph['nodes']}
    for e in graph['edges']:
        print('  ' + clean(labels[e['source']]) + ' --' + clean(e['kind']) + '--> ' + clean(labels[e['target']]))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('snapshot', help='explicit local admitted snapshot JSON file')
    parser.add_argument('--watch', action='store_true', help='refresh every second')
    args = parser.parse_args()
    pinned = None
    try:
        while True:
            try:
                s = read_snapshot(args.snapshot, args.watch)
                key = (s['source'], s['aperture']['id'], s['aperture']['scope'], s['aperture']['generation'])
                if pinned is not None and (key != pinned or s['revision'] < revision or (s['revision'] == revision and s != last)):
                    raise ValueError('snapshot unavailable')
                pinned, revision = key, s['revision']
                last = s
                if args.watch and sys.stdout.isatty(): print('\x1b[2J\x1b[H', end='')
                render(s)
            except Exception:
                if args.watch and sys.stdout.isatty(): print('\x1b[2J\x1b[H', end='')
                print('Snapshot unavailable.', flush=True)
                if not args.watch: return 1
            if not args.watch: return 0
            time.sleep(1)
    except KeyboardInterrupt:
        return 0


if __name__ == '__main__':
    sys.exit(main())
