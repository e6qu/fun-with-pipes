#!/usr/bin/env python3
"""Compare programs in fwp, C, Rust, Swift and Go.

The set `science` has the science_peer programs of tests/fixtures, `linear` the
linear_peer ones, `numerical` the numerical_peer ones, `runtime` the runtime_peer
ones, `hash_map` the hash_map_peer ones, `queue` the queue_peer ones and
`collection` the collection_peer ones. The set `programs` has the programs of bench/.

Every program prints the same checksum, or nothing is reported. Each language
has two identical copies; a comparison qualifies only if the medians of both
copies differ by at most 2% for fwp and for the peer. Programs time their own
work with a monotonic clock, without process start and input preparation. The
programs of bench/ and the workload `start`, which does nothing, have the time of
the whole process instead.

Contracts: docs/measurements/science-foundations.md, and linear-algebra.md,
numerical-methods.md, runtime-ownership.md, hash-maps.md, queues.md and
collection-operations.md there.
"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import platform
import re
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
CASES = dict(
    science=(
        ('fill', 1000, 50000), ('fill', 10_000_000, 3),
        ('normal', 1000, 10000), ('normal', 10_000_000, 1),
        ('shuffle', 1000, 20000), ('shuffle', 1_000_000, 10),
        ('summary', 1000, 20000), ('summary', 10_000_000, 3),
    ),
    linear=(
        ('lu', 8, 150_000), ('lu', 64, 5000), ('lu', 512, 15),
        ('eigen', 8, 40000), ('eigen', 64, 500), ('eigen', 256, 8),
        ('svd', 8, 20000), ('svd', 64, 80), ('svd', 256, 1),
        ('fourier', 1024, 5000), ('fourier', 1009, 1200), ('fourier', 1_048_576, 2),
        ('sparse', 1000, 60000), ('sparse', 1_000_000, 30),
    ),
    numerical=(
        ('spline', 1000, 5000), ('spline', 1_000_000, 3),
        ('integral', 100, 8000),
        ('bfgs', 10, 8000), ('bfgs', 100, 30),
        ('fit', 100, 2000), ('fit', 10000, 20),
        ('adaptive', 100, 50), ('rk4', 100, 50), ('stiff', 10000, 5000),
    ),
    runtime=(
        ('tree', 1000, 1000), ('tree', 100_000, 8), ('tree', 1_000_000, 1),
        ('text', 1000, 3000), ('text', 1_000_000, 3),
        ('json', 1000, 500), ('json', 100_000, 4),
        ('parse', 1000, 2000), ('parse', 1_000_000, 2),
        ('words', 1000, 2000), ('words', 1_000_000, 2),
        ('start', 1, 1),
    ),
    hash_map=(
        ('integers', 1000, 50), ('integers', 20000, 50), ('integers', 100_000, 30),
        ('text', 1000, 40), ('text', 20000, 30), ('text', 100_000, 20),
        ('grow', 10000, 150), ('grow', 1_000_000, 1),
        ('collect', 10000, 300), ('collect', 100_000, 30),
    ),
    queue=(
        ('queue', 10, 1_000_000), ('queue', 1000, 10000), ('queue', 1_000_000, 10),
        ('ends', 10000, 1000), ('ends', 1_000_000, 10),
        ('priority', 1000, 2000), ('priority', 1_000_000, 1),
    ),
    collection=(
        ('sum', 1000, 200_000), ('sum', 100_000, 2000), ('any', 100_000, 2000), ('count', 100_000, 2000),
        ('words', 100_000, 400), ('halves', 1000, 100_000), ('halves', 100_000, 1000),
        ('entries', 100_000, 1000), ('filter', 100_000, 100), ('merge', 100_000, 100),
    ),
    programs=tuple((name, 1, 1) for name in (
        'fib', 'loop', 'map', 'pipeline', 'range-set', 'strings', 'text-length')),
)
MODULES = dict(science=('prng', 'special', 'dist', 'stats'), linear=('linear', 'fourier', 'sparse'),
               numerical=('real', 'interpolate', 'integrate', 'root', 'optimize', 'ode'),
               runtime=(), hash_map=('hash-map',), queue=('deque', 'priority-queue'),
               collection=(), programs=())
# Two workloads of fwp: the name, size and repeats of the new one, the name and repeats
# of the one that it replaces, and the limit for the ratio.
REPLACED = dict(
    hash_map=tuple((kind, size, repeats, f'sorted-{kind}', fewer, limit)
                   for kind in ('integers', 'text')
                   for size, repeats, fewer, limit in ((1000, 50, 50, 0.60), (20000, 50, 15, 0.30),
                                                       (100_000, 30, 1, 0.05))),
    queue=(('queue', 10, 1_000_000, 'list', 100_000, 0.50), ('queue', 1000, 10000, 'list', 20, 0.01),
           ('priority', 1000, 2000, 'sorted', 20, 0.03)),
    collection=(('sum', 100_000, 2000, 'fold-sum', 2000, 1.10), ('any', 100_000, 2000, 'loop-any', 2000, 1.10),
                ('count', 100_000, 2000, 'fold-count', 2000, 1.10), ('sum', 100_000, 2000, 'listed-sum', 200, 0.50),
                ('any', 100_000, 2000, 'listed-any', 200, 0.50), ('count', 100_000, 2000, 'listed-count', 200, 0.50),
                ('filter', 100_000, 100, 'listed-filter', 20, 0.70), ('merge', 100_000, 100, 'listed-merge', 1, 0.70)))
# The growth of the time for each element: a workload, two sizes, the operations for each
# element, and the limit for the ratio.
GROWING = dict(
    hash_map=(('grow', 10000, 1_000_000, 2, 8), ('collect', 10000, 100_000, 1, 2)),
    queue=(('queue', 1000, 1_000_000, 1, 3), ('ends', 10000, 1_000_000, 1, 3),
           ('priority', 1000, 1_000_000, 1, 8)),
    collection=())
# Repeats of the same workloads by SciPy, whose functions are written in Python.
SCIPY = {('spline', 1000): 500, ('spline', 1_000_000): 3, ('integral', 100): 30, ('bfgs', 10): 5,
         ('bfgs', 100): 2, ('fit', 100): 100, ('fit', 10000): 10, ('adaptive', 100): 1, ('stiff', 10000): 5}
# The function of BFGS alone, and with its gradient: sizes and repeats of both.
GRADIENTS = ((10, 1_000_000, 30000), (100, 200_000, 4000), (1000, 20000, 400))
# Time per operation as matrices grow past each cache: size and repeats.
GROWTH = ((16, 50000), (32, 10000), (64, 2000), (128, 300), (256, 50), (512, 8), (1024, 1), (2048, 1))
WORKERS = (1, 2, 4)
EXTRA_ROUNDS = 9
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


def processor(chosen):
    """Flags for the instructions that fwp's programs choose on AMD64 when they start."""
    if platform.machine() != 'x86_64' or chosen not in ('linear', 'numerical'):
        return dict(c=[], rust=[], swift=[], go={})
    level = 'x86-64-v3'
    return dict(c=[f'-march={level}'], rust=['-C', f'target-cpu={level}'],
                swift=['-Xcc', f'-march={level}'], go=dict(GOAMD64='v3'))


