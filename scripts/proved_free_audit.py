#!/usr/bin/env python3
"""Reconstruct native final-free evidence from commands, bytes and complete samples."""
import argparse
import base64
import hashlib
import json
from pathlib import Path
import re

from child_cleanup_free import COUNTS as CHILD_COUNTS, EXTENSION, REFERENCE as CHILD_REFERENCE, transform as child_transform
from http_load import REQUEST, response_ok
from http_ownership_observer import http_observer
from nested_resource_counts import decode as ownership_counts, instrument as ownership
from nested_resource_timing import LABELS, order
from proved_last_owner_free import REFERENCE, compare_counts, decode, instrument, summarize, transform
from weak_callback_service import CASES
from weak_callback_source import boundary
from weak_callback_timing import decode_output, select_pilot

RESPONSE = re.compile(r'^http-[^/]+/response-[0-9]+\.bin$')


def digest(path):
    with path.open('rb') as stream:
        return hashlib.file_digest(stream, 'sha256').hexdigest()


def assembly_functions(text, arch):
    """Require target disassembly, without requiring an inlinable helper symbol."""
    target = {'aarch64': 'elf64-littleaarch64', 'x86_64': 'elf64-x86-64'}[arch]
    assert 'file format ' + target in text
    assert 'Disassembly of section .text:' in text
    functions = re.findall(r'^[0-9a-f]+ <([^>]+)>:$', text, re.M)
    assert any(re.fullmatch(r'fwp_drop[0-9]+(?:\..*)?', name) for name in functions)
    return functions


def free_without_division(text, arch):
    """Check the ordinary physical-free implementation, not observer assembly."""
    assembly_functions(text, arch)
    body = re.search(r'^[0-9a-f]+ <fwp_mem_free(?:\.[^>]*)?>:\n(.*?)(?=^[0-9a-f]+ <|\Z)', text, re.M | re.S)
    assert body, 'missing ordinary physical-free disassembly'
    assert not re.search(r'\t(?:i?div[bwlq]?|[us]div)\s', body[1]), 'small free still divides'


def pack_responses(root, manifest):
    """Lossless response deduplication; the original manifest supplies every path."""
    bodies = {}
    for path, checksum in manifest.items():
        if RESPONSE.fullmatch(path):
            wire = (root / path).read_bytes()
            assert hashlib.sha256(wire).hexdigest() == checksum
            bodies[checksum] = base64.b64encode(wire).decode('ascii')
    assert bodies
    (root / 'packed-responses.json').write_text(json.dumps(bodies, indent=2) + '\n')
    for path in manifest:
        if RESPONSE.fullmatch(path):
            (root / path).unlink()


def response_bodies(root, manifest):
    encoded = json.loads((root / 'packed-responses.json').read_text())
    assert set(encoded) == {checksum for path, checksum in manifest.items() if RESPONSE.fullmatch(path)}
    bodies = {checksum: base64.b64decode(value, validate=True) for checksum, value in encoded.items()}
    assert all(hashlib.sha256(wire).hexdigest() == checksum for checksum, wire in bodies.items())
    return bodies


def pack_sources(root, manifest):
    """Store identical emitted C once, preserving original paths in the manifest."""
    directory = root / 'packed-c'
    directory.mkdir()
    for path, checksum in manifest.items():
        if path.endswith('.c'):
            original = root / path
            assert digest(original) == checksum
            destination = directory / (checksum + '.c')
            if destination.exists():
                original.unlink()
            else:
                original.rename(destination)
    bodies = {path.stem: path.read_bytes() for path in directory.iterdir()}
    base_hash = max(bodies, key=lambda checksum: (len(bodies[checksum]), checksum))
    base = bodies[base_hash]
    deltas = {}
    for checksum, body in bodies.items():
        if checksum == base_hash:
            continue
        common = min(len(base), len(body))
        prefix = next((i for i, (a, b) in enumerate(zip(base, body)) if a != b), common)
        tail = common - prefix
        suffix = next((i for i in range(tail) if base[-i - 1] != body[-i - 1]), tail)
        delta = dict(prefix=prefix, suffix=suffix,
                     middle=base64.b64encode(body[prefix:len(body) - suffix]).decode('ascii'))
        if len(json.dumps(delta)) + len(checksum) + 128 < len(body):
            deltas[checksum] = delta
            (directory / (checksum + '.c')).unlink()
    if deltas:
        (root / 'packed-c.json').write_text(json.dumps(
            dict(version=1, base=base_hash, deltas=deltas), indent=2) + '\n')


