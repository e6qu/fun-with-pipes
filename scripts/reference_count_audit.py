"""Reconstruct lookup observations from checked output, source and native identities."""
import hashlib
import json
from pathlib import Path

from http_load import REQUEST, response_ok
from http_ownership_observer import http_observer
from nested_resource_counts import decode as ownership_counts, instrument as ownership
from reference_count_lookups import (CHILD_CLEANUP_BASELINE, CONTROL, PROFILE_SOURCE,
                                     child_cleanup_candidates, decode, instrument, select,
                                     summarize, verify_control)
import runtime_helper_lookups as helpers
import lookup_callers as callers
from weak_callback_service import CASES, replace_once, unique_fields
from weak_callback_source import boundary
from weak_callback_timing import decode_output

TEXT_SUFFIXES = {'.json', '.jsonl', '.c', '.h', '.txt', '.su', '.bin'}


def check_generated_source(folder, row, helper_census=False, caller_census=False):
    """Reconstruct the exact source, including the deliberate fault controls."""
    app, variant = row['application'], row['variant']
    original = (folder / (app + '-original.c')).read_text()
    expected = boundary(original) if app == 'service' else original
    if variant != 'ordinary':
        expected = ownership(expected) if app == 'service' else http_observer(original)
        observer = variant if variant in ('extra-lookup', 'missing-event') else 'observed'
        expected, _ = instrument(expected, app, observer)
        if variant in ('known-count', 'missing-event'):
            marker = '    V argument = fwp_rc_fresh(fwp_tuple2((V)population, (V)mode));'
            expected = replace_once(expected, marker, CONTROL + marker)
        elif variant == 'missing-release':
            expected = replace_once(expected, '    fwp_rc_free_obj(output);', '')
        if helper_census:
            expected = helpers.instrument(expected, app, variant)
        if caller_census and variant in ('observed', *callers.VARIANTS):
            expected = callers.instrument(expected, app, variant)
    binary = folder / row['path']
    source = binary.parent / 'factory.c' if app == 'service' else binary.with_suffix('.c')
    assert source.read_text() == expected, 'generated census source changed: ' + row['path']


def check_build_commands(commands, row, arch):
    """Check the declared level against actual compile/link argv, including no LTO."""
    command = commands[row['command']]['command']
    binary = Path(command[-1])
    level = row['level']
    c_arch = {'aarch64': 'armv8-a', 'x86_64': 'x86-64'}[arch]
    if row['application'] == 'http':
        assert command == ['gcc', '-std=gnu11', '-O' + str(level), '-g', '-fno-lto',
            '-ffp-contract=off', '-march=' + c_arch, '-w', str(binary.with_suffix('.c')),
            '-lm', '-lpthread', '-ldl', '-lssl', '-lcrypto', '-o', str(binary)], 'HTTP build flags changed'
        return
    assert row['application'] == 'service'
    part = binary.parent
    flags = ['gcc', '-std=gnu11', '-O' + str(level), '-fno-lto', '-ffp-contract=off',
             '-march=' + c_arch, '-DSERVICE_FWP=1', '-fstack-usage',
             '-DSERVICE_DIAGNOSTIC=' + str(int(row['variant'] != 'ordinary')), '-g']
    for name, warnings in (('factory', ['-w']), ('caller', ['-Wall', '-Wextra', '-Werror'])):
        source = str(part / (name + '.c'))
        compiled, = [item['command'] for item in commands if '-c' in item['command'] and source in item['command']]
        assert compiled == [*flags, *warnings, '-c', source, '-o', str(part / (name + '.o'))], 'service build flags changed'
    assert command == ['gcc', '-fno-lto', str(part / 'factory.o'), str(part / 'caller.o'),
        str(part.parent / 'clock.o'), '-lm', '-lpthread', '-ldl', '-o', str(binary)], 'service link flags changed'


def text_names(manifest):
    return {name for name in manifest if Path(name).suffix in TEXT_SUFFIXES
            or Path(name).name in ('stdout', 'stderr')}


