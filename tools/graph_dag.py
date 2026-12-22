"""Run checked-in Studio graph gates in dependency order; stop on first failure."""
import argparse
from graphlib import TopologicalSorter
import json
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parents[1]


def plan(nodes, target):
    graph = {name: row['needs'] for name, row in nodes.items()}
    unknown = {target, *(n for deps in graph.values() for n in deps)} - graph.keys()
    if unknown:
        raise ValueError(f'Unknown nodes: {sorted(unknown)}')
    order = tuple(TopologicalSorter(graph).static_order())
    required = {target}
    for name in reversed(order):
        if name in required:
            required.update(graph[name])
    return [name for name in order if name in required]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--through', default='G4')
    parser.add_argument('--consumer', type=Path, help='Ozagia checkout for G5 and G6')
    parser.add_argument('--plan', action='store_true', help='validate and list without executing')
    args = parser.parse_args()
    nodes = json.loads((ROOT / 'plans/graph-experience.json').read_text())
    order = plan(nodes, args.through)
    for name in order:
        node = nodes[name]
        print(f"{name} <- {', '.join(node['needs']) or 'root'}: {node['work']}", flush=True)
        if args.plan:
            continue
        command = node['check'].copy()
        cwd = ROOT / 'graph'
        if node.get('consumer'):
            if not args.consumer:
                parser.error('Consumer gates require --consumer PATH')
            cwd = args.consumer.resolve()
            if name == 'G5':
                command.extend(['--studio', str(ROOT)])
        subprocess.run(command, cwd=cwd, check=True)


if __name__ == '__main__':
    main()
