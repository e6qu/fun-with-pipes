"""Fixed calibration and per-case qualification; numerical misses stay results."""
import hashlib
import json
from pathlib import Path
import shutil
import tempfile

from charged_memory_records import require_touched, review
from nested_resource_timing import order
from service_memory_binaries import RUN, SOURCE
from weak_callback_timing import CASES, decode_output

MIB = 1024 * 1024
CONTROLS = [('reserve', 32 * MIB, 0), ('touch', 64 * 1024, 0),
            ('touch', 256 * 1024, 0), ('touch', MIB, 0), ('touch', 32 * MIB, 0),
            ('touch', 64 * MIB, 0), ('thread', 32 * MIB, 0), ('fork', 32 * MIB, 0),
            ('exec', 32 * MIB, 0), ('reserve', 32 * MIB, 32 * MIB)]


def control_key(mode, size, precharge):
    return f'{mode}-{size}-{precharge}'


def labels(round_number):
    return ('original', 'copy') if round_number % 2 == 0 else ('copy', 'original')


def audit(folder, source, *, preparation=False):
    report = json.loads((folder / 'report.json').read_text())
    assert report['source'] == source and report['architecture'] in ('aarch64', 'x86_64')
    assert report['binarySource'] == SOURCE and report['originalRun'] == RUN
    assert report['originalArtifact']['workflow_run']['head_sha'] == SOURCE
    assert report['originalArtifact']['workflow_run']['id'] == RUN
    comparison = json.loads((folder / 'original-comparison.json').read_text())
    peers = json.loads((folder / 'original-peers.json').read_text())
    assert comparison['source'] == peers['source'] == SOURCE
    assert comparison['architecture'] == peers['architecture'] == report['architecture']
    assert set(report['binaries']) == set(order(0))
    for label, metadata in report['binaries'].items():
        assert metadata['sha256'] == comparison['binaries'][label.removesuffix('-copy')]['sha256']
    assert set(report['controlBinaries']) == {'original', 'copy'}
    assert report['controlBinaries']['original']['sha256'] == report['controlBinaries']['copy']['sha256']
    assert report['controlBinaries']['original']['path'] != report['controlBinaries']['copy']['path']
    expected = [(control_key(*case), round_number, label) for case in CONTROLS
                for round_number in range(4) for label in labels(round_number)]
    assert [(row['key'], row['round'], row['label']) for row in report['controls']] == expected, 'control schedule mismatch'
    controls = {}
    for row in report['controls']:
        mode, size, precharge = row['mode'], row['bytes'], row['prechargeBytes']
        key = control_key(mode, size, precharge)
        assert key == row['key'] and (mode, size, precharge) in CONTROLS
        assert row['folder'] == f"controls/{key}/{row['round']}-{row['label']}"
        part = folder / row['folder']
        result = review(part, require_settled=not preparation)
        assert result == row['result'], 'control summary mismatch'
        record = json.loads((part / 'observation.json').read_text())
        assert record['prechargeBytes'] == precharge
        check_command(record, row['folder'], report['controlBinaries'][row['label']]['path'], [mode, str(size)])
        assert (part / 'stdout.txt').read_text() == f'control {mode} {size}\n'
        if mode != 'reserve':
            if size >= 32 * MIB:
                require_touched(result, size * (2 if mode == 'fork' else 1))
        else:
            try:
                require_touched(result, 32 * MIB)
            except AssertionError as error:
                assert str(error) == 'touched charge missing'
            else:
                raise AssertionError('missing-touch control accepted')
        controls[(key, row['round'], row['label'])] = result['chargedPeakBytes']
    copy_differences = [abs(controls[(control_key(*case), i, 'copy')] - controls[(control_key(*case), i, 'original')])
                        for case in CONTROLS for i in range(4)]
    errors = {str(size): [controls[(control_key('touch', size, 0), i, label)]
                         - controls[(control_key('reserve', 32 * MIB, 0), i, label)] - size
                         for i in range(4) for label in labels(i)]
              for size in (64 * 1024, 256 * 1024, MIB, 32 * MIB, 64 * MIB)}
    fine = max(map(abs, errors[str(256 * 1024)])) <= 128 * 1024 and max(copy_differences) <= 128 * 1024
    coarse = max(abs(value) for size in (32 * MIB, 64 * MIB) for value in errors[str(size)]) <= MIB and max(copy_differences) <= MIB
    cases = {}
    expected_cases = {f'{n}-{mode}' for n, mode in CASES}
    assert set(report['cases']) <= expected_cases if preparation else set(report['cases']) == expected_cases
    recorded = set()
    for population, mode in CASES:
        key = f'{population}-{mode}'
        if preparation and key not in report['cases']:
            continue
        rows = report['cases'][key]
        schedule = [(i, label) for i in range(4) for label in order(i)]
        assert [(row['round'], row['label']) for row in rows] == (schedule[:len(rows)] if preparation else schedule), 'service schedule mismatch'
        for row in rows:
            assert row['folder'] == f"service/{key}/{row['round']}-{row['label']}"
            part = folder / row['folder']
            recorded.add(part)
            actual = review(part, require_settled=not preparation)
            assert actual == row['result'], 'service summary mismatch'
            record = json.loads((part / 'observation.json').read_text())
            assert record['prechargeBytes'] == 0
            batches = peers['pilots'][key]['batches']
            check_command(record, row['folder'], report['binaries'][row['label']]['path'], list(map(str, (population, mode, batches))))
            decode_output((part / 'stdout.txt').read_text(), population, mode, batches)
        if preparation:
            cases[key] = dict(completed=len(rows), chargedPeaksBytes=[row['result']['chargedPeakBytes'] for row in rows])
            continue
        values = {label: [row['result']['chargedPeakBytes'] for row in rows if row['label'] == label] for label in order(0)}
        differences = [abs(values[role][i] - values[role + '-copy'][i]) for role in ('reference', 'candidate') for i in range(4)]
        ratios = [max(values[role][i], values[role + '-copy'][i]) / min(values[role][i], values[role + '-copy'][i])
                  for role in ('reference', 'candidate') for i in range(4)]
        cases[key] = dict(samplesBytes=values, copyDifferencesBytes=differences, copyRatios=ratios,
                          copyQualified=max(ratios) <= 1.05 and max(differences) <= 128 * 1024,
                          fineQualified=fine and max(ratios) <= 1.05 and max(differences) <= 128 * 1024,
                          candidateOverReference=[values['candidate'][i] / values['reference'][i] for i in range(4)])
    result = dict(fineResolution=fine, coarseResolution=coarse, incrementErrorsBytes=errors,
                  controlCopyDifferencesBytes=copy_differences, cases=cases)
    actual = {path.parent for path in (folder / 'service').glob('*/*/observation.json')}
    if preparation:
        assert source == '75dd4688c6cb7c79f85d9013fc472e7d701c1bff'
        assert recorded <= actual and len(actual - recorded) == 1
        part, = actual - recorded
        rejected = review(part, require_release=False, require_settled=False)
        assert rejected['finalStat']['anon'] > 0, 'expected unsettled anonymous counter'
        try:
            review(part, require_settled=False)
        except AssertionError as error:
            assert str(error) == 'anonymous storage did not release'
        else:
            raise AssertionError('preparation failure disappeared')
        population, mode = map(int, part.parent.name.split('-'))
        round_number, label = part.name.split('-', 1)
        if part.parent.name in report['cases']:
            rows = report['cases'][part.parent.name]
        else:
            # The collector saves after each accepted row; the first rejected
            # service execution precedes any saved service-case entry.
            assert not report['cases'] and (population, mode) == CASES[0]
            rows = []
        assert (int(round_number), label) == [(i, name) for i in range(4) for name in order(i)][len(rows)]
        batches = peers['pilots'][part.parent.name]['batches']
        record = json.loads((part / 'observation.json').read_text())
        check_command(record, str(part.relative_to(folder)), report['binaries'][label]['path'], list(map(str, (population, mode, batches))))
        decode_output((part / 'stdout.txt').read_text(), population, mode, batches)
        result['incompleteService'] = dict(folder=str(part.relative_to(folder)), result=rejected)
    else:
        assert actual == recorded, 'unreported service execution'
    return result