def export_text(folder, source, arch):
    """Verify native evidence before removing images from the temporary export."""
    result = audit(folder, source, arch)
    manifest = json.loads((folder / 'manifest.json').read_text())
    for name in set(manifest) - text_names(manifest):
        (folder / name).unlink()
    commands = read_commands(folder)
    assemblies = {manifest[app + '-ordinary.asm.txt']: app + '-ordinary.asm.txt'
                  for app in ('service', 'http')}
    seen = set()
    for row in commands:
        if row['command'][0] == 'objdump':
            name = assemblies[hashlib.sha256(row['stdout'].encode()).hexdigest()]
            assert name not in seen
            seen.add(name)
            row['stdout'] = {'file': name}
    assert seen == set(assemblies.values())
    (folder / 'commands-compact.jsonl').write_text(''.join(json.dumps(row) + '\n' for row in commands))
    (folder / 'commands.jsonl').unlink()
    assert audit_text(folder, source, arch) == result
    return result


def read_commands(folder):
    path = folder / 'commands.jsonl'
    if not path.exists():
        path = folder / 'commands-compact.jsonl'
    rows = [json.loads(line, object_pairs_hook=unique_fields) for line in path.read_text().splitlines()]
    for row in rows:
        if isinstance(row['stdout'], dict):
            assert path.name == 'commands-compact.jsonl' and row['command'][:3] == ['objdump', '-d', '-l']
            assert set(row['stdout']) == {'file'}
            name = row['stdout']['file']
            assert name in ('service-ordinary.asm.txt', 'http-ordinary.asm.txt')
            row['stdout'] = (folder / name).read_text()
        assert isinstance(row['stdout'], str)
    return rows


def audit_text(folder, source, arch):
    manifest = json.loads((folder / 'manifest.json').read_text())
    expected = text_names(manifest) - {'commands.jsonl'} | {'commands-compact.jsonl'}
    actual = {str(path.relative_to(folder)) for path in folder.rglob('*') if path.is_file()}
    assert actual == expected | {'manifest.json'}, 'missing or extra census text'
    for name in expected:
        if name == 'commands-compact.jsonl':
            continue
        path = folder / name
        assert path.resolve().is_relative_to(folder.resolve())
        with path.open('rb') as stream:
            assert hashlib.file_digest(stream, 'sha256').hexdigest() == manifest[name], name
    original = hashlib.sha256()
    for row in read_commands(folder):
        original.update((json.dumps(row) + '\n').encode())
    assert original.hexdigest() == manifest['commands.jsonl'], 'original command log does not reconstruct'
    return audit_records(folder, source, arch)


def review(root, source):
    folder = root / 'reference-count-lookups'
    report = json.loads((folder / 'report.json').read_text())
    actual = audit_text(folder, source, report['arch'])
    receipt = json.loads((root / 'native-audit.json').read_text())
    assert receipt['source'] == source and receipt['architecture'] == report['arch']
    assert receipt['result'] == actual
    return dict(source=source, arch=report['arch'], verification=actual, nativeAuditReceipt=receipt)


def audit(folder, source, arch):
    manifest = json.loads((folder / 'manifest.json').read_text())
    actual = {str(path.relative_to(folder)) for path in folder.rglob('*')
              if path.is_file() and path.name != 'manifest.json'}
    assert actual == set(manifest)
    for name, digest in manifest.items():
        path = folder / name
        assert path.resolve().is_relative_to(folder.resolve())
        with path.open('rb') as stream:
            assert hashlib.file_digest(stream, 'sha256').hexdigest() == digest, name
    report = json.loads((folder / 'report.json').read_text())
    for row in report['builds']:
        with (folder / row['path']).open('rb') as stream:
            header = stream.read(20)
        assert header[:6] == b'\x7fELF\x02\x01'
        assert int.from_bytes(header[18:20], 'little') == {'aarch64': 183, 'x86_64': 62}[arch]
    return audit_records(folder, source, arch)