def invocation(output, role, case):
    """One run of a copy of a program."""
    workload, size, repeats = case
    if case in CASES['programs']:
        return [str(output / workload / role)]
    return [str(output / role), workload, str(size), str(repeats)]


def observe(case, text, wall):
    """The checksum or the whole output, and the time to compare."""
    if case in CASES['programs']:
        return text, wall
    check, elapsed = text.split()
    return check, wall if case[0] == 'start' else int(elapsed)


def compile_all(output, fwp, environment, flags, stem):
    """Two identical copies of one program in every language."""
    output.mkdir(exist_ok=True)
    first = {name: output / name for name in LANGUAGES}
    commands = {
        'fwp': [fwp, 'build', '-O2', f'{stem}.fwp', '-o', first['fwp']],
        'c': ['gcc', '-O2', *flags['c'], '-std=gnu11', '-ffp-contract=off', '-Wall', '-Wextra', '-Werror',
              f'{stem}.c', '-lm', '-o', first['c']],
        'rust': ['rustc', '--edition=2021', '-O', *flags['rust'], '-D', 'warnings',
                 f'{stem}.rs', '-o', first['rust']],
        'swift': ['swiftc', '-O', *flags['swift'], '-warnings-as-errors',
                  f'{stem}.swift', '-lm', '-o', first['swift']],
        'go': ['go', 'build', '-o', first['go'], f'{stem}.go'],
    }
    for name, command in commands.items():
        result = subprocess.run([str(part) for part in command], env=environment, cwd=ROOT,
                                text=True, capture_output=True)
        text = result.stdout + result.stderr
        if result.returncode or 'warning' in text:
            raise SystemExit(f'{name} build failed:\n{text}')
        shutil.copy2(first[name], output / f'{name}-copy')
    return {name: [str(part) for part in command] for name, command in commands.items()}


