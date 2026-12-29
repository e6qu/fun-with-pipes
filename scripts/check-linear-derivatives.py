#!/usr/bin/env python3
"""Check derivatives of matrix routines against docs/measurements/linear-algebra.md.

    check-linear-derivatives.py [--report FILE] [--largest ROWS] -- COMMAND...
    check-linear-derivatives.py --self-test

COMMAND runs tests/fixtures/linear_derivatives.fwp. The exact derivatives come
from formulas in 100-digit arithmetic. The relative difference is that of a whole
result: the norm of the error over the norm of the exact derivative, or the norm of
the error itself where the exact derivative is zero. Every result is also damaged
on purpose, and the check of the damaged result must fail. The
self-test compares the formulas with differences over a step of 1e-30.
"""
import argparse
import random
import struct
import subprocess
import sys
from decimal import Decimal, getcontext
from operator import mul

getcontext().prec = 100
SIZES = (1, 2, 3, 8, 33, 100)
SEEDS = (20261229, 10)
LIMIT = Decimal("1e-12")
ZERO, ONE = Decimal(0), Decimal(1)


def bits(x):
    return struct.unpack("<Q", struct.pack("<d", x))[0]


def number(word):
    return struct.unpack("<d", struct.pack("<Q", int(word)))[0]


def shaped(rows, cols, xs):
    assert len(xs) == rows * cols, "wrong number of elements"
    return [[Decimal(x) for x in xs[i * cols:(i + 1) * cols]] for i in range(rows)]


def turned(a):
    return [list(column) for column in zip(*a)]


def times(a, b):
    columns = turned(b)
    return [[sum(map(mul, row, column)) for column in columns] for row in a]


def plus(a, b, factor=ONE):
    return [[x + factor * y for x, y in zip(p, q)] for p, q in zip(a, b)]


def norm(a):
    return sum(x * x for row in a for x in row).sqrt()


def inverse_and_determinant(a):
    n = len(a)
    rows = [list(row) + [ONE if i == j else ZERO for j in range(n)] for i, row in enumerate(a)]
    determinant = ONE
    for k in range(n):
        p = max(range(k, n), key=lambda i: abs(rows[i][k]))
        if p != k:
            rows[k], rows[p], determinant = rows[p], rows[k], -determinant
        pivot = rows[k][k]
        determinant *= pivot
        rows[k] = [x / pivot for x in rows[k]]
        for i in range(n):
            if i != k and rows[i][k]:
                factor = rows[i][k]
                rows[i] = [x - factor * y for x, y in zip(rows[i], rows[k])]
    return [row[n:] for row in rows], determinant


def triangle(a):
    """The lower triangular factor of a positive definite matrix."""
    low = [[ZERO] * len(a) for _ in a]
    for i in range(len(a)):
        for j in range(i + 1):
            rest = a[i][j] - sum(map(mul, low[i][:j], low[j][:j]))
            low[i][j] = rest.sqrt() if i == j else rest / low[j][j]
    return low


def triangle_slope(low, da):
    """How that factor changes when its matrix changes by `da`."""
    back = inverse_and_determinant(low)[0]
    middle = times(times(back, da), turned(back))
    half = [[x if j < i else x / 2 if i == j else ZERO for j, x in enumerate(row)] for i, row in enumerate(middle)]
    return times(low, half)


def condition_bound(a, back):
    """At least the condition number in the 2-norm."""
    def largest(m):
        return max(sum(map(abs, row)) for row in m)
    return (largest(a) * largest(back) * largest(turned(a)) * largest(turned(back))).sqrt()


def upper_slope(a, da):
    """R with a positive diagonal, for A = QR, and its derivative."""
    gram = times(turned(a), a)
    cross = times(turned(a), da)
    low = triangle(gram)
    return turned(low), turned(triangle_slope(low, plus(cross, turned(cross))))


