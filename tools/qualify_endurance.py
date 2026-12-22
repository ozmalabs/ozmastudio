"""Validate completed, privacy-safe Studio and Ozagia endurance reports."""
import argparse
import json
import math
import sys
from itertools import pairwise
from pathlib import Path

MAX_REPORT_BYTES = 16 * 1024 * 1024


def _unique_object(pairs):
    result = {}
    for key, value in pairs:
        if key in result:
            raise ValueError(f'duplicate JSON key: {key}')
        result[key] = value
    return result


def number(value, name, *, integer=False, minimum=0):
    if isinstance(value, bool) or not isinstance(value, (int, float)) or abs(value)>2**53-1 or not math.isfinite(value):
        raise ValueError(f'{name} must be a finite number')
    if integer and not isinstance(value, int):
        raise ValueError(f'{name} must be an integer')
    if value < minimum:
        raise ValueError(f'{name} must be at least {minimum}')
    return value


def read_json(path):
    try:
        with Path(path).open('rb') as source:
            raw = source.read(MAX_REPORT_BYTES + 1)
        if len(raw) > MAX_REPORT_BYTES:
            raise ValueError('JSON report is too large')
        return json.loads(raw.decode('utf-8'), object_pairs_hook=_unique_object,
                          parse_constant=lambda value: (_ for _ in ()).throw(ValueError(f'invalid JSON number: {value}')))
    except (OSError, UnicodeError, json.JSONDecodeError, ValueError) as exc:
        raise ValueError(f'cannot read JSON report: {exc}') from exc


def p95(values):
    if not values:
        raise ValueError('samples must not be empty')
    ordered = sorted(values)
    return ordered[max(0, math.ceil(.95 * len(ordered)) - 1)]