def build(output, fwp, environment, chosen):
    flags = processor(chosen)
    environment = environment | flags['go']
    source = ROOT / 'tests/fixtures'
    if chosen == 'programs':
        commands = {name: compile_all(output / name, fwp, environment, flags, ROOT / 'bench' / name / 'main')
                    for name, _, _ in CASES[chosen]}
    else:
        commands = compile_all(output, fwp, environment, flags, source / f'{chosen}_peer')
    counter = output / 'allocation_counter.so'
    subprocess.run(['gcc', '-O2', '-shared', '-fPIC', '-Wall', '-Wextra', '-Werror',
                    source / 'allocation_counter.c', '-o', counter], check=True)
    if chosen == 'linear':
        reference = ['gcc', '-O2', *flags['c'], '-std=gnu11', '-Wall', '-Wextra', '-Werror',
                     source / 'linear_reference.c', '-llapack', '-lopenblas', '-lfftw3', '-lm',
                     '-o', output / 'reference']
        subprocess.run(reference, check=True)
        commands['reference'] = [str(part) for part in reference]
    return commands, counter


def storage(output, counter, environment, case):
    """What one more repeat requests, and the peak of a run with two repeats.

    A program of bench/ has no repeats: its whole run counts as one. Its Go version
    does not report its requests.
    """
    workload, size, _ = case
    whole = case in CASES['programs']
    result = {}
    for name in LANGUAGES:
        extra = {'fwp': 'FWP_ALLOC_STATS=1', 'go': 'GO_ALLOCATIONS=1'}.get(name, f'LD_PRELOAD={counter}')
        runs = []
        for repeats in (1, 2):
            program = invocation(output, name, (workload, size, repeats) if not whole else case)
            # A child of this script would inherit Python's own peak memory.
            peak = output / 'rss.txt'
            errors = execute(['/usr/bin/time', '-f', '%M', '-o', str(peak), 'env', extra, *program],
                             environment)[1]
            counts = allocations(name, errors) if name != 'go' or not whole else {}
            runs.append(counts | dict(rssKiB=int(peak.read_text())))
        one, two = runs
        result[name] = dict(one=one, two=two, repeat={
            key: two[key] - (0 if whole else one[key]) for key in ('requests', 'bytes') if key in one})
    return result