def values(routine, a, b):
    """The exact results themselves, for the self-test."""
    if routine == "cholesky":
        return [triangle(a)]
    if routine == "lu":
        back, determinant = inverse_and_determinant(a)
        return [times(back, b), [[determinant]], back]
    r = turned(triangle(times(turned(a), a)))
    back = inverse_and_determinant(r)[0]
    q = times(a, back)
    return [q, r, times(back, times(turned(q), b))]


def slopes(routine, a, b, da, db):
    """The exact derivatives, and a bound of the condition number."""
    if routine == "cholesky":
        return [triangle_slope(triangle(a), da)], condition_bound(a, inverse_and_determinant(a)[0])
    if routine == "lu":
        back, determinant = inverse_and_determinant(a)
        moved = times(back, da)
        x = times(back, b)
        trace = sum(moved[i][i] for i in range(len(a)))
        found = [times(back, plus(db, times(da, x), -ONE)), [[determinant * trace]],
                 [[-x for x in row] for row in times(moved, back)]]
        return found, condition_bound(a, back)
    r, dr = upper_slope(a, da)
    back = inverse_and_determinant(r)[0]
    q = times(a, back)
    dq = times(plus(da, times(q, dr), -ONE), back)
    x = times(back, times(turned(q), b))
    moved = plus(times(turned(dq), b), times(turned(q), db))
    dx = times(back, plus(moved, times(dr, x), -ONE))
    return [dq, dr, dx], condition_bound(r, back)


