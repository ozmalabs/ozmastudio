"""Offline, disposable Ozagia graph tests; synthetic receipts never leave the fixture."""
from datetime import datetime, timezone
import json
import os
from pathlib import Path
import subprocess
import tempfile
import unittest

from ozagia.core.portfolio import load
from portfolio import ROOT, PLAN, PREFIX, validate


class DeliveryGraph(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.base = Path(temp.name)
        self.repo = self.base / 'fixture'
        self.repo.mkdir()
        self.plan = self.repo / PLAN
        self.plan.parent.mkdir()
        self.git('init', '-q')

    def git(self, *args):
        return subprocess.check_output(['git', '-C', self.repo, '-c', 'user.name=fixture',
                                        '-c', 'user.email=offline@example.invalid',
                                        '-c', 'core.hooksPath=/dev/null', '-c', 'commit.gpgSign=false',
                                        *args], text=True).strip()

    def graph(self, done=(), replace=None, stale=False):
        text = (ROOT / PLAN).read_text()
        for task in done:
            text = '\n'.join(line.replace('| planned |', '| done |') if
                             line.startswith(f'| {task} |') else line for line in text.split('\n'))
        if replace:
            text = text.replace(*replace)
        self.plan.write_text(text)
        self.git('add', PLAN)
        self.git('commit', '--allow-empty', '-qm', 'synthetic plan only')
        head = self.git('rev-parse', 'HEAD')
        ci = [{'task': PREFIX + task, 'revision': head, 'observed_revision': 'old' if stale else head,
               'state': 'passed', 'observed_at': datetime.now(timezone.utc).isoformat(),
               'max_age_seconds': 60} for task in done]
        manifest = self.base / 'test.json'
        manifest.write_text(json.dumps({'version': 1, 'members': [{'id': 'ozmastudio',
            'root': str(self.repo), 'revision': head, 'plans': [{'id': 'delivery', 'path': PLAN}]}], 'ci': ci}))
        return load(manifest)

    def project(self, cmd, value):
        return json.loads(subprocess.check_output([os.environ['OZAGIA_CLIENT'], cmd],
                          input=json.dumps(value).encode()))

    def test_all_frontiers(self):
        done = set()
        for _ in range(63):
            g = self.graph(done)
            validate(g)
            q = self.project('queue', g)
            expected = {t['local_id'] for t in g['tasks'] if t['local_id'] not in done
                        and set(t['needs']) <= done}
            self.assertEqual({t['id'] for t in q['candidates']}, {PREFIX + k for k in expected})
            self.assertFalse(q['ambiguous'])
            if not done:
                self.assertEqual(expected, {'R00'})
                preview = self.project('schedule', {'graph_json': json.dumps(g), 'inputs': {
                    'schema': 'ozagia.portfolio-schedule-input.v1', 'snapshot_digest': g['snapshot_digest'],
                    'budget_unit': 'fixture', 'capacity': 1, 'budget_remaining': 1,
                    'task_costs': {PREFIX + 'R00': 1}}})
                self.assertEqual(preview['scheduled'], [{'id': PREFIX + 'R00', 'cost': 1}])
            if done == {'R00'}:
                self.assertEqual(expected, {'R01', 'R02'})
            if not expected:
                self.assertEqual(len(q['verified_done']), 62)
                return
            done.update(expected)
        self.fail('no terminal frontier')

    def test_invalid_inputs(self):
        for replacement in [('| R00 | — |', '| R00 | ST7 |'),
                            ('| R01 | R00 |', '| R01 | missing |'),
                            ('| R01 | R00 |', '| R00 | R00 |'),
                            ('| R02 | R00 |', '| R02 | — |')]:
            with self.subTest(replacement=replacement), self.assertRaises(ValueError):
                validate(self.graph(replace=replacement))
        with self.assertRaises(ValueError):
            validate(self.graph(['R00'], stale=True))
        self.graph()
        self.plan.write_text(self.plan.read_text() + '\n')
        dirty = load(self.base / 'test.json')
        with self.assertRaises(ValueError):
            validate(dirty)
        self.assertFalse(self.project('queue', dirty)['candidates'])


if __name__ == '__main__':
    unittest.main()
