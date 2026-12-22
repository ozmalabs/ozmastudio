"""Offline fixtures for completed endurance report qualification."""
import copy
import unittest

from qualify_endurance import qualify


def studio_report():
    return {'synthetic': True, 'seconds': 120, 'projects': 8, 'workers': 256,
            'rounds': 10, 'frames': 10, 'clears': 2, 'recovery': True,
            'faults': 1, 'recoveries': 1, 'peakRssBytes': 1200,
            'samples': [{'elapsed': i * 60000, 'rss': 1000 + i * 20, 'heapUsed': 500,
                         'frames': i, 'clears': 1} for i in range(2)]}


def journals_report():
    return {'seconds': 120, 'rounds': 3,
            'active': {'workers': 256, 'running': 256, 'nodes': 280, 'edges': 272,
                       'projection_seconds': .2},
            'finished': {'workers': 256, 'running': 0, 'nodes': 280, 'edges': 272,
                         'projection_seconds': .3},
            'samples': [{'seconds': i*40, 'projection_seconds': x, 'peak_rss_native_units': r}
                        for i,(x,r) in enumerate(((.1, 100), (.2, 120), (.4, 140)))]}


class QualifyEndurance(unittest.TestCase):
    def test_short_valid_fixture_and_privacy_safe_output(self):
        result = qualify(studio_report(), journals_report(), 120)
        self.assertTrue(result['ok'])
        self.assertEqual(result['studio']['rss_delta_bytes'], 20)
        self.assertEqual(result['journals']['projection_p95_seconds'], .4)
        self.assertEqual(result['studio']['samples'], 2)
        self.assertNotIn('Synthetic worker', str(result))

    def test_rejects_bad_duration_counts_recovery_coverage_and_transition(self):
        mutations = [
            (lambda s, j: s.update(seconds=119), 'duration'),
            (lambda s, j: s.update(workers=255), 'count'),
            (lambda s, j: s.update(recoveries=0), 'recovery'),
            (lambda s, j: s.update(samples=s['samples'][:1]), 'sample'),
            (lambda s, j: j['finished'].update(running=1), 'transition'),
        ]
        for mutate, label in mutations:
            with self.subTest(label=label):
                s, j = studio_report(), journals_report()
                mutate(s, j)
                with self.assertRaises(ValueError):
                    qualify(s, j, 120)

    def test_rejects_malformed_nonfinite_and_resource_values(self):
        for replacement in (float('nan'), float('inf'), -1, 'secret'):
            with self.subTest(value=replacement):
                s = copy.deepcopy(studio_report())
                s['samples'][0]['rss'] = replacement
                with self.assertRaises(ValueError):
                    qualify(s, journals_report(), 120)
        with self.assertRaises(ValueError):
            qualify([], journals_report(), 120)
        with self.assertRaises(ValueError):
            qualify(studio_report(), {'seconds': 120}, 120)


if __name__ == '__main__':
    unittest.main()
