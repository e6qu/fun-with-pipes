#!/usr/bin/env python3
"""Measure the frozen whole-service dispatch candidate on native Linux runners."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import platform
import shutil
import subprocess
import time
import traceback

from compiler_scaling import resources
from http_ownership_observer import http_observer, http_run
from nested_resource_counts import decode as ownership_counts, instrument as ownership
from nested_resource_timing import order
from process_wait import run_capture
from service_dispatch import PROTOCOL, REFERENCE, memory_summary, summarize
from weak_callback_service import CASES
from weak_callback_service_build import build_native
from weak_callback_source import boundary
from weak_callback_timing import BATCHES, PILOT_NS, ROUNDS, decode_output, select_pilot

ROOT = Path(__file__).resolve().parent.parent
FIXTURES = ROOT / 'tests/fixtures'


def digest(path):
    with path.open('rb') as stream:
        return hashlib.file_digest(stream, 'sha256').hexdigest()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ('reference', 'candidate', 'output'):
        parser.add_argument('--' + name, required=True, type=Path)
    for name in ('source', 'arch', 'cc', 'c-arch'):
        parser.add_argument('--' + name, required=True)
    args = parser.parse_args()
    assert os.environ.get('GITHUB_ACTIONS') == 'true'
    assert platform.system() == 'Linux' and platform.machine() == args.arch
    assert args.c_arch == {'aarch64': 'armv8-a', 'x86_64': 'x86-64'}[args.arch]
    assert subprocess.check_output(['git', 'rev-parse', 'HEAD'], text=True).strip() == args.source == os.environ['GITHUB_SHA']
    subprocess.run(['git', 'merge-base', '--is-ancestor', PROTOCOL, args.source], check=True)
    reference_revision = REFERENCE
    output = args.output.resolve()
    output.mkdir(parents=True, exist_ok=False)
    env = {key: value for key, value in os.environ.items()
           if not key.startswith('FWP_') and key not in ('GH_TOKEN', 'GITHUB_TOKEN', 'LD_PRELOAD', 'LD_LIBRARY_PATH')}
    env.update(LC_ALL='C', CC=args.cc, FWP_LTO='0', FWP_STACK='1')
    cpu = min(os.sched_getaffinity(0))
    report = dict(source=args.source, reference=reference_revision, protocol=PROTOCOL, arch=args.arch, host=platform.uname()._asdict(),
                  affinity=sorted(os.sched_getaffinity(0)), serviceCpu=cpu, settings=vars(args) | {},
                  compilers={}, builds=[], cases={}, controls=[], timings={}, failures=[])
    report['settings'] = {key: str(value) for key, value in vars(args).items()}
    commands = []

    def save():
        (output / 'report.json').write_text(json.dumps(report, indent=2) + '\n')

    def run(command, expected=(0, '', ''), environment=None):
        command = list(map(str, command))
        index = len(commands)
        resource_path = output / f'command-{index}.resources'
        started = time.perf_counter_ns()
        result = run_capture(['/usr/bin/time', '-v', '-o', str(resource_path), *command],
                             cwd=ROOT, env=environment or env, input_data=None, input_stream=None,
                             timeout=180, text=True, encoding='utf-8', check=False)
        row = dict(command=command, status=result.returncode, stdout=result.stdout, stderr=result.stderr,
                   index=index, elapsedNs=time.perf_counter_ns() - started, **resources(resource_path.read_text()))
        commands.append(row)
        with (output / 'commands.jsonl').open('a') as stream:
            stream.write(json.dumps(row) + '\n')
        assert row['status'] == expected[0], row
        assert all(want is None or row[key] == want for key, want in zip(('stdout', 'stderr'), expected[1:])), row
        return row

    report['ccVersion'] = run([args.cc, '--version'], (0, None, ''))['stdout']
    assert '13.3.0' in report['ccVersion']
    report['rustVersion'] = run(['rustc', '-Vv'], (0, None, ''))['stdout']
    assert report['rustVersion'].startswith('rustc 1.99.1 ')
    report['cpu'] = run(['lscpu'], (0, None, ''))['stdout']
    for role in ('reference', 'candidate'):
        compiler = getattr(args, role).resolve()
        for label in (role, role + '-copy'):
            destination = output / ('compiler-' + label)
            shutil.copy2(compiler, destination)
            report['compilers'][label] = dict(path=destination.name, sha256=digest(destination))
    clock = output / 'clock.o'
    run([args.cc, '-std=c11', '-O2', '-fno-lto', '-march=' + args.c_arch,
         '-Wall', '-Wextra', '-Werror', '-c', FIXTURES / 'callable_phase_clock.c', '-o', clock])

    def build(application, source, role, observed, level):
        start = len(commands)
        variant = role + ('-observed' if observed else '-ordinary')
        if application == 'service':
            binary, _ = build_native(args, output, 'fwp', source, variant, level,
                'diagnostic' if observed else 'plain', True, clock,
                (FIXTURES / 'weak_callback_service_time.c').read_text(), run, env)
        else:
            folder = output / f'http-{variant}-{level}'
            folder.mkdir()
            cfile, binary = folder / 'main.c', folder / 'program'
            cfile.write_text(source)
            run([args.cc, '-std=gnu11', '-O' + str(level), '-g', '-fno-lto', '-ffp-contract=off',
                 '-march=' + args.c_arch, '-fstack-usage', '-w', cfile,
                 '-lm', '-lpthread', '-ldl', '-lssl', '-lcrypto', '-o', binary])
        with binary.open('rb') as stream:
            header = stream.read(20)
        assert header[:6] == b'\x7fELF\x02\x01'
        assert int.from_bytes(header[18:20], 'little') == {'aarch64': 183, 'x86_64': 62}[args.arch]
        row = dict(application=application, role=role, observed=observed, level=level,
                   path=str(binary.relative_to(output)), sha256=digest(binary), commands=list(range(start, len(commands))))
        if not observed:
            size = run(['size', binary], (0, None, ''))
            row['sizeCommand'] = size['index']
            row['textBytes'] = int(size['stdout'].splitlines()[1].split()[0])
            disassembly = run(['objdump', '-d', '-l', binary], (0, None, ''))
            row['assemblyCommand'] = disassembly['index']
            # Keep just one copy of disassembly in the raw command log.
            copy = binary.with_name('program-copy')
            shutil.copy2(binary, copy)
            assert digest(copy) == row['sha256']
        report['builds'].append(row)
        save()
        return binary

    def service(binary, population, mode, batches):
        row = run(['taskset', '-c', str(cpu), binary, population, mode, batches], (0, None, None))
        decoded = decode_output(row['stdout'], population, mode, batches)
        return row, decoded

    def observed_case(application, binary, population, mode, role, level):
        if application == 'service':
            row, _ = service(binary, population, mode, 1)
            text = row['stderr']
            owner = ownership_counts(text.splitlines()[0])
            entry = dict(command=row['index'])
        else:
            directory = f'http-counts-{role}-O{level}-{population}'
            text = http_run(binary, output / directory, population, env)
            total, = [line.removeprefix('FWP_HTTP_TOTAL ') for line in text.splitlines() if line.startswith('FWP_HTTP_TOTAL ')]
            owner = ownership_counts(total)
            entry = dict(directory=directory)
        entry['ownership'] = owner
        return entry

    for application, fixture, options in (
        ('service', FIXTURES / 'weak_callback_service.fwp', ['--fn', 'service']),
        ('http', ROOT / 'examples/server/api.fwp', []),
    ):
        try:
            generated = {}
            for role in ('reference', 'candidate'):
                cfile = output / f'{application}-{role}.c'
                compiler = output / report['compilers'][role]['path']
                run([compiler, 'build', '--memory', 'dynamic', '--emit-c', '-O2', *options, fixture, '-o', cfile])
                generated[role] = cfile.read_text()
            original_fixture = subprocess.check_output(['git', 'show', REFERENCE + ':' + str(fixture.relative_to(ROOT))])
            assert fixture.read_bytes() == original_fixture, 'application workload changed'
            if application == 'service':
                assert '/* Direct stopping fold:' in generated['candidate']
                assert '/* Direct stopping fold:' not in generated['reference']
            report.setdefault('sources', {})[application] = dict(
                fixture=str(fixture.relative_to(ROOT)), sha256=digest(fixture),
                generated={role: digest(output / f'{application}-{role}.c') for role in generated})
            ordinary = {}
            for role in ('reference', 'candidate'):
                source = boundary(generated[role]) if application == 'service' else generated[role]
                ordinary[role] = build(application, source, role, False, 2)
                ordinary[role + '-copy'] = ordinary[role].with_name('program-copy')
                base = ownership(source) if application == 'service' else http_observer(source)
                observed = base
                for level in (1, 2):
                    binary = build(application, observed, role, True, level)
                    for population, mode in (CASES if application == 'service' else ((64, 0), (256, 0))):
                        key = f'{application}/{role}/O{level}/{population}-{mode}'
                        report['cases'][key] = observed_case(application, binary, population, mode, role, level)
                        save()
                if role == 'candidate' and application == 'service':
                    # A physical release is deliberately omitted. The actual service
                    # boundary must reject live bytes left after dispatch and drain.
                    marker = 'static void fwp_rc_free_last(V v) {'
                    assert observed.count(marker) == 1
                    altered = observed.replace(marker, marker + ' return;')
                    binary = build(application, altered, 'missing-free', True, 2)
                    row = run(['taskset', '-c', str(cpu), binary, 64, 0, 1], (79, '', 'service storage not released\n'))
                    report['controls'].append(dict(variant='missing-free', command=row['index']))
                    save()
            for population, mode in (CASES if application == 'service' else ((64, 0), (256, 0))):
                for level in (1, 2):
                    before = report['cases'][f'{application}/reference/O{level}/{population}-{mode}']['ownership']
                    after = report['cases'][f'{application}/candidate/O{level}/{population}-{mode}']['ownership']
                    assert after['initialLiveBytes'] == before['initialLiveBytes']
                    assert after['finalLiveBytes'] == before['finalLiveBytes']
                    assert after['peakChargedBytes'] <= before['peakChargedBytes'], (application, population, mode, before, after)
            for session in (1, 2):
                for population, mode in (CASES if application == 'service' else ((64, 0), (256, 0))):
                    key = f'{application}/session-{session}/{population}-{mode}'
                    entry = dict(pilot=[], warmups=[], samples=[])
                    report['timings'][key] = entry
                    batches = 1
                    if application == 'service':
                        for batches in BATCHES:
                            row, decoded = service(ordinary['reference'], population, mode, batches)
                            assert not row['stderr']
                            entry['pilot'].append(dict(command=row['index'], batches=batches, stdout=row['stdout']))
                            if decoded['serviceNs'] >= PILOT_NS:
                                break
                        assert select_pilot(entry['pilot'], population, mode) == batches
                    entry['batches'] = batches
                    for round_number in range(-2, ROUNDS):
                        for position, label in enumerate(order(round_number + 2 if round_number < 0 else round_number)):
                            if application == 'service':
                                row, decoded = service(ordinary[label], population, mode, batches)
                                assert not row['stderr']
                                sample = dict(command=row['index'], durationNs=decoded['serviceNs'],
                                              processNs=row['elapsedNs'], maxRssKiB=row['maxRssKiB'])
                            else:
                                directory = f'http-time-{session}-{population}-{round_number}-{position}-{label}'
                                http_run(ordinary[label], output / directory, population, env, timing=True)
                                row = json.loads((output / directory / 'command.json').read_text())
                                sample = dict(directory=directory, durationNs=row['loopNs'],
                                              startupNs=row['startupNs'], shutdownNs=row['shutdownNs'], maxRssKiB=row['maxRssKiB'])
                            sample.update(round=round_number, position=position, label=label)
                            entry['warmups' if round_number < 0 else 'samples'].append(sample)
                    entry['summary'] = summarize(entry['samples'], .75 if application == 'service' and population == 4096 else 1.02)
                    entry['rss'] = memory_summary(entry['samples'])
                    print('TIMING', key, entry['summary'], flush=True)
                    save()
        except Exception:
            report['failures'].append(dict(application=application, error=traceback.format_exc()))
            save()
    # Preserve all measurements, including acceptance failures, before auditing.
    save()
    (output / 'manifest.json').write_text(json.dumps(
        {str(path.relative_to(output)): digest(path) for path in sorted(output.rglob('*')) if path.is_file()}, indent=2) + '\n')
    assert not report['failures'], report['failures']


if __name__ == '__main__':
    main()
