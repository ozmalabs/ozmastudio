"""Create a standalone HTML report from qualified synthetic endurance runs."""
import argparse
from pathlib import Path

from qualify_endurance import qualify, read_json

STYLE = """
* { box-sizing: border-box }
body { margin: 0; background: #f1f5f6; color: #182e3d; font: 1rem/1.55 system-ui, sans-serif;
       font-variant-numeric: tabular-nums; overflow-wrap: anywhere }
main { max-width: 72rem; margin: auto; padding: clamp(1rem, 4vw, 3rem) }
h1, h2, h3, p, dl, dd { margin: 0 }
h1 { font-size: clamp(2rem, 5vw, 3rem); line-height: 1.2; margin: .3rem 0 1rem }
h2 { margin: 2rem 0 .75rem }
.status, summary { color: #00645f; font-weight: bold }
.grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(min(100%, 24rem), 1fr));
        gap: 1rem; align-items: start }
article { background: white; border: 1px solid #ccd9df; border-radius: .75rem; padding: 1.2rem; min-width: 0 }
dl > div { display: flex; flex-wrap: wrap; justify-content: space-between; gap: .25rem 1rem;
           border-top: 1px solid #dae3e7; padding: .5rem 0 }
dd { font-weight: bold }
svg { display: block; width: 100%; height: 10rem; border-left: 1px solid; border-bottom: 1px solid;
      background: #f4f8fa; color: #00645f }
.axis { display: flex; justify-content: space-between; gap: .5rem; flex-wrap: wrap }
.scale, .axis, table { font-size: .9rem }
.scale { margin-top: 1rem }
summary { cursor: pointer; padding: .75rem 0 }
summary:focus-visible { outline: 3px solid #164baf }
table { border-collapse: collapse; width: 100%; table-layout: fixed }
th, td { text-align: right; padding: .25rem; border-bottom: 1px solid #ccd9df }
@media print { body { background: white } article { break-inside: avoid } details { display: none } }
"""


def _outcomes(title, rows):
    items = ''.join(f'<div><dt>{label}</dt><dd>{value}</dd></div>' for label, value in rows)
    return f'<article><h3>{title}</h3><dl>{items}</dl></article>'


def _chart(key, title, unit, samples, metric):
    # Keep axis labels outside the SVG so text reflows at narrow widths and high zoom.
    start, end = samples[0][0], samples[-1][0]
    low = min(value for _, value in samples)
    high = max(value for _, value in samples)
    points = []
    rows = []
    for elapsed, value in samples:
        x = (elapsed - start) / (end - start) * 600
        y = 80 if low == high else 5 + (high - value) / (high - low) * 150
        points.append(f'{x:.3f},{y:.3f}')
        rows.append(f'<tr><td>{elapsed}</td><td>{value}</td></tr>')
    scale = (f'Constant: {low} {unit}' if low == high else
             f'Vertical range: {low} to {high} {unit}')
    return f'''<article>
<h3 id="{key}">{title}</h3><p>{metric}</p>
<p class="scale">{scale}</p>
<svg role="img" aria-labelledby="{key} {key}-desc" viewBox="0 0 600 160" preserveAspectRatio="none">
<desc id="{key}-desc">{len(samples)} samples. {scale}. From {samples[0][1]} {unit} at {start} s
to {samples[-1][1]} {unit} at {end} s. All values follow in the sample table.</desc>
<polyline fill="none" stroke="currentColor" stroke-width="3" vector-effect="non-scaling-stroke"
 points="{' '.join(points)}"/>
</svg>
<div class="axis"><span>{start} s</span><span>Elapsed time</span><span>{end} s</span></div>
<details><summary>View {len(samples)} samples</summary>
<table aria-labelledby="{key}"><thead><tr><th scope="col">Elapsed (s)</th>
<th scope="col">Value ({unit})</th></tr></thead><tbody>{''.join(rows)}</tbody></table>
</details></article>'''


def render_report(studio, journals, seconds=7200):
    """Validate first. Only numeric observations and fixed labels enter the page."""
    result = qualify(studio, journals, seconds)
    s, j = result['studio'], result['journals']
    unit = journals.get('peak_rss_unit')
    if unit not in ('KiB', 'bytes'):
        unit = 'native units'
    recovery = _outcomes('Studio recovery', [
        ('Duration', f"{studio['seconds']} s"), ('Projects', result['projects']),
        ('Rounds', s['rounds']), ('Frames', s['frames']), ('Faults', s['faults']),
        ('Recoveries', s['recoveries']), ('Clears', s['clears']),
        *([('Longest recovery', f"{s['longestRecoveryMs']} ms")] if 'longestRecoveryMs' in s else []),
        *([('Longest frame gap', f"{s['maxGapMs']} ms")] if 'maxGapMs' in s else [])])
    workers = _outcomes('Journal workers', [
        ('Duration', f"{journals['seconds']} s"), ('Rounds', j['rounds']),
        ('Total workers', result['workers']), ('Running at active snapshot', journals['active']['running']),
        ('Running at finished snapshot', journals['finished']['running']),
        ('Nodes at finish', journals['finished']['nodes']), ('Edges at finish', journals['finished']['edges']),
        *([('Event publication p95', f"{j['event_p95_seconds']} s")] if 'event_p95_seconds' in j else [])])
    charts = [
        _chart('rss', 'Studio resident memory (RSS)', 'bytes',
               [(v['elapsed'] / 1000, v['rss']) for v in studio['samples']],
               f"Reported peak: {s['peak_rss_bytes']} bytes · Sample change: {s['rss_delta_bytes']:+} bytes"),
        _chart('heap', 'Studio heap used', 'bytes',
               [(v['elapsed'] / 1000, v['heapUsed']) for v in studio['samples']],
               'Used heap at each observation'),
        _chart('journal', 'Journal peak RSS', unit,
               [(v['seconds'], v['peak_rss_native_units']) for v in journals['samples']],
               f"Sample change: {j['rss_delta_native_units']:+} {unit}"),
        _chart('latency', 'Journal projection latency', 'seconds',
               [(v['seconds'], v['projection_seconds']) for v in journals['samples']],
               f"95th percentile (rounded): {j['projection_p95_seconds']} seconds"),
    ]
    return f'''<!doctype html>
<html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Studio and journal endurance report</title><style>{STYLE}</style></head>
<body><main><header><p class="status">Qualification passed · Minimum duration: {seconds} s</p>
<h1>Endurance report</h1>
<p><strong>Synthetic workload.</strong> These observations describe the test runs only.
They do not establish production reliability or performance.</p></header>
<section><h2>Outcomes</h2><div class="grid">{recovery}{workers}</div></section>
<section><h2>Sample history</h2><p>Each chart spans its first to last observation and uses its own scale.
Journal memory is reported in {unit}.</p>
<div class="grid">{''.join(charts)}</div></section></main></body></html>
'''


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--studio', required=True, type=Path)
    parser.add_argument('--journals', required=True, type=Path)
    parser.add_argument('--seconds', type=int, default=7200)
    parser.add_argument('--output', required=True, type=Path, help='New HTML file (must not exist)')
    args = parser.parse_args(argv)
    try:
        html = render_report(read_json(args.studio), read_json(args.journals), args.seconds)
        with args.output.open('x', encoding='utf-8') as output:
            output.write(html)
    except (ValueError, TypeError, OverflowError, OSError) as exc:
        parser.error(str(exc))


if __name__ == '__main__':
    main()