def audit_records(folder, source, arch):
    manifest = json.loads((folder / 'manifest.json').read_text())
    report = json.loads((folder / 'report.json').read_text())
    assert report['source'] == source and report['arch'] == arch and not report['failures']
    assert report['profileSource'] in (PROFILE_SOURCE, CHILD_CLEANUP_BASELINE, helpers.BASELINE, callers.BASELINE)
    helper_census = report['profileSource'] == helpers.BASELINE
    caller_census = report['profileSource'] == callers.BASELINE
    assert report['settings'].get('baseline', PROFILE_SOURCE) == report['profileSource']
    assert report['settings']['c_arch'] == {'aarch64': 'armv8-a', 'x86_64': 'x86-64'}[arch]
    assert report['settings']['source'] == source and report['settings']['arch'] == arch
    assert report['settings']['cc'] == 'gcc' and report['ccVersion'].splitlines()[0].endswith('13.3.0')
    commands = read_commands(folder)
    assert all(row['index'] == index for index, row in enumerate(commands))
    controls = {row['variant']: row for row in report['controls']}
    expected_controls = {'extra-lookup', 'known-count', 'missing-event', 'missing-release'}
    if helper_census:
        expected_controls.update(helpers.VARIANTS)
    if caller_census:
        expected_controls.update(callers.VARIANTS)
    assert len(report['controls']) == len(expected_controls) and set(controls) == expected_controls
    allowed_failures = {controls['missing-event']['command']: 81, controls['missing-release']['command']: 79}
    if helper_census:
        allowed_failures.update({controls[key]['command']: 82 for key in helpers.VARIANTS[1:]})
    if caller_census:
        allowed_failures.update({controls[key]['command']: 83 for key in callers.VARIANTS[1:]})
    assert all(row['status'] == allowed_failures.get(row['index'], 0) for row in commands)
    expected_builds = {(app, variant, level) for app in ('service', 'http')
                       for variant, level in (('ordinary', 2), ('observed', 1), ('observed', 2))}
    expected_builds |= {('service', variant, 2) for variant in controls}
    assert len(report['builds']) == len(expected_builds)
    assert {(row['application'], row['variant'], row['level']) for row in report['builds']} == expected_builds
    builds = {}
    for row in report['builds']:
        check_generated_source(folder, row, helper_census, caller_census)
        check_build_commands(commands, row, arch)
        assert manifest[row['path']] == row['sha256']
        linked = commands[row['command']]
        assert linked['status'] == 0 and linked['stdout'] == linked['stderr'] == ''
        assert Path(linked['command'][-1]).name == Path(row['path']).name
        builds[(row['application'], row['variant'], row['level'])] = row
    expected_cases = {f'{app}/{variant}/O{level}/{population}-{mode}'
                      for app in ('service', 'http')
                      for variant, level in (('ordinary', 2), ('observed', 1), ('observed', 2))
                      for population, mode in (CASES if app == 'service' else ((64, 0), (256, 0)))}
    assert set(report['cases']) == expected_cases
    assert set(report['selected']) == {'service', 'http'}
    for app in ('service', 'http'):
        assert select((folder / (app + '-original.c')).read_text()) == report['selected'][app]
        assert (folder / (app + '-ordinary.asm.txt')).stat().st_size > 0
    if caller_census:
        assert set(report['callers']) == {'service', 'http'}
        for app in ('service', 'http'):
            assert callers.inventory((folder / (app + '-original.c')).read_text(), app) == report['callers'][app]
    result = {}
    for key, row in report['cases'].items():
        app, variant, level, case = key.split('/')
        population, mode = map(int, case.split('-'))
        selected = report['selected'][app]
        binary = builds[(app, variant, int(level[1:]))]['path']
        if app == 'service':
            command = commands[row['command']]
            assert command['command'][-3:] == list(map(str, (population, mode, 1)))
            assert Path(command['command'][0]).parts[-2:] == Path(binary).parts[-2:]
            decode_output(command['stdout'], population, mode, 1)
            text = command['stderr']
            if variant == 'observed':
                assert len(text.splitlines()) == (3 if helper_census or caller_census else 2), 'unexpected service diagnostic'
                assert ownership_counts(text.splitlines()[0]) == row['ownership']
            else:
                assert text == ''
        else:
            directory = folder / row['directory']
            assert directory.resolve().is_relative_to(folder.resolve())
            command = json.loads((directory / 'command.json').read_text())
            assert command['requests'] == command['responses'] == population and command['status'] == 0
            assert Path(command['command'][0]).name == Path(binary).name
            assert (directory / 'request.bin').read_bytes() == REQUEST
            assert len(list(directory.glob('response-*.bin'))) == population
            assert all(response_ok((directory / f'response-{index}.bin').read_bytes()) for index in range(population))
            assert (directory / 'stdout').read_bytes() == b''
            text = (directory / 'stderr').read_text()
            assert 'stopped\n' in text
            if variant == 'observed':
                total, = [line.removeprefix('FWP_HTTP_TOTAL ') for line in text.splitlines() if line.startswith('FWP_HTTP_TOTAL ')]
                assert ownership_counts(total) == row['ownership']
        if variant == 'observed':
            actual = decode(text, selected)
            assert actual == row['counts']
            assert summarize(actual, selected) == row['summary']
            result[key] = row['summary']
            if helper_census:
                assert helpers.decode(text, actual) == row['helpers']
            if caller_census:
                assert callers.decode(text, report['callers'][app], actual) == row['callers']
    for population, mode in CASES:
        first = report['cases'][f'service/observed/O1/{population}-{mode}']
        second = report['cases'][f'service/observed/O2/{population}-{mode}']
        assert first['counts'] == second['counts'], 'service counts differ by optimization level'
        if helper_census:
            assert first['helpers'] == second['helpers'], 'helper counts differ by optimization level'
        if caller_census:
            assert first['callers'] == second['callers'], 'caller counts differ by optimization level'
    for variant, row in controls.items():
        command = commands[row['command']]
        assert command['command'][-3:] == ['64', '0', '1']
        binary = builds[('service', variant, 2)]['path']
        assert Path(command['command'][0]).parts[-2:] == Path(binary).parts[-2:]
        if variant in ('extra-lookup', 'known-count'):
            decode_output(command['stdout'], 64, 0, 1)
            if variant == 'extra-lookup':
                assert len(command['stderr'].splitlines()) == (3 if helper_census else 2), 'unexpected extra-lookup diagnostic'
                ownership_counts(command['stderr'].splitlines()[0])
                verify_control(report['cases']['service/observed/O2/64-0']['counts'],
                               decode(command['stderr'], report['selected']['service']), variant)
            else:
                assert command['stderr'].startswith('lookup exact-count control: six lookups, one last-owner check, storage released\n')
                assert len(command['stderr'].splitlines()) == (4 if helper_census else 3), 'unexpected exact-count diagnostic'
                ownership_counts(command['stderr'].splitlines()[1])
                decode(command['stderr'], report['selected']['service'])
            if helper_census:
                actual_counts = decode(command['stderr'], report['selected']['service'])
                assert helpers.decode(command['stderr'], actual_counts) == report['cases']['service/observed/O2/64-0']['helpers']
        elif variant == 'caller-known':
            decode_output(command['stdout'], 64, 0, 1)
            text = command['stderr']
            assert text.startswith('lookup caller exact-state control passed\n') and len(text.splitlines()) == 4
            reference = report['cases']['service/observed/O2/64-0']
            assert decode(text, report['selected']['service']) == reference['counts']
            assert callers.decode(text, report['callers']['service'], reference['counts']) == reference['callers']
            assert ownership_counts(text.splitlines()[1]) == reference['ownership']
        elif variant in callers.VARIANTS[1:]:
            assert command['stdout'] == '' and command['stderr'] == callers.ERROR
        elif variant == 'helper-known':
            decode_output(command['stdout'], 64, 0, 1)
            text = command['stderr']
            assert text.startswith('runtime helper exact-count control passed\n') and len(text.splitlines()) == 4
            reference = report['cases']['service/observed/O2/64-0']
            assert decode(text, report['selected']['service']) == reference['counts']
            assert helpers.decode(text, reference['counts']) == reference['helpers']
            assert ownership_counts(text.splitlines()[1]) == reference['ownership']
        elif variant in helpers.VARIANTS[1:]:
            assert command['stdout'] == '' and command['stderr'] == helpers.ERROR
        else:
            assert command['stdout'] == ''
            assert command['stderr'] == ('lookup exact-count control failed\n' if variant == 'missing-event'
                                         else 'service storage not released\n')
    answer = dict(cases=len(expected_cases), controls=len(controls), observed=result)
    if helper_census:
        answer['runtimeHelpers'] = {
            key: helpers.summarize(row['helpers'], row['counts'])
            for key, row in report['cases'].items() if '/observed/' in key}
    if caller_census:
        answer['lookupCallers'] = {
            key: callers.summarize(row['callers'], report['callers'][key.split('/')[0]], row['counts'])
            for key, row in report['cases'].items() if '/observed/' in key}
    if report['profileSource'] == CHILD_CLEANUP_BASELINE:
        answer['childCleanup'] = {
            key: child_cleanup_candidates((folder / (key.split('/')[0] + '-original.c')).read_text(),
                                          report['selected'][key.split('/')[0]], row['counts'])
            for key, row in report['cases'].items() if '/observed/' in key}
    return answer
