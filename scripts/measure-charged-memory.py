#!/usr/bin/env python3
"""Collect the frozen charged-memory calibration and unchanged-service diagnostic."""
import argparse
import json
import os
from pathlib import Path
import platform
import re
import shutil
import subprocess

from charged_memory import observe
from charged_memory_analysis import CONTROLS, altered_controls, audit, control_key, labels
from charged_memory_records import review
from nested_resource_timing import order
from service_memory_binaries import RUN, SOURCE, digest, original
from weak_callback_timing import CASES, decode_output

ROOT = Path(__file__).resolve().parent.parent


def dependencies(path):
    text = subprocess.check_output(['ldd', str(path)], text=True)
    paths = sorted(set(re.findall(r'(/[^\s()]+)', text)))
    return dict(ldd=text, files={name: digest(Path(name)) for name in paths})


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--output', type=Path, required=True)
    parser.add_argument('--arch', choices=('aarch64', 'x86_64'), required=True)
    args = parser.parse_args()
    assert os.environ.get('GITHUB_ACTIONS') == 'true' and os.geteuid() == 0
    assert platform.machine() == args.arch
    folder = args.output.resolve()
    folder.mkdir(parents=True, exist_ok=False)
    native, artifact = original(folder, args.arch)
    comparison = json.loads((native / 'nested-time-comparison/report.json').read_text())
    peers = json.loads((native / 'nested-time-peers/report.json').read_text())
    assert comparison['source'] == peers['source'] == SOURCE
    assert comparison['architecture'] == peers['architecture'] == args.arch
    assert not comparison['failures'] and not peers['failures']
    for name, value in (('original-comparison', comparison), ('original-peers', peers)):
        (folder / (name + '.json')).write_text(json.dumps(value, indent=2) + '\n')
    binaries = {}
    for role, meta in comparison['binaries'].items():
        for label, field in ((role, 'path'), (role + '-copy', 'copyPath')):
            path = native / 'nested-time-comparison' / meta[field]
            assert digest(path) == meta['sha256'] and path.stat().st_size == meta['bytes']
            with path.open('rb') as stream:
                data = stream.read(20)
            assert data[:6] == b'\x7fELF\x02\x01'
            assert int.from_bytes(data[18:20], 'little') == {'aarch64': 183, 'x86_64': 62}[args.arch]
            path.chmod(0o755)
            binaries[label] = dict(path=str(path), sha256=meta['sha256'], dependencies=dependencies(path))
    env = {key: value for key, value in os.environ.items()
           if not key.startswith('FWP_') and key not in ('GH_TOKEN', 'GITHUB_TOKEN', 'LD_PRELOAD', 'LD_LIBRARY_PATH')}
    env.update(LC_ALL='C', FWP_LTO='0', FWP_STACK='1')
    commands = []
    for name in ('launch', 'control'):
        command = ['gcc', '-std=gnu11', '-O2', '-Wall', '-Wextra', '-Werror', '-fno-lto', '-pthread',
                   '-march=' + {'aarch64': 'armv8-a', 'x86_64': 'x86-64'}[args.arch],
                   str(ROOT / 'tests/fixtures' / f'charged_memory_{name}.c'), '-o', str(folder / name)]
        subprocess.run(command, env=env, check=True)
        commands.append(command)
    shutil.copy2(folder / 'control', folder / 'control-copy')
    control_binaries = {label: dict(path=str(folder / name), sha256=digest(folder / name), dependencies=dependencies(folder / name))
                        for label, name in (('original', 'control'), ('copy', 'control-copy'))}
    report = dict(source=os.environ['GITHUB_SHA'], binarySource=SOURCE, originalRun=RUN,
                  architecture=args.arch, pageBytes=os.sysconf('SC_PAGE_SIZE'), kernel=platform.release(),
                  cpu=subprocess.check_output(['lscpu'], text=True),
                  libcPackage=subprocess.check_output(['dpkg-query', '-W', '-f=${Version}', 'libc6'], text=True),
                  cgroupControllers=Path('/sys/fs/cgroup/cgroup.controllers').read_text(),
                  cgroupSubtreeControl=Path('/sys/fs/cgroup/cgroup.subtree_control').read_text(),
                  originalArtifact=artifact, binaries=binaries, controlBinaries=control_binaries,
                  launcherSha256=digest(folder / 'launch'), timeSha256=digest(Path('/usr/bin/time')),
                  compiler=subprocess.check_output(['gcc', '--version'], text=True), commands=commands,
                  scope='Fresh-group charged peak, not RSS; new native host, not original timing acceptance.',
                  controls=[], cases={})

    def save():
        (folder / 'report.json').write_text(json.dumps(report, indent=2) + '\n')

    def execute(part, executable, arguments, precharge=0):
        command = ['/usr/bin/time', '-f', '%M', '-o', part / 'rss.txt', executable, *map(str, arguments)]
        observe(folder / 'launch', command, env, part, Path('/sys/fs/cgroup'), precharge=precharge)
        return review(part)

    for mode, size, precharge in CONTROLS:
        key = control_key(mode, size, precharge)
        for round_number in range(4):
            for label in labels(round_number):
                part = folder / 'controls' / key / f'{round_number}-{label}'
                result = execute(part, control_binaries[label]['path'], (mode, size), precharge)
                report['controls'].append(dict(key=key, mode=mode, bytes=size, prechargeBytes=precharge,
                                               round=round_number, label=label, folder=str(part.relative_to(folder)), result=result))
                save()
        print(key, 'all eight control executions retained', flush=True)
    for population, mode in CASES:
        key = f'{population}-{mode}'
        rows = report['cases'][key] = []
        batches = peers['pilots'][key]['batches']
        for round_number in range(4):
            for label in order(round_number):
                part = folder / 'service' / key / f'{round_number}-{label}'
                result = execute(part, binaries[label]['path'], (population, mode, batches))
                decode_output((part / 'stdout.txt').read_text(), population, mode, batches)
                rows.append(dict(round=round_number, label=label, folder=str(part.relative_to(folder)), result=result))
                save()
        print(key, 'all sixteen service executions retained', flush=True)
    analysis = audit(folder, report['source'])
    (folder / 'analysis.json').write_text(json.dumps(analysis, indent=2) + '\n')
    rejected = altered_controls(folder)
    (folder / 'audit-controls.json').write_text(json.dumps(rejected, indent=2) + '\n')
    print('All 80 calibration and 128 service executions reconstruct;',
          'fine:', analysis['fineResolution'], 'coarse:', analysis['coarseResolution'],
          'qualified service cases:', [key for key, row in analysis['cases'].items() if row['fineQualified']], flush=True)


if __name__ == '__main__':
    main()
