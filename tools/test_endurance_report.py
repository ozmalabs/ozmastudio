"""Offline fixture tests for the standalone endurance report."""
import json
import unittest
from contextlib import redirect_stderr
from io import StringIO
from pathlib import Path
from tempfile import TemporaryDirectory
from xml.etree import ElementTree

from endurance_report import main, render_report
from test_qualify_endurance import journals_report, studio_report


class EnduranceReport(unittest.TestCase):
    def setUp(self):
        folder = TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        root = Path(folder.name)
        self.studio = root / 'private-studio.json'
        self.journals = root / 'private-journals.json'
        self.output = root / 'report.html'
        self.args = ['--studio', str(self.studio), '--journals', str(self.journals),
                     '--output', str(self.output)]
        s, j = studio_report(), journals_report()
        s['samples'][0]['label'] = '<script>private()</script>'
        j['active']['path'] = '/private/worker'
        self.studio.write_text(json.dumps(s))
        self.journals.write_text(json.dumps(j))

    def test_offline_report_includes_only_selected_metrics(self):
        main(self.args + ['--seconds', '120'])
        html = self.output.read_text(encoding='utf-8')
        for forbidden in ('<script', 'private', str(self.output.parent), 'http:', 'https:',
                          'src=', 'href=', 'url(', '@import'):
            self.assertNotIn(forbidden, html.lower())
        for expected in ('lang="en"', 'width=device-width', 'Synthetic workload',
                         'Faults</dt><dd>1', 'Recoveries</dt><dd>1', 'Clears</dt><dd>2',
                         'Running at active snapshot</dt><dd>256',
                         'Running at finished snapshot</dt><dd>0',
                         '1200 bytes', '+20 bytes', '+40 native units', '0.4 seconds'):
            self.assertIn(expected, html)
        self.assertEqual(html.count('<svg '), 4)
        self.assertEqual(html.count('<table '), 4)
        for part in html.split('<svg ')[1:]:
            svg = ElementTree.fromstring('<svg ' + part.split('</svg>')[0] + '</svg>')
            self.assertEqual(svg.get('role'), 'img')
            for label in svg.get('aria-labelledby').split():
                self.assertIn(f'id="{label}"', html)
            self.assertTrue(svg.findtext('desc'))
            self.assertTrue(svg.find('polyline').get('points'))

    def test_irregular_time_flat_heap_and_decreasing_memory(self):
        s, j = studio_report(), journals_report()
        s['samples'][1]['rss'] = 900
        j['samples'][1]['seconds'] = 20
        html = render_report(s, j, 120)
        self.assertIn('-100 bytes', html)
        self.assertIn('Constant: 500 bytes', html)
        self.assertIn('0.000,80.000 600.000,80.000', html)
        self.assertIn('0.000,155.000 150.000,105.000 600.000,5.000', html)
        self.assertIn('<td>20</td><td>0.2</td>', html)
        self.assertIn('<td>60.0</td><td>900</td>', html)

    def assert_rejected(self, message, *options):
        errors = StringIO()
        with redirect_stderr(errors), self.assertRaises(SystemExit) as exit_status:
            main(self.args + list(options))
        self.assertEqual(exit_status.exception.code, 2)
        self.assertIn(message, errors.getvalue())

    def test_validation_before_output(self):
        self.assert_rejected('duration')  # Default threshold is 7200 seconds.
        self.assertFalse(self.output.exists())
        j = journals_report()
        j['finished']['running'] = 1
        self.journals.write_text(json.dumps(j))
        self.assert_rejected('transition', '--seconds', '120')
        self.assertFalse(self.output.exists())
        self.studio.write_text('{')
        self.assert_rejected('cannot read JSON', '--seconds', '120')
        self.assertFalse(self.output.exists())

    def test_existing_file_preserved(self):
        self.output.write_text('original')
        self.assert_rejected('File exists', '--seconds', '120')
        self.assertEqual(self.output.read_text(), 'original')


if __name__ == '__main__':
    unittest.main()