def source_bodies(root, manifest):
    expected = {checksum for path, checksum in manifest.items() if path.endswith('.c')}
    directory = root / 'packed-c'
    index = root / 'packed-c.json'
    packed = json.loads(index.read_text()) if index.exists() else None
    deltas = {}
    if packed is not None:
        assert set(packed) == {'version', 'base', 'deltas'} and packed['version'] == 1
        deltas = packed['deltas']
        assert packed['base'] in expected and packed['base'] not in deltas
        assert set(deltas) <= expected
    raw = expected - deltas.keys()
    assert {path.name for path in directory.iterdir()} == {checksum + '.c' for checksum in raw}
    bodies = {checksum: (directory / (checksum + '.c')).read_bytes() for checksum in raw}
    if packed is not None:
        base = bodies[packed['base']]
        for checksum, delta in deltas.items():
            assert set(delta) == {'prefix', 'suffix', 'middle'}
            prefix, suffix = delta['prefix'], delta['suffix']
            assert type(prefix) is int and type(suffix) is int
            assert prefix >= 0 and suffix >= 0 and prefix + suffix <= len(base)
            middle = base64.b64decode(delta['middle'], validate=True)
            bodies[checksum] = base[:prefix] + middle + base[len(base) - suffix:]
    assert all(hashlib.sha256(body).hexdigest() == checksum for checksum, body in bodies.items())
    return bodies


