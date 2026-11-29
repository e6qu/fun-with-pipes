#!/usr/bin/env python3
"""Observe saved native service/HTTP C; never use observer builds for timings."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import platform
import subprocess
import traceback

from nested_resource_counts import instrument
from http_ownership_observer import http_observer, http_run
from process_wait import run_capture
from resource_frame_counts import decode, instrument as attribute
from weak_callback_service import CASES
from weak_callback_service_build import build_native
from weak_callback_source import boundary
from weak_callback_timing import decode_output

ROOT = Path(__file__).resolve().parent.parent


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ('input', 'output'):
        parser.add_argument('--' + name, type=Path, required=True)
    for name in ('source', 'arch', 'c-arch', 'cc'):
        parser.add_argument('--' + name, required=True)
    args = parser.parse_args()
    assert os.environ.get('GITHUB_ACTIONS') == 'true' and platform.system() == 'Linux'
    assert platform.machine() == args.arch
    assert args.c_arch == {'aarch64': 'armv8-a', 'x86_64': 'x86-64'}[args.arch]
    original = args.input.resolve() / 'resource-field-observations'
    census = json.loads((original / 'report.json').read_text())
    assert census['source'] == args.source and census['kind'] == 'plain-fields' and not census['failures']
    folder = args.output.resolve()
    folder.mkdir(parents=True, exist_ok=False)
    report = dict(source=args.source, toolSource=os.environ['GITHUB_SHA'], arch=args.arch,
                  host=platform.uname()._asdict(), selected={}, builds=[], cases={}, failures=[])
    env = {key: value for key, value in os.environ.items()
           if not key.startswith('FWP_') and key not in ('GH_TOKEN', 'GITHUB_TOKEN', 'LD_PRELOAD', 'LD_LIBRARY_PATH')}
    env.update(LC_ALL='C', CC=args.cc, FWP_LTO='0', FWP_STACK='1')

    def save():
        (folder / 'report.json').write_text(json.dumps(report, indent=2) + '\n')

    commands = []

    def run(command, expected, environment):
        command = list(map(str, command))
        result = run_capture(command, env=environment, cwd=ROOT, input_data=None, input_stream=None,
                             text=True, encoding='utf-8', timeout=180, check=False)
        row = dict(command=command, status=result.returncode, stdout=result.stdout,
                   stderr=result.stderr, index=len(commands))
        commands.append(row)
        with (folder / 'commands.jsonl').open('a') as stream:
            stream.write(json.dumps(row) + '\n')
        assert row['status'] == expected[0], row
        for key, value in zip(('stdout', 'stderr'), expected[1:]):
            assert value is None or row[key] == value, row
        return row

    report['ccVersion'] = run([args.cc, '--version'], (0, None, ''), env)['stdout']
    clock = folder / 'clock.o'
    fixtures = ROOT / 'tests/fixtures'
    run([args.cc, '-O2', '-fno-lto', '-c', fixtures / 'callable_phase_clock.c', '-o', clock], (0, '', ''), env)
    for application, name in (('service', 'exported-service'), ('http', 'http')):
        case = census['cases'][name]
        saved = original / f'{name}-ordinary.c'
        assert digest(saved) == case['cSha256']
        base = instrument(boundary(saved.read_text())) if application == 'service' else http_observer(saved.read_text())
        for level in (1, 2):
            for label in ('baseline', 'attributed', 'extra-pair'):
                group = f'{application}/O{level}/{label}'
                try:
                    source = base
                    if label != 'baseline':
                        source, selected = attribute(source, case['observations'], label == 'extra-pair')
                        assert application not in report['selected'] or report['selected'][application] == selected
                        report['selected'][application] = selected
                        if application == 'service':
                            signature = 'ServiceStats service_run(size_t population, int mode) {'
                            prefix, bridge = source.split(signature)
                            marker = '    return result;'
                            assert bridge.count(marker) == 1
                            source = prefix + signature + bridge.replace(marker, '    resource_work_report();\n' + marker, 1)
                        else:
                            marker = '    /* Ownership observation point: before runtime teardown. */'
                            assert source.count(marker) == 1
                            source = source.replace(marker, '    resource_work_report();\n' + marker, 1)
                    if application == 'service':
                        binary, built = build_native(args, folder, 'fwp', source, label, level, 'diagnostic',
                                                     False, clock, (fixtures / 'weak_callback_service_time.c').read_text(), run, env)
                    else:
                        path = folder / f'http-{label}-{level}.c'
                        path.write_text(source)
                        binary = path.with_suffix('')
                        built = run([args.cc, '-std=gnu11', '-O' + str(level), '-fno-lto', '-ffp-contract=off',
                                     '-march=' + args.c_arch, '-w', path, '-lm', '-lpthread', '-ldl',
                                     '-lssl', '-lcrypto', '-o', binary], (0, '', ''), env)
                    image = binary.read_bytes()
                    assert image[:6] == b'\x7fELF\x02\x01'
                    assert int.from_bytes(image[18:20], 'little') == {'aarch64': 183, 'x86_64': 62}[args.arch]
                    report['builds'].append(dict(group=group, path=str(binary.relative_to(folder)),
                                                 sha256=digest(binary), command=built['index']))
                    populations = CASES if application == 'service' else ((64, 0), (256, 0))
                    if label == 'extra-pair':
                        populations = ((64, 0),)
                    for population, mode in populations:
                        key = f'{group}/{population}-{mode}'
                        if application == 'service':
                            row = run([binary, population, mode, 1], (0, None, None), env)
                            decode_output(row['stdout'], population, mode, 1)
                            text = row['stderr']
                            total = json.loads(text.splitlines()[0])
                            entry = dict(command=row['index'], total=total)
                        else:
                            relative = key.replace('/', '-')
                            text = http_run(binary, folder / relative, population, env)
                            totals = [line.removeprefix('FWP_HTTP_TOTAL ') for line in text.splitlines() if line.startswith('FWP_HTTP_TOTAL ')]
                            total, = map(json.loads, totals)
                            entry = dict(directory=relative, total=total)
                        if label != 'baseline':
                            line, = [line for line in text.splitlines() if line.startswith('FWP_RESOURCE_WORK ')]
                            entry['work'] = decode(line, selected)
                        report['cases'][key] = entry
                        print('RESULT', key, json.dumps(entry), flush=True)
                        save()
                except Exception:
                    report['failures'].append(dict(group=group, error=traceback.format_exc()))
                    save()
    (folder / 'manifest.json').write_text(json.dumps(
        {str(path.relative_to(folder)): digest(path) for path in sorted(folder.rglob('*')) if path.is_file()}, indent=2) + '\n')
    assert not report['failures'], report['failures']


if __name__ == '__main__':
    main()
