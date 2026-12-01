#!/usr/bin/env python3
"""Reconstruct complete dispatch results from saved raw observations."""
import argparse
import hashlib
import json
from pathlib import Path

from compiler_scaling import resources
from http_load import REQUEST, response_ok
from nested_resource_counts import decode as ownership_counts
from nested_resource_timing import LABELS, order
from service_dispatch import PROTOCOL, REFERENCE, memory_summary, summarize
from weak_callback_service import CASES
from weak_callback_timing import ROUNDS, decode_output, select_pilot


def audit(folder, source, arch):
    manifest = json.loads((folder / 'manifest.json').read_text())
    for relative, expected in manifest.items():
        path = folder / relative
        assert path.resolve().is_relative_to(folder.resolve())
        with path.open('rb') as stream:
            assert hashlib.file_digest(stream, 'sha256').hexdigest() == expected, relative
    report = json.loads((folder / 'report.json').read_text())
    assert (report['source'], report['reference'], report['arch']) == (source, REFERENCE, arch)
    assert report['protocol'] == PROTOCOL
    assert not report['failures'], report['failures']
    commands = [json.loads(line) for line in (folder / 'commands.jsonl').read_text().splitlines()]
    for index, row in enumerate(commands):
        assert row['index'] == index
        observed = resources((folder / f'command-{index}.resources').read_text())
        assert all(row[key] == value for key, value in observed.items())
    for role, identity in report['compilers'].items():
        assert manifest[identity['path']] == identity['sha256']
        assert report['compilers'][role.removesuffix('-copy')]['sha256'] == identity['sha256']
    builds = {}
    for row in report['builds']:
        assert manifest[row['path']] == row['sha256']
        builds[row['application'], row['role'], row['observed'], row['level']] = row
        if not row['observed']:
            assert manifest[str(Path(row['path']).with_name('program-copy'))] == row['sha256']

    def command(index):
        row = commands[index]
        assert row['status'] == 0
        return row

    def executable(row, application, label, observed=False, level=2):
        build = builds[application, label.removesuffix('-copy'), observed, level]
        expected = Path(build['path'])
        if label.endswith('-copy'):
            expected = expected.with_name('program-copy')
        assert any(str(value).endswith('/' + str(expected)) for value in row['command'])

    def http(directory, population, label, observed=False, level=2):
        path = folder / directory
        row = json.loads((path / 'command.json').read_text())
        assert row['status'] == 0 and row['responses'] == row['requests'] == population
        executable(row, 'http', label, observed, level)
        assert (path / 'request.bin').read_bytes() == REQUEST
        assert not (path / 'stdout').read_bytes()
        for index in range(population):
            assert response_ok((path / f'response-{index}.bin').read_bytes())
        text = (path / 'stderr').read_text()
        assert text.endswith('stopped\n') or '\nstopped\n' in text
        return row, text

    expected_cases = set()
    decisions = {}
    expected_timings = set()
    for application, cases in [('service', CASES), ('http', [(64, 0), (256, 0)])]:
        for population, mode in cases:
            for role in ('reference', 'candidate'):
                previous = None
                for level in (1, 2):
                    key = f'{application}/{role}/O{level}/{population}-{mode}'
                    expected_cases.add(key)
                    entry = report['cases'][key]
                    if application == 'service':
                        row = command(entry['command'])
                        executable(row, application, role, True, level)
                        decode_output(row['stdout'], population, mode, 1)
                        counts = ownership_counts(row['stderr'])
                    else:
                        _, text = http(entry['directory'], population, role, True, level)
                        line, = [line.removeprefix('FWP_HTTP_TOTAL ') for line in text.splitlines() if line.startswith('FWP_HTTP_TOTAL ')]
                        counts = ownership_counts(line)
                    assert entry['ownership'] == counts
                    if previous is not None:
                        assert previous == counts, 'O1/O2 ownership observations differ'
                    previous = counts
            before = report['cases'][f'{application}/reference/O2/{population}-{mode}']['ownership']
            after = report['cases'][f'{application}/candidate/O2/{population}-{mode}']['ownership']
            assert before['initialLiveBytes'] == after['initialLiveBytes'] == after['finalLiveBytes']
            assert after['peakChargedBytes'] <= before['peakChargedBytes']
            for session in (1, 2):
                key = f'{application}/session-{session}/{population}-{mode}'
                expected_timings.add(key)
                entry = report['timings'][key]
                if application == 'service':
                    for pilot in entry['pilot']:
                        row = command(pilot['command'])
                        executable(row, application, 'reference')
                        assert row['stdout'] == pilot['stdout'] and not row['stderr']
                    assert select_pilot(entry['pilot'], population, mode) == entry['batches']
                else:
                    assert entry['pilot'] == [] and entry['batches'] == 1
                assert len(entry['warmups']) == 8 and len(entry['samples']) == ROUNDS * len(LABELS)
                for rows, first in [(entry['warmups'], -2), (entry['samples'], 0)]:
                    for index, sample in enumerate(rows):
                        relative_round, position = divmod(index, 4)
                        assert (sample['round'], sample['position'], sample['label']) == (relative_round + first, position, order(relative_round)[position])
                        if application == 'service':
                            row = command(sample['command'])
                            executable(row, application, sample['label'])
                            decoded = decode_output(row['stdout'], population, mode, entry['batches'])
                            assert not row['stderr']
                            duration = decoded['serviceNs']
                            assert sample['processNs'] == row['elapsedNs']
                        else:
                            row, text = http(sample['directory'], population, sample['label'])
                            assert 'FWP_HTTP_TOTAL' not in text
                            duration = row['loopNs']
                            assert all(sample[key] == row[key] for key in ('startupNs', 'shutdownNs'))
                        assert sample['durationNs'] == duration and sample['maxRssKiB'] == row['maxRssKiB']
                time = summarize(entry['samples'], .75 if application == 'service' and population == 4096 else 1.02)
                memory = memory_summary(entry['samples'])
                assert entry['summary'] == time and entry['rss'] == memory
                decisions[key] = dict(time=time, memory=memory)
    assert set(report['cases']) == expected_cases and set(report['timings']) == expected_timings
    control, = report['controls']
    row = commands[control['command']]
    assert control['variant'] == 'missing-free'
    assert (row['status'], row['stdout'], row['stderr']) == (79, '', 'service storage not released\n')
    executable(row, 'service', 'missing-free', True)
    return dict(source=source, arch=arch, decisions=decisions,
                accepted=all(item['time']['accepted'] and item['memory']['accepted'] for item in decisions.values()))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--input', type=Path, required=True)
    parser.add_argument('--source', required=True)
    parser.add_argument('--arch', choices=('aarch64', 'x86_64'), required=True)
    args = parser.parse_args()
    result = audit(args.input, args.source, args.arch)
    (args.input / 'audit.json').write_text(json.dumps(result, indent=2) + '\n')
    print(json.dumps(result, indent=2))
    assert result['accepted'], 'Frozen performance acceptance is not met; preserve these observations'


if __name__ == '__main__':
    main()
