"""Offline tests for the systemd-run endurance launcher."""
import json
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

import run_endurance


class LauncherTests(unittest.TestCase):
    def test_duration_bounds_and_private_non_overwriting_directory(self):
        with tempfile.TemporaryDirectory() as parent:
            for seconds in (64, 86401):
                with self.assertRaises(ValueError):
                    run_endurance.launch(seconds, parent)
            with patch('run_endurance.subprocess.run') as service:
                first = run_endurance.launch(65, parent)
                second = run_endurance.launch(65, parent)
            self.assertNotEqual(first, second)
            self.assertEqual(first.stat().st_mode & 0o777, 0o700)
            self.assertEqual(service.call_count, 2)
            self.assertNotIn('OZAGIA_STATE_DIR', service.call_args.kwargs['env'])
            self.assertIn('--user', service.call_args.args[0])

    def test_worker_runs_both_children_parallel_validates_and_writes_terminal_state(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            studio = {'synthetic': True, 'seconds': 65, 'projects': 8, 'workers': 256,
                      'rounds': 5, 'frames': 5, 'clears': 1, 'recovery': True,
                      'faults': 1, 'recoveries': 1, 'peakRssBytes': 1200,
                      'samples': [{'elapsed': i * 60000, 'rss': 1000, 'heapUsed': 500,
                                   'frames': i + 1, 'clears': i} for i in range(2)]}
            journals = {'seconds': 65, 'rounds': 2,
                        'active': {'workers': 256, 'running': 256, 'nodes': 280, 'edges': 272, 'projection_seconds': .1},
                        'finished': {'workers': 256, 'running': 0, 'nodes': 280, 'edges': 272, 'projection_seconds': .1},
                        'samples': [{'seconds': i * 32, 'projection_seconds': .1, 'peak_rss_native_units': 10} for i in (1, 2)]}
            launched = []
            def fake_popen(command, **kwargs):
                value = studio if not launched else journals
                launched.append(command)
                kwargs['stdout'].write(json.dumps(value).encode() + b'\n')
                class Child:
                    returncode = 0
                    def poll(self): return 0
                return Child()
            with patch('run_endurance.revision',return_value='fixture'),patch('run_endurance.subprocess.Popen', side_effect=fake_popen):
                code = run_endurance._run_children(root, 65)
            self.assertEqual(code, 0, (root / 'status.json').read_text())
            self.assertEqual(json.loads((root / 'status.json').read_text())['state'], 'succeeded')
            result = json.loads((root / 'summary.json').read_text())
            self.assertEqual(result['workers'], 256)
            self.assertEqual(result['studio_git'], 'fixture')
            self.assertTrue((root/'report.html').exists())

    def test_nonzero_child_fails_closed_and_preserves_stderr(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            class Child:
                returncode = 7
                def poll(self): return 7
            with patch('run_endurance.revision',return_value='fixture'),patch('run_endurance.subprocess.Popen', return_value=Child()):
                self.assertEqual(run_endurance._run_children(root, 65), 1)
            self.assertEqual(json.loads((root / 'status.json').read_text())['state'], 'failed')
            self.assertFalse((root / 'summary.json').exists())


if __name__ == '__main__':
    unittest.main()
