#!/usr/bin/env python3
"""Compare the science_peer programs of tests/fixtures in fwp, C, Rust, Swift and Go.

Every program prints the same checksum, or nothing is reported. Each language
has two identical copies; a comparison qualifies only if the medians of both
copies differ by at most 2% for fwp and for the peer. Programs time their own
work with a monotonic clock, without process start and input preparation.

Contract: docs/measurements/science-foundations.md.
"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import platform
import resource
import shutil
import statistics
import subprocess
import time

ROOT = Path(__file__).resolve().parent.parent
PEERS = ('c', 'rust', 'swift', 'go')
LANGUAGES = ('fwp', *PEERS)
ROLES = (*LANGUAGES, *(name + '-copy' for name in LANGUAGES))
WARMUPS = 2
ROUNDS = 20
# Workload, size, repeats: at least about a tenth of a second for each run.
CASES = (
    ('fill', 1000, 50000), ('fill', 10_000_000, 3),
    ('normal', 1000, 10000), ('normal', 10_000_000, 1),
    ('shuffle', 1000, 20000), ('shuffle', 1_000_000, 10),
    ('summary', 1000, 20000), ('summary', 10_000_000, 3),
)
MODULES = ('prng', 'special', 'dist', 'stats')
IMPORT_ROUNDS = 41


def order(number, roles):
    """Rotate the roles, and reverse every other full rotation."""
    start = number % len(roles)
    rotated = roles[start:] + roles[:start]
    return rotated if number // len(roles) % 2 == 0 else rotated[::-1]


def execute(command, environment):
    start = time.monotonic_ns()
    child = subprocess.Popen(command, env=environment, text=True,
                             stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    output = child.stdout.read()
    errors = child.stderr.read()
    _, status, usage = os.wait4(child.pid, 0)
    child.returncode = os.waitstatus_to_exitcode(status)
    wall = time.monotonic_ns() - start
    child.stdout.close()
    child.stderr.close()
    if child.returncode:
        raise SystemExit(f'{command} failed with {child.returncode}: {errors}')
    return output, errors, wall, usage


def allocations(name, errors):
    """Requests, requested bytes and peak bytes; fwp reports no request count."""
    line = errors.strip().splitlines()[-1]
    if name == 'fwp':
        fields = line.removeprefix('fwp allocation: ').split(', ')
        assert fields[0].endswith(' bytes allocated') and fields[3].endswith(' peak live bytes'), line
        return dict(bytes=int(fields[0].split(' ')[0]), peak=int(fields[3].split(' ')[0]))
    word, requests, size, peak = line.split(' ')
    assert word == 'allocations', line
    return dict(requests=int(requests), bytes=int(size), peak=int(peak))


def build(output, fwp, environment):
    source = ROOT / 'tests/fixtures'
    first = {name: output / name for name in LANGUAGES}
    commands = {
        'fwp': [fwp, 'build', '-O2', source / 'science_peer.fwp', '-o', first['fwp']],
        'c': ['gcc', '-O2', '-std=gnu11', '-ffp-contract=off', '-Wall', '-Wextra', '-Werror',
              source / 'science_peer.c', '-lm', '-o', first['c']],
        'rust': ['rustc', '--edition=2021', '-O', '-D', 'warnings', source / 'science_peer.rs', '-o', first['rust']],
        'swift': ['swiftc', '-O', '-warnings-as-errors', source / 'science_peer.swift', '-lm', '-o', first['swift']],
        'go': ['go', 'build', '-o', first['go'], source / 'science_peer.go'],
    }
    for name, command in commands.items():
        result = subprocess.run([str(part) for part in command], env=environment, cwd=ROOT,
                                text=True, capture_output=True)
        text = result.stdout + result.stderr
        if result.returncode or 'warning' in text:
            raise SystemExit(f'{name} build failed:\n{text}')
        shutil.copy2(first[name], output / f'{name}-copy')
    counter = output / 'allocation_counter.so'
    subprocess.run(['gcc', '-O2', '-shared', '-fPIC', '-Wall', '-Wextra', '-Werror',
                    ROOT / 'tests/fixtures/allocation_counter.c', '-o', counter], check=True)
    return {name: [str(part) for part in command] for name, command in commands.items()}, counter


def storage(output, counter, environment, case):
    """What one more repeat requests, and the peak of a run with two repeats."""
    workload, size, _ = case
    result = {}
    for name in LANGUAGES:
        extra = {'fwp': 'FWP_ALLOC_STATS=1', 'go': 'GO_ALLOCATIONS=1'}.get(name, f'LD_PRELOAD={counter}')
        runs = []
        for repeats in (1, 2):
            program = [str(output / name), workload, str(size), str(repeats)]
            # A child of this script would inherit Python's own peak memory.
            peak = output / 'rss.txt'
            command = ['/usr/bin/time', '-f', '%M', '-o', str(peak), 'env', extra, *program]
            errors = execute(command, environment)[1]
            runs.append(allocations(name, errors) | dict(rssKiB=int(peak.read_text())))
        one, two = runs
        result[name] = dict(one=one, two=two, repeat={
            key: two[key] - one[key] for key in ('requests', 'bytes') if key in one})
    return result


def compare(output, environment, case):
    workload, size, repeats = case
    rows = []
    checks = set()
    for number in range(-WARMUPS, ROUNDS):
        for role in order(number, ROLES):
            command = [str(output / role), workload, str(size), str(repeats)]
            text, _, wall, usage = execute(command, environment)
            check, elapsed = text.split()
            checks.add(check)
            rows.append(dict(round=number, role=role, ns=int(elapsed), wallNs=wall,
                             cpuNs=round((usage.ru_utime + usage.ru_stime) * 1e9)))
    if len(checks) != 1:
        raise SystemExit(f'{case}: the programs disagree: {sorted(checks)}')
    return checks.pop(), rows


def summarize(rows):
    result = {}
    for metric in ('ns', 'wallNs', 'cpuNs'):
        medians = {role: statistics.median(
            row[metric] for row in rows if row['round'] >= 0 and row['role'] == role)
            for role in ROLES}
        copies = {name: max(medians[name], medians[name + '-copy'])
                  / min(medians[name], medians[name + '-copy']) for name in LANGUAGES}
        both = {name: (medians[name] + medians[name + '-copy']) / 2 for name in LANGUAGES}
        result[metric] = dict(
            medians=medians, copies=copies,
            fwpOver={peer: both['fwp'] / both[peer] for peer in PEERS},
            qualified={peer: max(copies['fwp'], copies[peer]) <= 1.02 for peer in PEERS})
    return result


def imports(output, fwp, environment):
    """Complete emit-C time of a trivial program that imports one module or none."""
    names = ('none', 'none-copy', *MODULES)
    times = {name: [] for name in names}
    for name in names:
        module = '' if name.startswith('none') else f'import {name}\n'
        # A file with a module's own name would hide that module.
        (output / f'import-{name}.fwp').write_text(module + 'main = 0 | echo\n')
    for number in range(IMPORT_ROUNDS):
        for name in order(number, names):
            command = [fwp, 'build', '-O2', '--emit-c', str(output / f'import-{name}.fwp'),
                       '-o', str(output / 'imports.c')]
            times[name].append(execute(command, environment)[2])
    return {name: statistics.median(values) for name, values in times.items()}


def report(results, imported):
    lines = ['| Workload | Size | C | Rust | Swift | Go |', '|---|---:|---:|---:|---:|---:|']
    for case in results:
        time_ = case['summary']['ns']
        cells = [f"{time_['fwpOver'][peer]:.2f}" + ('' if time_['qualified'][peer] else ' (not qualified)')
                 for peer in PEERS]
        lines.append(f"| {case['workload']} | {case['size']} | " + ' | '.join(cells) + ' |')
    lines += ['', '| Workload | Size | Language | ns per element | requests per repeat | '
              'bytes per repeat | peak bytes | RSS KiB |', '|---|---:|---|---:|---:|---:|---:|---:|']
    for case in results:
        for name in LANGUAGES:
            memory = case['storage'][name]
            each = case['summary']['ns']['medians'][name] / case['size'] / case['repeats']
            lines.append(f"| {case['workload']} | {case['size']} | {name} | {each:.3f} | "
                         f"{memory['repeat'].get('requests', '-')} | {memory['repeat']['bytes']} | "
                         f"{memory['two']['peak']} | {memory['two']['rssKiB']} |")
    lines += ['', '| Import | Complete emit-C time, ms |', '|---|---:|']
    lines += [f'| {name} | {value / 1e6:.2f} |' for name, value in imported.items()]
    return '\n'.join(lines) + '\n'


def versions(environment):
    commands = dict(c=['gcc', '--version'], rust=['rustc', '-vV'], swift=['swiftc', '--version'],
                    go=['go', 'version'], cpu=['lscpu'])
    return {name: subprocess.run(command, env=environment, text=True, capture_output=True,
                                 check=True).stdout for name, command in commands.items()}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--fwp', type=Path, required=True)
    parser.add_argument('--source', required=True)
    parser.add_argument('--session', type=int, choices=(1, 2), required=True)
    parser.add_argument('--output', type=Path, required=True)
    parser.add_argument('--check-only', action='store_true',
                        help='build, compare results and count storage without timing')
    options = parser.parse_args()
    assert platform.system() == 'Linux' and os.environ.get('GITHUB_ACTIONS') == 'true'
    head = subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=ROOT, text=True).strip()
    assert head == options.source
    resource.setrlimit(resource.RLIMIT_CORE, (0, 0))
    environment = {key: value for key, value in os.environ.items()
                   if not key.startswith('FWP_') and key not in ('GH_TOKEN', 'GITHUB_TOKEN')}
    environment |= dict(LC_ALL='C', FWP_LTO='0', CC='gcc')
    output = options.output.resolve()
    output.mkdir(parents=True)
    fwp = str(options.fwp.resolve())
    commands, counter = build(output, fwp, environment)
    # The second session visits the workloads in the opposite order.
    cases = CASES if options.session == 1 else CASES[::-1]
    results = []
    for case in cases:
        workload, size, repeats = case
        entry = dict(workload=workload, size=size, repeats=repeats,
                     storage=storage(output, counter, environment, case))
        if options.check_only:
            found = {name: execute([str(output / name), workload, str(size), '2'],
                                   environment)[0].split()[0] for name in LANGUAGES}
            assert len(set(found.values())) == 1, (case, found)
        else:
            entry['checksum'], entry['rows'] = compare(output, environment, case)
            entry['summary'] = summarize(entry['rows'])
        results.append(entry)
        print(json.dumps({key: entry[key] for key in ('workload', 'size', 'storage')}), flush=True)
    if options.check_only:
        return
    results.sort(key=lambda entry: (entry['workload'], entry['size']))
    imported = imports(output, fwp, environment)
    text = report(results, imported)
    print(text)
    (output / 'report.md').write_text(text)
    binaries = {name: hashlib.sha256((output / name).read_bytes()).hexdigest() for name in LANGUAGES}
    evidence = dict(source=head, session=options.session, machine=platform.machine(),
                    versions=versions(environment), commands=commands, binaries=binaries,
                    results=results, imports=imported)
    (output / 'evidence.json').write_text(json.dumps(evidence, indent=1) + '\n')


if __name__ == '__main__':
    main()
