#!/usr/bin/env python3
"""Compare programs compiled by two versions of fwp: time, memory and code size.

Programs: the workloads of tests/fixtures/runtime_peer.fwp, the callback service and
the HTTP server. Contract: docs/measurements/runtime-ownership.md.

Both versions have two identical copies. A comparison qualifies only if the medians
of the copies of each version differ by at most 2%. Peak memory is measured in separate
runs: a process started by this script would report Python's memory if that is larger.
"""
import argparse
import importlib.util
import json
import os
from pathlib import Path
import platform
import re
import shutil
import statistics
import subprocess
from types import SimpleNamespace

from http_ownership_observer import http_run
from weak_callback_service import CASES as SERVICE_CASES
from weak_callback_service_build import build_native
from weak_callback_source import boundary
from weak_callback_timing import BATCHES, PILOT_NS, decode_output

ROOT = Path(__file__).resolve().parent.parent
FIXTURES = ROOT / 'tests/fixtures'
SPEC = importlib.util.spec_from_file_location('peers', ROOT / 'scripts/measure-science-peers.py')
PEERS = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(PEERS)
VERSIONS = ('before', 'after')
ROLES = (*VERSIONS, *(name + '-copy' for name in VERSIONS))
WARMUPS = 2
ROUNDS = 16
REQUESTS = (64, 256)
MIB = 1024


def limit(program, workload, size):
    """The largest accepted time of `after`, as a share of `before`."""
    if program == 'service':
        return 0.92 if size == 4096 else 1.02
    if program == 'http':
        return 1.02
    return {('tree', 1000): 0.87, ('tree', 100_000): 0.87, ('parse', 1000): 0.87, ('parse', 1_000_000): 0.87,
            ('json', 1000): 0.95, ('json', 100_000): 0.95, ('words', 1000): 0.96}.get((workload, size), 1.02)


def summarize(rows, memory, largest):
    """The time and whether it qualifies, and the peak memory."""
    measured = [row for row in rows if row['round'] >= 0]
    medians = {role: statistics.median(row['ns'] for row in measured if row['role'] == role) for role in ROLES}
    copies = {name: max(medians[name], medians[name + '-copy']) / min(medians[name], medians[name + '-copy'])
              for name in VERSIONS}
    time = {name: (medians[name] + medians[name + '-copy']) / 2 for name in VERSIONS}
    ratio = time['after'] / time['before']
    return dict(medians=medians, copies=copies, qualified=max(copies.values()) <= 1.02, ratio=ratio,
                limit=largest, met=ratio <= largest, rssKiB=memory,
                memoryMet=memory['after'] <= max(1.05 * memory['before'], memory['before'] + MIB))


class Comparison:
    def __init__(self, options):
        self.options = options
        self.output = options.output.resolve()
        self.output.mkdir(parents=True)
        self.environment = {key: value for key, value in os.environ.items()
                            if not key.startswith('FWP_') and key not in ('GH_TOKEN', 'GITHUB_TOKEN')}
        self.environment |= dict(LC_ALL='C', FWP_LTO='0', CC='gcc')
        self.compilers = dict(before=options.before.resolve(), after=options.after.resolve())
        self.sizes = {}

    def run(self, command, expected=(0, '', ''), environment=None):
        result = subprocess.run([str(part) for part in command], env=environment or self.environment, cwd=ROOT,
                                text=True, capture_output=True, timeout=600)
        actual = (result.returncode, result.stdout, result.stderr)
        assert all(want is None or want == found for want, found in zip(expected, actual)), (command, actual)
        return result

    def finish(self, program, version, binary):
        """Keep two identical copies, and the size of the code."""
        text = self.run(['size', binary], (0, None, '')).stdout.splitlines()[1].split()[0]
        self.sizes.setdefault(program, {})[version] = int(text)
        for role in (version, version + '-copy'):
            shutil.copy2(binary, self.output / f'{program}-{role}')

    def build(self):
        flags = ['-std=gnu11', '-O2', '-ffp-contract=off', '-fno-lto', '-w']
        libraries = ['-lm', '-lpthread', '-ldl', '-lssl', '-lcrypto']
        clock = self.output / 'clock.o'
        self.run(['gcc', '-std=c11', '-O2', '-Wall', '-Wextra', '-Werror', '-c',
                  FIXTURES / 'callable_phase_clock.c', '-o', clock])
        arguments = SimpleNamespace(cc='gcc', c_arch={'x86_64': 'x86-64', 'aarch64': 'armv8-a'}[platform.machine()])
        for version, compiler in self.compilers.items():
            folder = self.output / version
            folder.mkdir()

            def emit(program, source, *more):
                generated = folder / f'{program}.c'
                self.run([compiler, 'build', '-O2', '--emit-c', *more, source, '-o', generated])
                return generated

            for program, source in (('runtime', FIXTURES / 'runtime_peer.fwp'),
                                    ('http', ROOT / 'examples/server/api.fwp')):
                binary = folder / program
                self.run(['gcc', *flags, emit(program, source), '-o', binary, *libraries])
                self.finish(program, version, binary)
            service = boundary(emit('service', FIXTURES / 'weak_callback_service.fwp', '--fn', 'service').read_text())
            binary, _ = build_native(
                arguments, folder, 'fwp', service, version, 2, 'plain', False, clock,
                (FIXTURES / 'weak_callback_service_time.c').read_text(),
                lambda command, expected, environment: self.run(command, expected, environment), self.environment)
            self.finish('service', version, binary)

    def rounds(self, observe):
        rows, results = [], set()
        for number in range(-WARMUPS, ROUNDS):
            for role in PEERS.order(number, ROLES):
                result, ns = observe(role, number)
                results.add(result)
                rows.append(dict(round=number, role=role, ns=ns))
        assert len(results) == 1, results
        return rows

    def peak(self, program, arguments):
        """The median peak memory of three runs of each version, in KiB."""
        found = {}
        for version in VERSIONS:
            runs = []
            for _ in range(3):
                output = self.output / 'peak.txt'
                self.run(['/usr/bin/time', '-f', '%M', '-o', output, self.output / f'{program}-{version}',
                          *arguments], (0, None, ''))
                runs.append(int(output.read_text()))
            found[version] = statistics.median(runs)
        return found

    def runtime(self, case):
        workload, size, repeats = case
        peaks = {}
        for version in VERSIONS:
            errors = self.run([self.output / f'runtime-{version}', workload, size, 2], (0, None, None),
                              self.environment | dict(FWP_ALLOC_STATS='1')).stderr
            peaks[version] = PEERS.allocations('fwp', errors)
        assert peaks['before'] == peaks['after'], (case, peaks)

        def observe(role, _):
            text, _, wall, _ = PEERS.execute(
                [str(self.output / f'runtime-{role}'), workload, str(size), str(repeats)], self.environment)
            return PEERS.observe(case, text, wall)
        return self.rounds(observe), self.peak('runtime', case)

    def service(self, case):
        population, mode = case

        def call(role, batches):
            text, *_ = PEERS.execute(
                [str(self.output / f'service-{role}'), str(population), str(mode), str(batches)], self.environment)
            return decode_output(text, population, mode, batches)['serviceNs']
        batches = next((n for n in BATCHES if call('before', n) >= PILOT_NS), BATCHES[-1])
        rows = self.rounds(lambda role, _: (batches, call(role, batches)))
        return rows, self.peak('service', (population, mode, batches))

    def http(self, requests):
        def observe(role, number):
            folder = self.output / f'http-{requests}-{number}-{role}'
            http_run(self.output / f'http-{role}', folder, requests, self.environment, timing=True)
            row = json.loads((folder / 'command.json').read_text())
            shutil.rmtree(folder)
            return row['responses'], row['loopNs']

        def peak(version, number):
            """The server reports its own peak memory when it stops."""
            folder = self.output / f'http-peak-{requests}-{number}-{version}'
            text = http_run(self.output / f'http-{version}', folder, requests,
                            self.environment | dict(FWP_ALLOC_STATS='1'))
            shutil.rmtree(folder)
            size, = re.findall(r'max RSS (\d+) KiB', text)
            return int(size)
        rows = self.rounds(observe)
        return rows, {version: statistics.median(peak(version, number) for number in range(3))
                      for version in VERSIONS}


