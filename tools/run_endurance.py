"""Run both synthetic endurance exercises under a single Linux user service."""
import argparse
import json
import os
import shutil
import subprocess
import sys
import tempfile
import time
import uuid
from contextlib import ExitStack
from pathlib import Path

from endurance_report import render_report
from qualify_endurance import qualify, read_json

STUDIO = Path(__file__).resolve().parents[1]
OZAGIA = STUDIO.parent / 'ozagia'


def revision(repo):
    return subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=repo, text=True).strip()


def write(path, text):
    with tempfile.NamedTemporaryFile('w', dir=path.parent, delete=False, encoding='utf-8') as f:
        f.write(text)
        f.flush()
        os.fsync(f.fileno())
    os.replace(f.name, path)


def _run_children(root, seconds, node='node'):
    started = time.time()
    env = dict(os.environ, TMPDIR=str(root))
    env.pop('OZAGIA_STATE_DIR', None)
    commands = [('studio', STUDIO, [node, 'graph/soak.mjs', str(seconds)]),
                ('journals', OZAGIA, [str(OZAGIA/'.venv/bin/python'), 'scripts/qualify_studio_fleet.py',
                                     '--workers', '256', '--seconds', str(seconds)])]
    children = []

    def status(state, **extra):
        write(root/'status.json', json.dumps(dict(state=state, started=started, seconds=seconds, **extra)))

    try:
        status('running')
        pins = {'studio_git': revision(STUDIO), 'ozagia_git': revision(OZAGIA)}
        with ExitStack() as stack:
            for name, repo, command in commands:
                out = stack.enter_context((root/f'{name}.json').open('xb'))
                err = stack.enter_context((root/f'{name}.stderr').open('xb'))
                children.append(subprocess.Popen(command, cwd=repo, env=env, stdout=out, stderr=err))
            deadline = time.monotonic()+seconds+240
            while True:
                codes = [p.poll() for p in children]
                if any(c not in (None, 0) for c in codes):
                    raise RuntimeError(f'workload exit codes {codes}; inspect child stderr')
                if None not in codes:
                    break
                if time.monotonic() >= deadline:
                    raise TimeoutError('workload timeout')
                time.sleep(.25)
        studio, journals = read_json(root/'studio.json'), read_json(root/'journals.json')
        result = qualify(studio, journals, seconds)
        write(root/'report.html', render_report(studio, journals, seconds))
        write(root/'summary.json', json.dumps({**result, **pins}, indent=2))
        status('succeeded', finished=time.time())
        return 0
    except (OSError, ValueError, TypeError, RuntimeError, subprocess.SubprocessError, KeyboardInterrupt) as exc:
        for p in children:
            if p.poll() is None:
                p.terminate()
                try:
                    p.wait(timeout=5)
                except subprocess.TimeoutExpired:
                    p.kill()
                    p.wait()
        status('failed', error=str(exc)[:500], finished=time.time())
        return 1


def launch(seconds=7200, output=None, wait=False):
    if not 65 <= seconds <= 86400:
        raise ValueError('seconds must be between 65 and 86400')
    parent = Path(output or tempfile.gettempdir()).expanduser().resolve()
    parent.mkdir(parents=True, exist_ok=True)
    root = Path(tempfile.mkdtemp(prefix='ozagia-endurance-', dir=parent))
    unit = f'ozagia-endurance-{uuid.uuid4().hex[:12]}'
    write(root/'status.json', json.dumps({'state':'queued', 'unit':unit, 'seconds':seconds}))
    command = ['systemd-run', '--user', '--unit', unit, '--collect', '--property', 'UMask=0077',
               '--property', f'RuntimeMaxSec={seconds+300}s', *(['--wait'] if wait else []),
               sys.executable, str(Path(__file__).resolve()), '--worker', str(root),
               '--seconds', str(seconds), '--node', shutil.which('node') or 'node']
    try:
        subprocess.run(command, check=True, env={k:v for k,v in os.environ.items() if k!='OZAGIA_STATE_DIR'})
    except (OSError, subprocess.SubprocessError) as exc:
        if read_json(root/'status.json')['state']=='queued':
            write(root/'status.json', json.dumps({'state':'failed','error':'service launch failed'}))
        raise RuntimeError(f'check {root}/status.json') from exc
    return root


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--seconds', type=int, default=7200)
    parser.add_argument('--output', type=Path, help='parent directory for a new private run')
    parser.add_argument('--wait', action='store_true', help='wait for the user service to finish')
    parser.add_argument('--worker', type=Path, help=argparse.SUPPRESS)
    parser.add_argument('--node', default='node', help=argparse.SUPPRESS)
    args = parser.parse_args()
    try:
        if args.worker:
            if not 65<=args.seconds<=86400 or args.worker.is_symlink() or read_json(args.worker/'status.json')['state']!='queued':
                parser.error('invalid worker arguments')
            return _run_children(args.worker,args.seconds,args.node)
        print(launch(args.seconds,args.output,args.wait))
        return 0
    except (OSError, RuntimeError, ValueError) as exc:
        parser.error(str(exc))


if __name__=='__main__':
    raise SystemExit(main())