def qualify(studio, journals, expected_seconds=7200):
    """Return only aggregate qualification metrics, never report contents."""
    expected_seconds = number(expected_seconds, 'expected seconds', minimum=1)
    if not isinstance(studio, dict) or not isinstance(journals, dict):
        raise TypeError('reports must be JSON objects')
    seconds = number(studio.get('seconds'), 'studio seconds', minimum=1)
    if seconds < expected_seconds:
        raise ValueError('studio duration is too short')
    for key, target in (('projects', 8), ('workers', 256)):
        if number(studio.get(key), f'studio {key}', integer=True) != target:
            raise ValueError(f'studio {key} count mismatch')
    rounds = number(studio.get('rounds'), 'studio rounds', integer=True, minimum=1)
    frames = number(studio.get('frames'), 'studio frames', integer=True, minimum=1)
    if frames < rounds * .8:
        raise ValueError('insufficient Studio frame coverage')
    faults = number(studio.get('faults'), 'studio faults', integer=True, minimum=1)
    recoveries = number(studio.get('recoveries'), 'studio recoveries', integer=True)
    clears = number(studio.get('clears'), 'studio clears', integer=True, minimum=1)
    if frames > 8*rounds+clears+1 or rounds < 5:
        raise ValueError('invalid Studio round counts')
    # The last injection is skipped if fewer than 1.8 seconds remain.
    scheduled = (rounds-5)//1200+1
    if not max(1,scheduled-1)<=faults<=scheduled:
        raise ValueError('invalid Studio fault count')
    timings={}
    for key in ('longestRecoveryMs','maxGapMs'):
        if key in studio:
            timings[key]=number(studio[key],key,integer=True,minimum=1)
    if recoveries != faults or clears < faults or studio.get('recovery') is not True:
        raise ValueError('Studio fault recovery mismatch')
    if not isinstance(studio.get('synthetic'), bool) or not studio['synthetic']:
        raise ValueError('Studio report is not synthetic')
    samples = studio.get('samples')
    if not isinstance(samples, list) or len(samples) < max(2, math.floor(seconds / 61)):
        raise ValueError('insufficient Studio sample coverage')
    rss = []
    last_elapsed = -1
    prior_frames=prior_clears=0
    for sample in samples:
        if not isinstance(sample, dict):
            raise TypeError('invalid Studio sample')
        elapsed = number(sample.get('elapsed'), 'sample elapsed', integer=True)
        value = number(sample.get('rss'), 'sample RSS', integer=True, minimum=1)
        number(sample.get('heapUsed'), 'sample heap', integer=True)
        sample_frames = number(sample.get('frames'), 'sample frames', integer=True)
        sample_clears = number(sample.get('clears'), 'sample clears', integer=True)
        if sample_frames <= prior_frames or sample_clears < prior_clears or sample_frames > frames or sample_clears > clears:
            raise ValueError('invalid Studio sample counters')
        prior_frames,prior_clears=sample_frames,sample_clears
        if elapsed <= last_elapsed or elapsed > seconds*1000 + 5 or elapsed-last_elapsed > 70000:
            raise ValueError('invalid Studio sample timeline')
        last_elapsed = elapsed
        rss.append(value)
    # Gauge samples may fall after GC; clears can occur after the final sample.
    if seconds*1000-last_elapsed > 70000:
        raise ValueError('missing final Studio observations')
    peak = number(studio.get('peakRssBytes'), 'peak RSS', integer=True, minimum=1)
    if peak < max(rss) or peak < rss[-1]:
        raise ValueError('peak RSS is below sampled RSS')

    duration = number(journals.get('seconds'), 'journal seconds', minimum=1)
    if journals.get('synthetic', True) is not True or journals.get('projects',8)!=8:
        raise ValueError('invalid journal fixture')
    if 'elapsed_seconds' in journals:
        number(journals['elapsed_seconds'], 'journal elapsed', minimum=duration)
    if duration < expected_seconds:
        raise ValueError('journal duration is too short')
    rounds_j = number(journals.get('rounds'), 'journal rounds', integer=True, minimum=1)
    jsamples = journals.get('samples')
    if not isinstance(jsamples, list) or len(jsamples) < 2 or len(jsamples)!=rounds_j:
        raise ValueError('insufficient journal sample coverage')
    projections, journal_rss, event_times = [], [], []
    last_time=-1
    for sample in jsamples:
        if not isinstance(sample, dict):
            raise TypeError('invalid journal sample')
        now=number(sample.get('seconds'), 'journal sample seconds')
        if now<=last_time or now-last_time>max(60,duration/120) or now>duration+60:
            raise ValueError('invalid journal sample timeline')
        last_time=now
        projection = number(sample.get('projection_seconds'), 'projection seconds')
        if 'running' in sample and sample['running']!=256:
            raise ValueError('journal worker count changed')
        if 'event_projection_seconds' in sample:
            event_times.append(number(sample['event_projection_seconds'],'event projection time'))
        if projection <= 0:
            raise ValueError('invalid projection cadence')
        projections.append(projection)
        journal_rss.append(number(sample.get('peak_rss_native_units'), 'journal RSS', minimum=1))
    if duration-last_time>max(60,duration/120):
        raise ValueError('missing final journal observations')
    if any(b<a for a,b in pairwise(journal_rss)):
        raise ValueError('journal RSS counter regressed')
    active, finished = journals.get('active'), journals.get('finished')
    if not isinstance(active, dict) or not isinstance(finished, dict):
        raise TypeError('missing journal worker transitions')
    for state, expected in ((active, 256), (finished, 0)):
        if number(state.get('workers'), 'journal workers', integer=True) != 256:
            raise ValueError('journal worker count mismatch')
        if number(state.get('running'), 'journal running', integer=True) != expected:
            raise ValueError('journal worker transition mismatch')
        number(state.get('nodes'), 'journal nodes', integer=True, minimum=1)
        number(state.get('edges'), 'journal edges', integer=True)
        number(state.get('projection_seconds'), 'journal projection seconds')
    start_rss, end_rss = journal_rss[0], journal_rss[-1]
    if event_times and len(event_times)!=rounds_j:
        raise ValueError('incomplete event timing coverage')
    extra={'event_p95_seconds':round(p95(event_times),3)} if event_times else {}
    return {'ok': True, 'seconds': int(min(seconds, duration)), 'projects': 8, 'workers': 256,
            'studio': {**timings,'rounds': rounds, 'frames': frames, 'clears': clears, 'faults': faults, 'recoveries': recoveries,
                       'samples': len(samples), 'rss_delta_bytes': rss[-1] - rss[0],
                       'peak_rss_bytes': peak},
            'journals': {**extra,'rounds': rounds_j, 'samples': len(jsamples),
                         'rss_delta_native_units': end_rss - start_rss,
                         'projection_p95_seconds': round(p95(projections), 3)}}


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--studio', required=True, type=Path)
    parser.add_argument('--journals', required=True, type=Path)
    parser.add_argument('--seconds', type=int, default=7200)
    args = parser.parse_args(argv)
    try:
        report = qualify(read_json(args.studio), read_json(args.journals), args.seconds)
    except (ValueError, TypeError) as exc:
        parser.error(str(exc))
    json.dump(report, sys.stdout, separators=(',', ':'))
    sys.stdout.write('\n')


if __name__ == '__main__':
    main()