def cases(numbers):
    """Matrices with a condition below 100, as routine, name, rows, cols and flat
    numbers. The stretched ones have columns that differ in size."""
    for n, stretch in ((n, stretch) for n in SIZES for stretch in ((0, 24) if n > 1 else (0,))):
        wider = [1 + stretch * j / max(1, n - 1) for j in range(n)]
        for seed, other in zip(SEEDS, reversed(SEEDS)):
            name = f"stretched-{seed}" if stretch else f"random-{seed}"
            for rows in sorted({n, n // 2 + n + 1}):
                xs, ds = numbers(seed, rows * n + rows), numbers(other, rows * n + rows)
                a = [(x + n * (i // n == i % n)) * wider[i % n] for i, x in enumerate(xs[:rows * n])]
                if rows == n:
                    yield "lu", name, n, n, a, xs[rows * n:], ds[:rows * n], ds[rows * n:]
                    root = [w ** 0.5 for w in wider]
                    even = [x + n * (i // n == i % n) for i, x in enumerate(xs[:n * n])]
                    pairs = [((even[i * n + j] + even[j * n + i]) * (root[i] * root[j]), ds[i * n + j] + ds[j * n + i]) for i in range(n) for j in range(n)]
                    yield "cholesky", name, n, n, [p for p, _ in pairs], [], [d for _, d in pairs], []
                yield "qr", name, rows, n, a, xs[rows * n:], ds[:rows * n], ds[rows * n:]


def signed(exact, q_slope, r_slope, q, r):
    """Q and R of the library can have opposite signs in each row of R."""
    signs = []
    for k in range(len(r)):
        together = sum(map(mul, r_slope[k], r[k])) + sum(row[k] * other[k] for row, other in zip(q_slope, q))
        signs.append(ONE if together >= 0 else -ONE)
    exact[0] = [[s * x for s, x in zip(signs, row)] for row in q_slope]
    exact[1] = [[s * x for x in row] for s, row in zip(signs, r_slope)]


def scale(exact):
    """The norm, or 1 for a zero that 100 digits leave as a tiny remainder."""
    size = norm(exact)
    return size if size > Decimal("1e-80") else ONE


def difference(found, exact):
    return norm(plus(found, exact, -ONE)) / scale(exact)


NAMES = {"lu": ("solution", "determinant", "inverse"), "cholesky": ("triangle",), "qr": ("q", "r", "nearest solution")}


def run(answer, largest):
    known = {}

    def numbers(seed, count):
        if (seed, count) not in known:
            line = answer([f"numbers {seed} {count}"])[0]
            known[seed, count] = [number(w) for w in line.split(";")[0].split()]
        return known[seed, count]

    every = [case for case in cases(numbers) if max(case[2:4]) <= largest]
    lines = answer([" ".join(map(str, [case[0], *case[2:4], *(bits(x) for part in case[4:] for x in part)])) for case in every])
    assert len(lines) == len(every), f"{len(lines)} results for {len(every)} cases"
    worst, problems, controls, condition = {}, [], 0, ZERO
    for (routine, name, rows, cols, *flat), line in zip(every, lines):
        label = f"{routine} {name} {rows}x{cols}"
        a, b = shaped(rows, cols, flat[0]), [[Decimal(x)] for x in flat[1]]
        da, db = shaped(rows, cols, flat[2]), [[Decimal(x)] for x in flat[3]]
        exact, bound = slopes(routine, a, b, da, db)
        condition = max(condition, bound)
        if bound >= 100:
            problems.append(f"{label}: condition {float(bound):.3g} is outside the contract")
        parts = [[number(w) for w in part.split()] for part in line.split(";")[:-1]]
        if len(parts) != len(exact):
            problems.append(f"{label}: {len(parts)} parts")
            continue
        found = [shaped(len(e), len(e[0]), part) for e, part in zip(exact, parts)]
        if routine == "qr":
            signed(exact, exact[0], exact[1], found[0], found[1])
        for name, f, e in zip(NAMES[routine], found, exact):
            share = difference(f, e)
            key = routine, name
            worst[key] = max(worst.get(key, (-ONE, "")), (share, label))
            if share > LIMIT:
                problems.append(f"{label}: {name} differs by {float(share):.3g}, limit {float(LIMIT):.3g}")
            i, j = max(((i, j) for i in range(len(f)) for j in range(len(f[0]))), key=lambda at: abs(f[at[0]][at[1]]))
            controls += 1
            f[i][j] += scale(e) * 3 * LIMIT
            if difference(f, e) <= LIMIT:
                problems.append(f"{label}: damage to {name} was not noticed")
    report = [f"{len(every)} cases, {controls} damaged results, condition at most {float(condition):.1f}"]
    for (routine, name), (share, label) in sorted(worst.items()):
        report.append(f"{routine} {name}: at most {float(share):.3g}, limit {float(LIMIT):.0e} ({label})")
    return report, problems


def self_test():
    """The formulas against central differences of the exact results."""
    source, step, problems, count = random.Random(1), Decimal("1e-30"), [], 0

    def numbers(_, wanted):
        return [source.random() for _ in range(wanted)]

    for routine, _, rows, cols, *flat in cases(numbers):
        if rows > 12:
            continue
        a, b = shaped(rows, cols, flat[0]), [[Decimal(x)] for x in flat[1]]
        da, db = shaped(rows, cols, flat[2]), [[Decimal(x)] for x in flat[3]]
        exact, _ = slopes(routine, a, b, da, db)
        after = values(routine, plus(a, da, step), plus(b, db, step))
        before = values(routine, plus(a, da, -step), plus(b, db, -step))
        for name, e, x, y in zip(NAMES[routine], exact, after, before):
            count += 1
            slope = [[p / (2 * step) for p in row] for row in plus(x, y, -ONE)]
            if difference(slope, e) > Decimal("1e-50") and norm(plus(slope, e, -ONE)) > Decimal("1e-50"):
                problems.append(f"{routine} {rows}x{cols}: formula for {name} is wrong")
    return [f"{count} formulas agree with differences"] if not problems else [], problems


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--self-test", action="store_true")
    parser.add_argument("--report")
    parser.add_argument("--largest", type=int, default=2 * max(SIZES))
    parser.add_argument("command", nargs="*")
    options = parser.parse_args()
    if options.self_test == bool(options.command):
        parser.error("give either --self-test or a command")

    def answer(lines):
        done = subprocess.run(options.command, input="\n".join(lines) + "\n", text=True, stdout=subprocess.PIPE, check=True)
        return done.stdout.splitlines()

    report, problems = self_test() if options.self_test else run(answer, options.largest)
    text = "\n".join(report + problems) + "\n"
    print(text, end="")
    if options.report:
        with open(options.report, "w", encoding="utf-8") as out:
            out.write(text)
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
