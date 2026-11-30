#!/usr/bin/env python3
"""Run the frozen, untimed metadata-lookup census on native Linux runners."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import platform
import subprocess
import traceback
import zipfile

from http_ownership_observer import http_observer, http_run
from nested_resource_counts import decode as ownership_counts, instrument as ownership
from process_wait import run_capture
from reference_count_lookups import (CHILD_CLEANUP_BASELINE, CONTROL, PROFILE_SOURCE,
                                     decode, instrument, summarize, verify_control)
import runtime_helper_lookups as helpers
import lookup_callers as callers
from weak_callback_service import CASES, replace_once
from weak_callback_service_build import build_native
from weak_callback_source import boundary
from weak_callback_timing import decode_output

ROOT = Path(__file__).resolve().parent.parent

def digest(path):
    with path.open('rb') as stream:
        return hashlib.file_digest(stream, 'sha256').hexdigest()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ('compiler', 'output'):
        parser.add_argument('--' + name, type=Path, required=True)
    for name in ('source', 'arch', 'cc', 'c-arch'):
        parser.add_argument('--' + name, required=True)
    parser.add_argument('--baseline', choices=(PROFILE_SOURCE, CHILD_CLEANUP_BASELINE, helpers.BASELINE, callers.BASELINE),
                        default=PROFILE_SOURCE)
    args = parser.parse_args()
    helper_census = args.baseline == helpers.BASELINE
    caller_census = args.baseline == callers.BASELINE
    assert os.environ.get('GITHUB_ACTIONS') == 'true'
    assert platform.system() == 'Linux' and platform.machine() == args.arch
    assert args.c_arch == {'aarch64': 'armv8-a', 'x86_64': 'x86-64'}[args.arch]
    assert subprocess.check_output(['git', 'rev-parse', 'HEAD'], text=True).strip() == args.source == os.environ['GITHUB_SHA']
    subprocess.run(['git', 'diff', '--exit-code', args.baseline, 'HEAD', '--', 'src', 'runtime', 'lib',
                    'tests/fixtures/weak_callback_service.fwp', 'examples/server/api.fwp'], check=True)
    folder = args.output.resolve()
    folder.mkdir(parents=True, exist_ok=False)
    env = {key: value for key, value in os.environ.items()
           if not key.startswith('FWP_') and key not in ('GH_TOKEN', 'GITHUB_TOKEN', 'LD_PRELOAD', 'LD_LIBRARY_PATH')}
    env.update(LC_ALL='C', CC=args.cc, FWP_LTO='0', FWP_STACK='1')
    report = dict(source=args.source, profileSource=args.baseline, arch=args.arch,
                  compilerSha256=digest(args.compiler), host=platform.uname()._asdict(),
                  settings={key: str(value) for key, value in vars(args).items()},
                  builds=[], cases={}, controls=[], selected={}, failures=[])
    commands = []

    def save():
        (folder / 'report.json').write_text(json.dumps(report, indent=2) + '\n')

    def run(command, expected, environment):
        command = list(map(str, command))
        result = run_capture(command, cwd=ROOT, env=environment, input_data=None, input_stream=None,
                             timeout=180, text=True, encoding='utf-8', check=False)
        row = dict(command=command, status=result.returncode, stdout=result.stdout,
                   stderr=result.stderr, index=len(commands))
        commands.append(row)
        with (folder / 'commands.jsonl').open('a') as stream:
            stream.write(json.dumps(row) + '\n')
        assert row['status'] == expected[0], row
        assert all(want is None or row[key] == want for key, want in zip(('stdout', 'stderr'), expected[1:])), row
        return row

    report['ccVersion'] = run([args.cc, '--version'], (0, None, ''), env)['stdout']
    report['cpu'] = run(['lscpu'], (0, None, ''), env)['stdout']
    fixtures = ROOT / 'tests/fixtures'
    clock = folder / 'clock.o'
    run([args.cc, '-std=c11', '-O2', '-fno-lto', '-march=' + args.c_arch, '-Wall', '-Wextra', '-Werror',
         '-c', fixtures / 'callable_phase_clock.c', '-o', clock], (0, '', ''), env)

    def build(application, source, variant, level):
        if application == 'service':
            mode = 'plain' if variant == 'ordinary' else 'diagnostic'
            binary, command = build_native(args, folder, 'fwp', source, variant, level, mode,
                True, clock, (fixtures / 'weak_callback_service_time.c').read_text(), run, env)
        else:
            path = folder / f'http-{variant}-O{level}.c'
            path.write_text(source)
            binary = path.with_suffix('')
            command = run([args.cc, '-std=gnu11', '-O' + str(level), '-g', '-fno-lto', '-ffp-contract=off',
                '-march=' + args.c_arch, '-w', path, '-lm', '-lpthread', '-ldl', '-lssl', '-lcrypto',
                '-o', binary], (0, '', ''), env)
        with binary.open('rb') as stream:
            header = stream.read(20)
        assert header[:6] == b'\x7fELF\x02\x01'
        assert int.from_bytes(header[18:20], 'little') == {'aarch64': 183, 'x86_64': 62}[args.arch]
        report['builds'].append(dict(application=application, variant=variant, level=level,
                                     path=str(binary.relative_to(folder)), sha256=digest(binary), command=command['index']))
        return binary

    for application, path, options in (
        ('service', fixtures / 'weak_callback_service.fwp', ['--fn', 'service']),
        ('http', ROOT / 'examples/server/api.fwp', []),
    ):
        try:
            generated = folder / (application + '-original.c')
            run([args.compiler.resolve(), 'build', '--memory', 'dynamic', '--emit-c', '-O2', *options,
                 path, '-o', generated], (0, '', ''), env)
            original = generated.read_text()
            if application == 'service' and args.baseline == PROFILE_SOURCE:
                with zipfile.ZipFile(ROOT / 'docs/measurements/service-cpu-current-2026-11-29/reports.zip') as archive:
                    retained = archive.read('service-cpu-' + args.arch + '/service-cpu-evidence/original.c')
                assert generated.read_bytes() == retained, 'service C differs from the recorded CPU workload'
            ordinary = boundary(original) if application == 'service' else original
            base = ownership(ordinary) if application == 'service' else http_observer(original)
            observed, selected = instrument(base, application, 'observed')
            if helper_census:
                observed = helpers.instrument(observed, application, 'observed')
            if caller_census:
                observed = callers.instrument(observed, application, 'observed')
                report.setdefault('callers', {})[application] = callers.inventory(original, application)
            report['selected'][application] = selected
            plain = build(application, ordinary, 'ordinary', 2)
            # Inspect ordinary optimized code. Debug locations do not add observer counters.
            disassembly = run(['objdump', '-d', '-l', plain], (0, None, ''), env)
            (folder / (application + '-ordinary.asm.txt')).write_text(disassembly['stdout'])
            variants = [('ordinary', 2, ordinary, plain), ('observed', 1, observed, None),
                        ('observed', 2, observed, None)]
            for variant, level, source, binary in variants:
                binary = binary or build(application, source, variant, level)
                populations = CASES if application == 'service' else ((64, 0), (256, 0))
                for population, mode in populations:
                    key = f'{application}/{variant}/O{level}/{population}-{mode}'
                    if application == 'service':
                        row = run([binary, population, mode, 1], (0, None, '' if variant == 'ordinary' else None), env)
                        decode_output(row['stdout'], population, mode, 1)
                        text = row['stderr']
                        entry = dict(command=row['index'])
                        if variant == 'observed':
                            entry['ownership'] = ownership_counts(text.splitlines()[0])
                    else:
                        directory = key.replace('/', '-')
                        text = http_run(binary, folder / directory, population, env)
                        entry = dict(directory=directory)
                        if variant == 'observed':
                            total, = [line.removeprefix('FWP_HTTP_TOTAL ') for line in text.splitlines() if line.startswith('FWP_HTTP_TOTAL ')]
                            entry['ownership'] = ownership_counts(total)
                    if variant == 'observed':
                        entry['counts'] = decode(text, selected)
                        entry['summary'] = summarize(entry['counts'], selected)
                        if helper_census:
                            entry['helpers'] = helpers.decode(text, entry['counts'])
                        if caller_census:
                            entry['callers'] = callers.decode(text, report['callers'][application], entry['counts'])
                    report['cases'][key] = entry
                    print('RESULT', key, entry.get('summary', 'ordinary results pass'), flush=True)
                    save()
            if application == 'service':
                for variant in ('extra-lookup', 'known-count', 'missing-event', 'missing-release',
                                *(helpers.VARIANTS if helper_census else ()),
                                *(callers.VARIANTS if caller_census else ())):
                    source, _ = instrument(base, application, 'extra-lookup' if variant == 'extra-lookup'
                                           else 'missing-event' if variant == 'missing-event' else 'observed')
                    if variant in ('known-count', 'missing-event'):
                        marker = '    V argument = fwp_rc_fresh(fwp_tuple2((V)population, (V)mode));'
                        source = replace_once(source, marker, CONTROL + marker)
                    elif variant == 'missing-release':
                        source = replace_once(source, '    fwp_rc_free_obj(output);', '')
                    if helper_census:
                        source = helpers.instrument(source, application, variant)
                    if caller_census and variant in callers.VARIANTS:
                        source = callers.instrument(source, application, variant)
                    binary = build(application, source, variant, 2)
                    status = {'missing-event': 81, 'missing-release': 79}.get(variant, 0)
                    if variant in helpers.VARIANTS[1:]:
                        status = 82
                    if variant in callers.VARIANTS[1:]:
                        status = 83
                    row = run([binary, 64, 0, 1], (status, None, None), env)
                    if variant == 'extra-lookup':
                        decode_output(row['stdout'], 64, 0, 1)
                        verify_control(report['cases']['service/observed/O2/64-0']['counts'],
                                       decode(row['stderr'], selected), variant)
                    elif variant == 'known-count':
                        decode_output(row['stdout'], 64, 0, 1)
                        assert row['stderr'].startswith('lookup exact-count control: six lookups, one last-owner check, storage released\n')
                    elif variant == 'caller-known':
                        decode_output(row['stdout'], 64, 0, 1)
                        assert row['stderr'].startswith('lookup caller exact-state control passed\n')
                        reference = report['cases']['service/observed/O2/64-0']
                        assert decode(row['stderr'], selected) == reference['counts']
                        assert callers.decode(row['stderr'], report['callers']['service'], reference['counts']) == reference['callers']
                        assert ownership_counts(row['stderr'].splitlines()[1]) == reference['ownership']
                    elif variant in callers.VARIANTS[1:]:
                        assert row['stderr'] == callers.ERROR and row['stdout'] == ''
                    elif variant == 'helper-known':
                        decode_output(row['stdout'], 64, 0, 1)
                        assert row['stderr'].startswith('runtime helper exact-count control passed\n')
                        reference = report['cases']['service/observed/O2/64-0']
                        assert decode(row['stderr'], selected) == reference['counts']
                        assert helpers.decode(row['stderr'], reference['counts']) == reference['helpers']
                        assert ownership_counts(row['stderr'].splitlines()[1]) == reference['ownership']
                    elif variant in helpers.VARIANTS[1:]:
                        assert row['stderr'] == helpers.ERROR and row['stdout'] == ''
                    else:
                        message = 'lookup exact-count control failed\n' if variant == 'missing-event' else 'service storage not released\n'
                        assert row['stderr'] == message and row['stdout'] == ''
                    report['controls'].append(dict(variant=variant, command=row['index']))
                    save()
        except Exception:
            report['failures'].append(dict(application=application, error=traceback.format_exc()))
            save()
    save()
    (folder / 'manifest.json').write_text(json.dumps(
        {str(path.relative_to(folder)): digest(path) for path in sorted(folder.rglob('*')) if path.is_file()}, indent=2) + '\n')
    assert not report['failures'], report['failures']
    assert len(report['cases']) == 30
    assert len(report['controls']) == (9 if caller_census else 8 if helper_census else 4)
    assert len(report['builds']) == (15 if caller_census else 14 if helper_census else 10)


if __name__ == '__main__':
    main()