def audit(root, source, arch, *, native=True):
    report = json.loads((root / 'report.json').read_text())
    extension = report.get('extension')
    assert extension in (None, EXTENSION)
    extended = extension == EXTENSION
    assert (report['source'], report['reference'], report['arch']) == (source, CHILD_REFERENCE if extended else REFERENCE, arch)
    assert not report['failures'], report['failures']
    repair = report.get('repair')
    assert repair in (None, 'reciprocal-small-free'), repair
    assert not (extended and repair)
    manifest = json.loads((root / 'manifest.json').read_text())
    packed = response_bodies(root, manifest) if not native else {}
    sources = source_bodies(root, manifest) if not native else {}

    def artifact_bytes(path):
        if not native and RESPONSE.fullmatch(path):
            return packed[manifest[path]]
        if not native and path.endswith('.c'):
            return sources[manifest[path]]
        return (root / path).read_bytes()

    omitted = {row['path'] for row in report['compilers'].values()}
    for row in report['builds']:
        omitted.add(row['path'])
        if not row['observed']:
            omitted.add(row['path'] + '-copy')
    omitted.update(path for path in manifest if path.endswith('.o'))
    if not native:
        receipt = json.loads((root / 'native-audit.json').read_text())
        assert (receipt['source'], receipt['arch']) == (source, arch)
        assert receipt['manifestSha256'] == digest(root / 'manifest.json')
        assert receipt['omittedNative'] == {path: manifest[path] for path in sorted(omitted)}
        assert re.fullmatch('sha256:[0-9a-f]{64}', receipt['originalArtifactDigest'])
    for path, checksum in manifest.items():
        assert not Path(path).is_absolute() and '..' not in Path(path).parts
        if native or path not in omitted:
            if not native and RESPONSE.fullmatch(path):
                assert checksum in packed
            elif not native and path.endswith('.c'):
                assert checksum in sources
            else:
                assert digest(root / path) == checksum, path
    assert {'report.json', 'commands.jsonl'} <= manifest.keys()
    commands = [json.loads(line) for line in (root / 'commands.jsonl').read_text().splitlines()]
    failures = {control['command'] for control in report['controls'] if control['variant'] == 'missing-free'}
    for index, command in enumerate(commands):
        assert command['index'] == index
        assert command['status'] == (79 if index in failures else 0)
    assert set(report['compilers']) == set(LABELS)
    for label, compiler in report['compilers'].items():
        assert manifest[compiler['path']] == compiler['sha256']
        assert compiler['sha256'] == report['compilers'][label.removesuffix('-copy')]['sha256']
    summary = dict(source=source, arch=arch, counts={}, http={}, text={}, stack={}, timings={}, compiler={}, regressions=[], unresolved=[])
    assert len(report['cases']) == 40 and len(report['timings']) == 20 and len(report['compilerCosts']) == 4
    assert len(report['builds']) == (15 if repair else 14) and len(report['controls']) == 2
    binaries = {row['path']: row for row in report['builds']}
    for row in binaries.values():
        binary = root / row['path']
        assert manifest[row['path']] == row['sha256']
        if native:
            with binary.open('rb') as stream:
                header = stream.read(20)
            assert header[:6] == b'\x7fELF\x02\x01' and int.from_bytes(header[18:20], 'little') == {'aarch64': 183, 'x86_64': 62}[arch]
        for index in row['commands']:
            command = commands[index]
            assert command['status'] == 0 and not command['stdout'] and not command['stderr']
            assert '-fno-lto' in command['command']
        if not row['observed']:
            assert manifest[row['path'] + '-copy'] == row['sha256']
            size = commands[row['sizeCommand']]
            assert size['command'][:1] == ['size']
            assert int(size['stdout'].splitlines()[1].split()[0]) == row['textBytes']
            if row['role'] != 'unrepaired':
                assembly = commands[row['assemblyCommand']]
                assert assembly['command'][:3] == ['objdump', '-d', '-l'] and assembly['status'] == 0
                # GCC may inline or fold the checked helper.
                assembly_functions(assembly['stdout'], arch)
                if repair and row['application'] == 'service' and row['role'] == 'candidate':
                    free_without_division(assembly['stdout'], arch)
            else:
                assert repair and 'assemblyCommand' not in row

    def http(directory, requests, timed=False):
        folder = root / directory
        command = json.loads((folder / 'command.json').read_text())
        assert command['status'] == 0 and command['requests'] == command['responses'] == requests
        assert (folder / 'request.bin').read_bytes() == REQUEST
        assert not (folder / 'stdout').read_bytes()
        for index in range(requests):
            assert response_ok(artifact_bytes(directory + f'/response-{index}.bin'))
        text = (folder / 'stderr').read_text()
        assert 'stopped\n' in text
        if timed:
            assert 'FWP_HTTP_TOTAL ' not in text and 'FWP_PROVED_FREE ' not in text
            assert all(type(command[key]) is int and command[key] > 0 for key in ('startupNs', 'loopNs', 'shutdownNs', 'maxRssKiB'))
        return command, text

    def warmups(rows):
        assert len(rows) == 8
        for index, row in enumerate(rows):
            round_number, position = divmod(index, 4)
            assert (row['round'], row['position'], row['label']) == (round_number - 2, position, order(round_number)[position])

    for application in ('service', 'http'):
        reference = artifact_bytes(f'{application}-reference.c').decode()
        candidate = artifact_bytes(f'{application}-candidate.c').decode()
        expected, rows = (child_transform(reference) if extended else
                          transform(reference, reciprocal_free=bool(repair)))
        assert candidate == expected and rows == report['selected'][application]
        for build in report['builds']:
            if build['application'] != application:
                continue
            role = build['role']
            original = reference if role == 'reference' else candidate
            if role == 'unrepaired':
                assert repair and application == 'service' and not build['observed']
                original, _ = transform(reference)
            expected_source = boundary(original) if application == 'service' else original
            if build['observed']:
                expected_source = ownership(expected_source) if application == 'service' else http_observer(expected_source)
                expected_source = instrument(expected_source, application, rows, role != 'reference', existing_last=extended)
                if role in ('missing-free', 'extra-lookup'):
                    marker = 'static void fwp_rc_free_last(V v) {'
                    expected_source = expected_source.replace(marker, marker + (' return;' if role == 'missing-free' else ' (void)fwp_rc_slot(v);'))
            folder = (root / build['path']).parent
            source_path = str((folder / ('factory.c' if application == 'service' else 'main.c')).relative_to(root))
            assert artifact_bytes(source_path).decode() == expected_source
            compile_command = commands[build['commands'][0]]['command']
            for flag in ('-O' + str(build['level']), '-march=' + report['settings']['c_arch'], '-fno-lto', '-ffp-contract=off', '-fstack-usage'):
                assert flag in compile_command, (flag, compile_command)
            if application == 'service':
                assert '-DSERVICE_DIAGNOSTIC=' + str(int(build['observed'])) in compile_command
        for role in ('reference', 'candidate'):
            for level in (1, 2):
                for population, mode in (CASES if application == 'service' else ((64, 0), (256, 0))):
                    key = f'{application}/{role}/O{level}/{population}-{mode}'
                    entry = report['cases'][key]
                    if application == 'service':
                        command = commands[entry['command']]
                        assert command['status'] == 0
                        assert command['command'][-3:] == [str(population), str(mode), '1']
                        decode_output(command['stdout'], population, mode, 1)
                        text = command['stderr']
                        owner = ownership_counts(text.splitlines()[0])
                    else:
                        _, text = http(entry['directory'], population)
                        line, = [line.removeprefix('FWP_HTTP_TOTAL ') for line in text.splitlines() if line.startswith('FWP_HTTP_TOTAL ')]
                        owner = ownership_counts(line)
                    assert entry['ownership'] == owner
                    assert entry['counts'] == decode(text, rows, role == 'candidate', existing_last=extended)
        if application == 'service':
            for population, mode in CASES:
                comparisons = []
                for level in (1, 2):
                    entries = [report['cases'][f'service/{role}/O{level}/{population}-{mode}'] for role in ('reference', 'candidate')]
                    comparisons.append(compare_counts(*entries, existing_last=extended))
                assert comparisons[0] == comparisons[1]
                if extended:
                    assert comparisons[0]['savedLookups'] == CHILD_COUNTS[f'{population}-{mode}']
                summary['counts'][f'{population}-{mode}'] = comparisons[0]
        else:
            for level in (1, 2):
                slopes = {}
                for role in ('reference', 'candidate'):
                    low, high = [report['cases'][f'http/{role}/O{level}/{population}-0'] for population in (64, 256)]
                    slopes[role] = dict(ownership={key: high['ownership'][key] - low['ownership'][key] for key in low['ownership']},
                                        counts={key: high['counts'][key] - low['counts'][key] for key in ('slots', 'last', 'fast')},
                                        typed=[b - a for a, b in zip(low['counts']['typed'], high['counts']['typed'])])
                before, after = slopes['reference'], slopes['candidate']
                for key in ('requests', 'requestedBytes'):
                    assert before['ownership'][key] == after['ownership'][key], (key, slopes)
                assert before['typed'] == after['typed'], slopes
                saved = sum(before['typed'])
                difference = before['counts']['slots'] - after['counts']['slots'] - saved
                assert before['counts']['last'] - after['counts']['last'] == saved
                assert after['counts']['fast'] - before['counts']['fast'] == saved
                if extended:
                    assert saved == 192 * 120, 'HTTP selected recheck slope changed'
                else:
                    assert before['counts']['fast'] == 0
                summary['http'][f'O{level}'] = dict(requestDelta=192, slopes=slopes,
                    lookupDeltaBeyondRemovedRechecks=difference,
                    ownershipDifferences={key: after['ownership'][key] - before['ownership'][key] for key in before['ownership']})
                if difference:
                    summary['unresolved'].append(f'HTTP O{level}: scheduling-dependent lookup delta {difference}')
        plain = {row['role']: row for row in report['builds'] if row['application'] == application and not row['observed'] and row['role'] != 'unrepaired'}
        before, after = [plain[role]['textBytes'] for role in ('reference', 'candidate')]
        summary['text'][application] = dict(reference=before, candidate=after, limit=before + max(256, before * .01))
        assert after <= before + max(256, before * .01)
        stacks = {}
        for role, build in plain.items():
            frames = {}
            for path in (root / build['path']).parent.glob('*.su'):
                for line in path.read_text().splitlines():
                    fields = line.split('\t')
                    name = fields[0].rsplit(':', 1)[-1]
                    if re.fullmatch(r'fwp_drop\d+(?:\..*)?', name):
                        name = name.split('.')[0]
                        frames[name] = max(frames.get(name, 0), int(fields[1]))
            assert frames, (application, role)
            stacks[role] = frames
        summary['stack'][application] = stacks
        for name, frame in stacks['candidate'].items():
            if name not in stacks['reference']:
                summary['unresolved'].append(f'{application}: new emitted destructor frame {name}={frame} requires alias inspection')
            elif frame > stacks['reference'][name]:
                summary['regressions'].append(f'stack/{application}/{name}')
    for control in report['controls']:
        command = commands[control['command']]
        if control['variant'] == 'missing-free':
            assert command['status'] == 79 and command['stderr'] == 'service storage not released\n' and not command['stdout']
        else:
            assert control['variant'] == 'extra-lookup' and command['status'] == 0
            row = decode(command['stderr'], report['selected']['service'], True, existing_last=extended)
            baseline = report['cases']['service/candidate/O2/64-0']['counts']
            assert row == baseline | {'slots': baseline['slots'] + baseline['fast']}
    for key, timing in report['timings'].items():
        application, _, case = key.split('/')
        population, mode = map(int, case.split('-'))
        if application == 'service':
            assert timing['batches'] == select_pilot(timing['pilot'], population, mode)
            for pilot in timing['pilot']:
                assert pilot['stdout'] == commands[pilot['command']]['stdout']
                command = commands[pilot['command']]
                reference_build, = [row for row in report['builds'] if row['application'] == 'service' and row['role'] == 'reference' and not row['observed']]
                assert command['command'][3].endswith('/' + reference_build['path'])
                assert command['command'][-3:] == list(map(str, (population, mode, pilot['batches'])))
                assert not command['stderr']
        else:
            assert timing['batches'] == 1 and not timing['pilot']
        warmups(timing['warmups'])
        for sample in timing['warmups'] + timing['samples']:
            role = sample['label'].removesuffix('-copy')
            build, = [row for row in report['builds'] if row['application'] == application and row['role'] == role and not row['observed']]
            expected_path = build['path'] + ('-copy' if sample['label'].endswith('-copy') else '')
            if application == 'service':
                command = commands[sample['command']]
                assert command['command'][3].endswith('/' + expected_path)
                assert command['status'] == 0 and not command['stderr']
                decoded = decode_output(command['stdout'], population, mode, timing['batches'])
                assert sample['durationNs'] == decoded['serviceNs']
                assert sample['processNs'] == command['elapsedNs'] and sample['maxRssKiB'] == command['maxRssKiB']
                assert command['command'][:3] == ['taskset', '-c', str(report['serviceCpu'])]
            else:
                command, _ = http(sample['directory'], population, timed=True)
                assert command['command'][0].endswith('/' + expected_path)
                assert sample['durationNs'] == command['loopNs'] and sample['maxRssKiB'] == command['maxRssKiB']
                assert sample['startupNs'] == command['startupNs'] and sample['shutdownNs'] == command['shutdownNs']
        result = summarize(timing['samples'], 'durationNs')
        assert result == timing['summary']
        summary['timings'][key] = result
        if result['regression']:
            summary['regressions'].append(key)
        if not result['qualified']:
            summary['unresolved'].append(key)
    for key, costs in report['compilerCosts'].items():
        warmups(costs['warmups'])
        for sample in costs['warmups'] + costs['samples']:
            command = commands[sample['command']]
            assert command['status'] == 0 and not command['stdout'] and not command['stderr']
            assert sample['durationNs'] == command['elapsedNs'] and sample['maxRssKiB'] == command['maxRssKiB']
            assert '--emit-c' in command['command']
            assert command['command'][0].endswith('/' + report['compilers'][sample['label']]['path'])
        result = {name: summarize(costs['samples'], metric, compiler=True)
                  for name, metric in (('time', 'durationNs'), ('rss', 'maxRssKiB'))}
        assert all(result[name] == costs[name] for name in result)
        summary['compiler'][key] = result
        for name, finding in result.items():
            if finding['regression']:
                summary['regressions'].append(f'compiler/{key}/{name}')
            if not finding['qualified']:
                summary['unresolved'].append(f'compiler/{key}/{name}')
    if repair:
        assert set(report['repairTimings']) == {'session-1', 'session-2'}
        summary['repairTimings'] = {}
        for key, timing in report['repairTimings'].items():
            assert (timing['population'], timing['mode'], timing['batches']) == (64, 2, 4096)
            warmups(timing['warmups'])
            for sample in timing['warmups'] + timing['samples']:
                role = 'unrepaired' if sample['label'].startswith('reference') else 'candidate'
                build, = [row for row in report['builds'] if row['application'] == 'service' and row['role'] == role and not row['observed']]
                expected_path = build['path'] + ('-copy' if sample['label'].endswith('-copy') else '')
                command = commands[sample['command']]
                assert command['command'][:3] == ['taskset', '-c', str(report['serviceCpu'])]
                assert command['command'][3].endswith('/' + expected_path)
                assert command['command'][-3:] == ['64', '2', '4096']
                assert command['status'] == 0 and not command['stderr']
                decoded = decode_output(command['stdout'], 64, 2, 4096)
                assert sample['durationNs'] == decoded['serviceNs']
                assert sample['processNs'] == command['elapsedNs'] and sample['maxRssKiB'] == command['maxRssKiB']
            result = summarize(timing['samples'], 'durationNs')
            assert result == timing['summary']
            summary['repairTimings'][key] = result
            limit = .99 if arch == 'x86_64' else 1.02
            if not result['qualified']:
                summary['unresolved'].append('repair/' + key)
            elif result['candidateOverReference'] > limit:
                summary['regressions'].append('repair/' + key)
    else:
        assert 'repairTimings' not in report
    return summary


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--input', type=Path, required=True)
    parser.add_argument('--source', required=True)
    parser.add_argument('--arch', required=True)
    args = parser.parse_args()
    result = audit(args.input, args.source, args.arch)
    (args.input / 'audit.json').write_text(json.dumps(result, indent=2) + '\n')
    print(json.dumps(result, indent=2))
    assert not result['regressions'], result['regressions']
    assert not any(key.startswith('repair/') for key in result['unresolved']), result['unresolved']


if __name__ == '__main__':
    main()
