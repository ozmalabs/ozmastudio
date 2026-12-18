"""Export a clean Studio checkout using Ozagia's own portfolio CLI. No dispatch."""
import argparse
import hashlib
import json
from pathlib import Path
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[1]
PREFIX = 'ozmastudio:delivery:'
PLAN = 'plans/studio.md'
LANES = {'R': 4, 'C': 6, 'H': 7, 'F': 5, 'P': 4, 'I': 4, 'A': 3,
         'V': 3, 'L': 3, 'M': 4, 'J': 4, 'E': 4, 'Q': 3}
EXPECTED = set()
for lane, count in LANES.items():
    start = 0 if lane in ('R', 'C') else 1
    EXPECTED.update(f'{lane}{n:02}' for n in range(start, start + count))
EXPECTED.update(f'ST{i}' for i in range(8))


def require(condition, message):
    if not condition:
        raise ValueError(message)


def git(*args):
    return subprocess.check_output(['git', '-C', ROOT, *args], text=True).strip()


def validate(graph):
    require(graph.get('ok') and not graph['cycles'], 'failed import or cycle')
    for key in ('omissions', 'rejected_rows', 'rejected_links', 'rejected_ci',
                'unresolved_links', 'ambiguous_task_ids', 'stale_ci', 'plans_without_tasks'):
        require(graph['counts'][key] == 0, key)
    tasks = {t['local_id']: t for t in graph['tasks']}
    require(set(tasks) == EXPECTED and len(graph['tasks']) == len(EXPECTED), 'task inventory changed')
    require(graph['critical_path']['state'] == 'complete', 'incomplete dependency graph')
    for key, t in tasks.items():
        require(t['id'] == PREFIX + key and t['source_revision_state'] == 'current', key + ': stale source')
        require(t['status'] in {'planned', 'active', 'done'} and t['summary'] and
                t['owner'] not in ('', 'unknown'), key + ': invalid state, work or owner')
        require(not t.get('unknown_dependencies') and len(set(t['needs'])) == len(t['needs']),
                key + ': invalid dependency')
        if t['status'] in ('active', 'done'):
            require(all(tasks[d]['status'] == 'done' for d in t['needs']), key + ': premature progress')
    # Ozagia verifies direct dependencies. A stale ancestor must also stop export.
    for key, t in tasks.items():
        if t['status'] == 'done':
            require(t['readiness'] == 'verified_done', key + ': reverify completed task on this HEAD')
    require({k for k, t in tasks.items() if not t['needs']} == {'R00'}, 'unexpected root')
    require(EXPECTED - {d for t in tasks.values() for d in t['needs']} == {'ST7'}, 'orphaned lane')
    require(set(tasks['ST4']['needs']) == {'I04', 'A03', 'V03', 'L03', 'M04'}, 'workspace join')
    require(set(tasks['ST5']['needs']) == {'J03', 'J04'}, 'production join')
    require(len(graph['edges']) == 82, 'edge inventory changed')


def write(path, value):
    path.write_text(json.dumps(value, indent=2, sort_keys=True) + '\n', encoding='utf-8')


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument('out', type=Path, help='new private directory outside the checkout')
    ap.add_argument('--ci', type=Path, help='reviewed Ozagia CI receipt array for this revision')
    ap.add_argument('--client', type=Path, required=True, help='trusted ozagia-portfolio binary')
    ap.add_argument('--task', default='R00', choices=sorted(EXPECTED))
    ap.add_argument('--schedule', type=Path, help='optional snapshot-bound schedule inputs JSON')
    args = ap.parse_args()
    out = args.out.resolve()
    require(not out.is_relative_to(ROOT), 'output must be outside Studio')
    require(not git('status', '--porcelain'), 'dirty checkout')
    head = git('rev-parse', 'HEAD')
    ci = json.loads(args.ci.read_text()) if args.ci else []
    require(isinstance(ci, list), 'expected CI array')
    ids = [row['task'] for row in ci]
    require(len(set(ids)) == len(ids) and all(row['state'] in ('passed', 'failed') for row in ci),
            'duplicate or invalid CI')
    out.mkdir(mode=0o700, exist_ok=False)
    manifest = out / 'portfolio.json'
    write(manifest, {'version': 1, 'members': [{'id': 'ozmastudio', 'root': str(ROOT),
          'revision': head, 'plans': [{'id': 'delivery', 'path': PLAN}]}], 'ci': ci})
    raw = subprocess.check_output([sys.executable, '-B', '-m', 'ozagia.portfolio_cli',
                                   'graph', '--manifest', str(manifest)], cwd=out)
    graph = json.loads(raw)
    validate(graph)
    require(all(graph['ci_evidence'][i]['state'] in ('passed', 'failed') for i in ids),
            'invalid CI metadata')
    client = str(args.client.resolve(strict=True))

    def project(*command):
        return json.loads(subprocess.check_output([client, *command], input=raw, cwd=out))

    queue = project('queue')
    require(not queue['ambiguous'], 'ambiguous Rust queue')
    path = project('critical-path')
    require(path['critical_path'] == graph['critical_path'], 'critical path disagreement')
    brief = project('brief', PREFIX + args.task)
    require(brief['task']['id'] == PREFIX + args.task, 'brief identity mismatch')
    require(queue['snapshot_digest'] == path['snapshot'] == brief['snapshot'] == graph['snapshot_digest'],
            'snapshot disagreement')
    if args.schedule:
        request = {'graph_json': raw.decode(), 'inputs': json.loads(args.schedule.read_text())}
        preview = json.loads(subprocess.check_output([client, 'schedule'],
                             input=json.dumps(request).encode(), cwd=out))
        require(preview['snapshot_digest'] == graph['snapshot_digest'], 'stale schedule')
        write(out / 'schedule.json', preview)
    require(not git('status', '--porcelain') and git('rev-parse', 'HEAD') == head,
            'checkout changed during export')
    (out / 'graph.json').write_bytes(raw)
    for name, obj in [('queue', queue), ('critical-path', path), ('brief', brief)]:
        write(out / (name + '.json'), obj)
    summary = {'revision': head, 'snapshot': graph['snapshot_digest'],
               'graph_sha256': hashlib.sha256(raw).hexdigest(), 'tasks': len(graph['tasks']),
               'edges': len(graph['edges']), 'critical_path': path['critical_path']['length'],
               'candidates': [t['id'] for t in queue['candidates']],
               'blocked': len(queue['blocked']), 'unknown': len(queue['unknown']),
               'verified_done': len(queue['verified_done'])}
    write(out / 'summary.json', summary)
    print(json.dumps(summary, indent=2))


if __name__ == '__main__':
    main()