def check_command(record, folder, binary, arguments):
    command = list(record['command'])
    assert command[4].endswith('/' + folder + '/rss.txt')
    command[4] = None
    assert command == ['/usr/bin/time', '-f', '%M', '-o', None, binary, *arguments], 'command mismatch'


def altered_controls(folder):
    report = json.loads((folder / 'report.json').read_text())
    row = next(row for row in report['controls'] if row['mode'] == 'touch' and row['bytes'] == 32 * MIB)
    rejected = {}
    for mutation in ('peak', 'membership', 'limit-event', 'release', 'cleanup'):
        with tempfile.TemporaryDirectory() as temporary:
            part = Path(temporary) / 'case'
            shutil.copytree(folder / row['folder'], part)
            path = part / 'observation.json'
            record = json.loads(path.read_text())
            if mutation in ('peak', 'limit-event', 'release'):
                name = {'peak': 'memory.peak', 'limit-event': 'memory.events', 'release': 'memory.stat'}[mutation]
                terminal = 'settled' if mutation == 'release' and 'settled' in record['snapshots'] else 'final'
                meta = record['snapshots'][terminal][name]
                data_path = part / meta['file']
                data = data_path.read_text()
                if mutation == 'peak':
                    data = '0\n'
                else:
                    key = 'oom' if mutation == 'limit-event' else 'anon'
                    data = '\n'.join(key + ' 1' if line.startswith(key + ' ') else line for line in data.splitlines()) + '\n'
                data_path.write_text(data)
                meta.update(bytes=len(data.encode()), sha256=hashlib.sha256(data.encode()).hexdigest())
            elif mutation == 'membership':
                (part / 'membership.txt').write_text('0::/\n')
            else:
                record['emptyAfterCleanup'] = False
            path.write_text(json.dumps(record))
            try:
                review(part)
            except AssertionError as error:
                rejected[mutation] = str(error)
            else:
                raise AssertionError('altered record accepted: ' + mutation)
    assert len(rejected) == 5 and all(rejected.values())
    return rejected