def report(results, sizes):
    lines = ['| Program | Workload | Size | After / before | Limit | Met | Copies, before | Copies, after | '
             'RSS KiB, before | RSS KiB, after |', '|---|---|---:|---:|---:|---|---:|---:|---:|---:|']
    for row in results:
        found = row['summary']
        verdict = ('yes' if found['met'] else 'no') if found['qualified'] else 'not qualified'
        lines.append(f"| {row['program']} | {row['workload']} | {row['size']} | {found['ratio']:.3f} | "
                     f"{found['limit']:.2f} | {verdict} | " + ' | '.join(
                         f"{found['copies'][name]:.3f}" for name in VERSIONS) + ' | ' + ' | '.join(
                         f"{found['rssKiB'][name]:.0f}{'' if found['memoryMet'] else ' (missed)'}"
                         for name in VERSIONS) + ' |')
    lines += ['', '| Program | Code bytes, before | After | Ratio |', '|---|---:|---:|---:|']
    for program, found in sizes.items():
        lines.append(f"| {program} | {found['before']} | {found['after']} | {found['after'] / found['before']:.4f} |")
    return '\n'.join(lines) + '\n'


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ('before', 'after', 'output'):
        parser.add_argument('--' + name, type=Path, required=True)
    parser.add_argument('--before-source', required=True)
    parser.add_argument('--session', type=int, choices=(1, 2), required=True)
    options = parser.parse_args()
    assert platform.system() == 'Linux' and os.environ.get('GITHUB_ACTIONS') == 'true'
    comparison = Comparison(options)
    comparison.build()
    cases = [('runtime', case[0], case[1], lambda case=case: comparison.runtime(case))
             for case in PEERS.CASES['runtime']]
    cases += [('service', f'outcome {mode}', population, lambda case=(population, mode): comparison.service(case))
              for population, mode in SERVICE_CASES]
    cases += [('http', 'requests', requests, lambda requests=requests: comparison.http(requests))
              for requests in REQUESTS]
    # The second session visits the programs in the opposite order.
    results = []
    for program, workload, size, measure in cases if options.session == 1 else cases[::-1]:
        rows, memory = measure()
        results.append(dict(program=program, workload=workload, size=size, rows=rows,
                            summary=summarize(rows, memory, limit(program, workload, size))))
        print(program, workload, size, json.dumps(results[-1]['summary']), flush=True)
    results.sort(key=lambda row: (row['program'], row['workload'], row['size']))
    text = report(results, comparison.sizes)
    print(text, flush=True)
    (comparison.output / 'report.md').write_text(text)
    (comparison.output / 'evidence.json').write_text(json.dumps(dict(
        before=options.before_source, after=os.environ['GITHUB_SHA'], session=options.session,
        machine=platform.machine(), sizes=comparison.sizes, results=results,
        versions={name: comparison.run(command, (0, None, None)).stdout for name, command in dict(
            c=['gcc', '--version'], cpu=['lscpu']).items()}), indent=1) + '\n')


if __name__ == '__main__':
    main()
