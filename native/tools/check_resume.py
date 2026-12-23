"""Compare one native window with two separate processes joined by a checkpoint."""
import json
from pathlib import Path
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]


def play(level, frames, *args):
    result = subprocess.run(
        [ROOT / 'target/debug/ozma-native', *level, '--mute', '--smoke', str(frames), *args],
        cwd=ROOT, stdout=subprocess.PIPE, text=True, check=True, timeout=90,
    )
    return json.loads(result.stdout)


with tempfile.TemporaryDirectory() as folder:
    for name, level in [
        ('relay', ['--sector-wad', 'fixtures/relay_lock.pwad', 'MAP01']),
        ('atrium', ['--bsp-pak', 'fixtures/parallax.pak', 'maps/parallax.bsp']),
    ]:
        slot = Path(folder) / name
        baseline = play(level, 60)
        first = play(level, 30, '--save', slot)
        saved = slot.read_bytes()
        second = play(level, 30, '--resume', slot)
        if first['stats']['sim_ticks'] != 30 or second['stats']['sim_ticks'] != 60:
            raise SystemExit(f'{name}: wrong checkpoint tick or continuation length')
        if saved != slot.read_bytes() or json.loads(saved)['state'] != first['state_digest']:
            raise SystemExit(f'{name}: incorrect or overwritten checkpoint')
        for field in ('stats', 'phase', 'state_digest'):
            if baseline[field] != second[field]:
                raise SystemExit(f'{name}: {field} diverged after process restart')
        print(name, '60 ticks == 30 + restart + 30:', second['state_digest'])