def compare(output, environment, case):
    rows = []
    checks = set()
    for number in range(-WARMUPS, ROUNDS):
        for role in order(number, ROLES):
            text, _, wall, usage = execute(invocation(output, role, case), environment)
            check, elapsed = observe(case, text, wall)
            checks.add(check)
            rows.append(dict(round=number, role=role, ns=elapsed, wallNs=wall,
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


def alternating(environment, rows, checked=True):
    """Median time of each named command, which run in alternating order."""
    found, checks = {name: [] for name in rows}, set()
    for number in range(EXTRA_ROUNDS):
        for name in order(number, tuple(rows)):
            *check, elapsed = execute([str(part) for part in rows[name]], environment)[0].split()
            checks.update(check)
            found[name].append(int(elapsed))
    if checked and len(checks) != 1:
        raise SystemExit(f'{rows}: different results: {sorted(checks)}')
    return {name: statistics.median(values) for name, values in found.items()}


def numerical_extras(output, environment, cases):
    """SciPy, and a function with and without its gradient, without identical copies."""
    environment = environment | dict(OPENBLAS_NUM_THREADS='1')
    script = ROOT / 'tests/fixtures/numerical_reference.py'
    libraries, gradients = [], []
    for workload, size, repeats in cases:
        if (workload, size) in SCIPY:
            fewer = SCIPY[workload, size]
            found = alternating(environment, {
                'fwp': (output / 'fwp', workload, size, repeats),
                'scipy': ('/usr/bin/python3', script, workload, size, fewer)})
            libraries.append(dict(workload=workload, size=size,
                                  ns=dict(fwp=found['fwp'] / repeats, scipy=found['scipy'] / fewer)))
    for size, values, slopes in GRADIENTS:
        found = alternating(environment, {
            'value': (output / 'fwp', 'value', size, values),
            'gradient': (output / 'fwp', 'gradient', size, slopes)}, checked=False)
        gradients.append(dict(size=size, ns=dict(value=found['value'] / values,
                                                 gradient=found['gradient'] / slopes)))
    return dict(libraries=libraries, gradients=gradients)


def numerical_report(found):
    lines = ['', '| Workload | Size | fwp, us | SciPy, us | fwp / SciPy |', '|---|---:|---:|---:|---:|']
    for row in found['libraries']:
        ours, theirs = (row['ns'][name] / 1000 for name in ('fwp', 'scipy'))
        lines.append(f"| {row['workload']} | {row['size']} | {ours:.2f} | {theirs:.2f} | {ours / theirs:.4f} |")
    lines += ['', '| Variables | Function, ns | With its gradient, ns | Ratio |', '|---:|---:|---:|---:|']
    for row in found['gradients']:
        value, gradient = (row['ns'][name] for name in ('value', 'gradient'))
        lines.append(f"| {row['size']} | {value:.1f} | {gradient:.1f} | {gradient / value:.1f} |")
    return '\n'.join(lines) + '\n'


def collection_extras(output, environment, results, chosen):
    """A new collection against the one that it replaces, both in fwp with identical copies,
    and the growth of the time for each element, from the comparison with the peers."""
    replaced, growth = [], []
    for workload, size, repeats, older, fewer, limit in REPLACED[chosen]:
        commands = {'new': (workload, repeats), 'old': (older, fewer)}
        roles = tuple(name + copy for copy in ('', '-copy') for name in commands)
        times = {role: [] for role in roles}
        for number in range(-WARMUPS, ROUNDS):
            for role in order(number, roles):
                program, count = commands[role.removesuffix('-copy')]
                path = output / ('fwp-copy' if role.endswith('-copy') else 'fwp')
                text = execute([str(path), program, str(size), str(count)], environment)[0]
                if number >= 0:
                    times[role].append(int(text.split()[1]) / count)
        medians = {role: statistics.median(values) for role, values in times.items()}
        copies = {name: max(medians[name], medians[name + '-copy'])
                  / min(medians[name], medians[name + '-copy']) for name in commands}
        both = {name: (medians[name] + medians[name + '-copy']) / 2 for name in commands}
        peaks, checks = {}, set()
        for name, (program, _) in commands.items():
            found, errors = execute(['env', 'FWP_ALLOC_STATS=1', str(output / 'fwp'), program, str(size), '1'],
                                    environment)[:2]
            checks.add(found.split()[0])
            peaks[name] = allocations('fwp', errors)['peak']
        assert len(checks) == 1, (workload, older, size, checks)
        replaced.append(dict(workload=workload, old=older, size=size, ns=both, copies=copies, limit=limit,
                             rows=times, peak=peaks, ratio=both['new'] / both['old'],
                             qualified=max(copies.values()) <= 1.02))
    for workload, small, large, operations, limit in GROWING[chosen]:
        each = {}
        for case in results:
            if case['workload'] == workload:
                medians = case['summary']['ns']['medians']
                each[case['size']] = ((medians['fwp'] + medians['fwp-copy']) / 2
                                      / case['repeats'] / case['size'] / operations)
        growth.append(dict(workload=workload, sizes=[small, large], small=each[small], large=each[large],
                           ratio=each[large] / each[small], limit=limit))
    return dict(replaced=replaced, growth=growth)


def collection_report(found):
    lines = ['', '| New | Old | Size | new, us | old, us | ratio | limit | peak bytes, new / old |',
             '|---|---|---:|---:|---:|---:|---:|---:|']
    for row in found['replaced']:
        note = '' if row['qualified'] else ' (not qualified)'
        lines.append(f"| {row['workload']} | {row['old']} | {row['size']} | {row['ns']['new'] / 1000:.2f} | "
                     f"{row['ns']['old'] / 1000:.2f} | {row['ratio']:.4f}{note} | {row['limit']} | "
                     f"{row['peak']['new']} / {row['peak']['old']} |")
    if not found['growth']:
        return '\n'.join(lines) + '\n'
    lines += ['', '| Workload | Sizes | ns each, small | ns each, large | ratio | limit |',
              '|---|---:|---:|---:|---:|---:|']
    for row in found['growth']:
        lines.append(f"| {row['workload']} | {row['sizes'][0]}, {row['sizes'][1]} | {row['small']:.2f} | "
                     f"{row['large']:.2f} | {row['ratio']:.2f} | {row['limit']} |")
    return '\n'.join(lines) + '\n'


def extras(output, environment, cases):
    """Reference libraries, growing matrices and workers, without identical copies."""
    def times(rows):
        return alternating(environment, rows)

    environment = environment | dict(OPENBLAS_NUM_THREADS='1')
    libraries, growth, workers = [], [], []
    for workload, size, repeats in cases:
        if workload != 'sparse':
            found = times({name: (output / name, workload, size, repeats) for name in ('fwp', 'reference')})
            libraries.append(dict(workload=workload, size=size, repeats=repeats, ns=found))
        else:
            rows = {'serial': (output / 'fwp', 'sparse', size, repeats)}
            rows |= {str(n): (output / 'fwp', f'sparse-{n}', size, repeats) for n in WORKERS}
            workers.append(dict(size=size, repeats=repeats, ns=times(rows)))
    for size, repeats in GROWTH:
        found = times({name: (output / name, 'lu', size, repeats) for name in ('fwp', 'c')})
        growth.append(dict(size=size, repeats=repeats, ns=found))
    return dict(libraries=libraries, growth=growth, workers=workers)


def extra_report(found):
    lines = ['', '| Workload | Size | fwp, us | LAPACK or FFTW, us | fwp / library |', '|---|---:|---:|---:|---:|']
    for row in found['libraries']:
        ours, theirs = (row['ns'][name] / row['repeats'] / 1000 for name in ('fwp', 'reference'))
        lines.append(f"| {row['workload']} | {row['size']} | {ours:.2f} | {theirs:.2f} | {ours / theirs:.2f} |")
    lines += ['', '| LU size | matrix KiB | fwp, ns per multiplication | C |', '|---:|---:|---:|---:|']
    for row in found['growth']:
        n = row['size']
        # Elimination and both triangular solutions.
        count = ((n - 1) * n * (2 * n - 1) // 6 + n * (n - 1)) * row['repeats']
        lines.append(f"| {n} | {n * n * 8 // 1024} | " + ' | '.join(
            f"{row['ns'][name] / count:.3f}" for name in ('fwp', 'c')) + ' |')
    names = ('serial', *map(str, WORKERS))
    lines += ['', '| Sparse size | ' + ' | '.join(['apply, us', *(f'{n} workers' for n in WORKERS)]) + ' |',
              '|---:|---:|---:|---:|---:|']
    for row in found['workers']:
        lines.append(f"| {row['size']} | " + ' | '.join(
            f"{row['ns'][name] / row['repeats'] / 1000:.2f}" for name in names) + ' |')
    return '\n'.join(lines) + '\n'


def vectors(output):
    """The packed and single F64 multiplications in the disassembly of each function."""
    packed = re.compile(r'\bv?mulpd\b|\bfmul\s+v\d+\.2d')
    single = re.compile(r'\bv?mulsd\b|\bfmul\s+d\d+')
    text = subprocess.run(['objdump', '-d', '--no-show-raw-insn', output / 'fwp'], check=True,
                          text=True, capture_output=True).stdout
    found, name = {}, ''
    for line in text.splitlines():
        if line.endswith('>:'):
            name = line.split('<')[1][:-2]
        elif packed.search(line) or single.search(line):
            counts = found.setdefault(name, dict(packed=0, single=0))
            counts['packed' if packed.search(line) else 'single'] += 1
    return found


def imports(output, fwp, environment, modules):
    """Complete emit-C time of a trivial program that imports one module or none."""
    names = ('none', 'none-copy', *modules)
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
                         f"{memory['repeat'].get('requests', '-')} | {memory['repeat'].get('bytes', '-')} | "
                         f"{memory['two'].get('peak', '-')} | {memory['two']['rssKiB']} |")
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
    parser.add_argument('--set', choices=tuple(CASES), default='science')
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
    commands, counter = build(output, fwp, environment, options.set)
    # The second session visits the workloads in the opposite order.
    cases = CASES[options.set]
    if options.session == 2:
        cases = cases[::-1]
    results = []
    for case in cases:
        workload, size, repeats = case
        entry = dict(workload=workload, size=size, repeats=repeats,
                     storage=storage(output, counter, environment, case))
        if options.check_only:
            twice = case if options.set == 'programs' else (workload, size, 2)
            found = {name: observe(twice, execute(invocation(output, name, twice), environment)[0], 0)[0]
                     for name in LANGUAGES}
            assert len(set(found.values())) == 1, (case, found)
        else:
            entry['checksum'], entry['rows'] = compare(output, environment, case)
            entry['summary'] = summarize(entry['rows'])
        results.append(entry)
        print(json.dumps({key: entry[key] for key in ('workload', 'size', 'storage')}), flush=True)
    if options.check_only:
        return
    results.sort(key=lambda entry: (entry['workload'], entry['size']))
    imported = imports(output, fwp, environment, MODULES[options.set])
    text = report(results, imported)
    evidence = dict(source=head, session=options.session, machine=platform.machine(),
                    versions=versions(environment), commands=commands, results=results, imports=imported)

    def save():
        print(text, flush=True)
        (output / 'report.md').write_text(text)
        (output / 'evidence.json').write_text(json.dumps(evidence, indent=1) + '\n')

    folders = [name for name, _, _ in cases] if options.set == 'programs' else ['.']
    evidence['binaries'] = {str(Path(folder, name)): hashlib.sha256((output / folder / name).read_bytes()).hexdigest()
                            for folder in sorted(folders) for name in LANGUAGES}
    save()
    if options.set == 'linear':
        more = extras(output, environment, CASES[options.set]) | dict(vectors=vectors(output))
        text += extra_report(more)
        evidence |= more
        save()
    elif options.set in REPLACED:
        more = collection_extras(output, environment, results, options.set)
        text += collection_report(more)
        evidence |= more
        save()
    elif options.set == 'numerical':
        more = numerical_extras(output, environment, CASES[options.set])
        text += numerical_report(more)
        evidence |= more
        evidence['versions']['scipy'] = subprocess.check_output(
            ['/usr/bin/python3', '-c', 'import scipy, numpy, sys; print(scipy.__version__, numpy.__version__, sys.version)'],
            text=True)
        save()


if __name__ == '__main__':
    main()
