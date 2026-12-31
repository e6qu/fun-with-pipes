"""Check the products and solvers of `lib/sparse.fwp` with exact arithmetic.

    check-sparse-accuracy.py [--report FILE] [--largest N] [--same-as PROGRAM] -- COMMAND...
    check-sparse-accuracy.py --self-test

The command is a build of tests/fixtures/sparse_accuracy.fwp, or the interpreter
running it. It reads one line for each case and prints the encodings of the result.
For the solvers, docs/measurements/linear-algebra.md limits the difference between
the reported and the exact residual. The solvers must also meet their tolerance
where that is expected, and say truthfully whether they did. A tolerance below the
rounding error of `a x` itself, as limited here for products, need not be met. That contract has no
limit for products. Here the error of each element is at most (c + 2) u times the
sum of the sizes of its products, where the row has c entries.

Every case also gets a damaged result, which must fail.
"""

import argparse
import math
import random
import struct
import subprocess
import sys
from fractions import Fraction

UNITS = {"F32": Fraction(1, 2**24), "F64": Fraction(1, 2**53), "F128": Fraction(1, 2**113)}
TOLERANCES = {"F32": 1e-5, "F64": 1e-12, "F128": 1e-25}
SOLVERS = ("cg", "cg-jacobi", "gmres", "gmres-jacobi")


def encode(kind, x):
    number, word = ("<f", "<I") if kind == "F32" else ("<d", "<Q")
    return struct.unpack(word, struct.pack(number, x))[0]


def decode(kind, bits):
    number, word = ("<f", "<I") if kind == "F32" else ("<d", "<Q")
    return struct.unpack(number, struct.pack(word, bits))[0]


def rounded(kind, x):
    return decode(kind, encode(kind, x))


def root(x):
    """The square root of a fraction, to about 60 digits."""
    if x == 0:
        return Fraction(0)
    shift = max(0, 420 - x.numerator.bit_length() + x.denominator.bit_length())
    shift += shift % 2
    return Fraction(math.isqrt((x.numerator << shift) // x.denominator), 1 << shift // 2)


def norm(xs):
    return root(sum((x * x for x in xs), Fraction(0)))


class Case:
    def __init__(self, routine, kind, name, shape, entries, vector, restart=1, steps=0, tolerance=0.0, expected=None):
        self.routine, self.kind, self.name, self.shape = routine, kind, name, shape
        self.entries = [(i, j, rounded(kind, x)) for i, j, x in entries]
        self.vector = [rounded(kind, x) for x in vector]
        self.restart, self.steps, self.expected = restart, steps, expected
        self.tolerance = rounded(kind, tolerance)

    def label(self):
        return f"{self.routine} {self.kind} {self.name} {self.shape[0]}x{self.shape[1]}"

    def line(self):
        words = [self.routine, self.kind, *self.shape, self.restart, self.steps, len(self.entries)]
        words += [i for i, _, _ in self.entries] + [j for _, j, _ in self.entries]
        words += [encode(self.kind, x) for x in (*(x for _, _, x in self.entries), self.tolerance, *self.vector)]
        return " ".join(map(str, words))

    def applied(self, xs):
        """The exact product, and for each row its entries and the sum of their sizes."""
        turned = self.routine == "transposed"
        rows = self.shape[1] if turned else self.shape[0]
        out, sizes, counts = [Fraction(0)] * rows, [Fraction(0)] * rows, [0] * rows
        for i, j, x in self.entries:
            if turned:
                i, j = j, i
            term = Fraction(x) * xs[j]
            out[i] += term
            sizes[i] += abs(term)
            counts[i] += 1
        return out, sizes, counts


def grid(side):
    """Second differences on a square grid."""
    entries = []
    for i in range(side * side):
        entries.append((i, i, 4.0))
        if i % side:
            entries.append((i, i - 1, -1.0))
        if (i + 1) % side:
            entries.append((i, i + 1, -1.0))
        if i >= side:
            entries.append((i, i - side, -1.0))
        if i + side < side * side:
            entries.append((i, i + side, -1.0))
    return entries


def line_differences(n, before=-1.0, after=-1.0):
    entries = [(i, i, 2.0) for i in range(n)]
    entries += [(i + 1, i, before) for i in range(n - 1)] + [(i, i + 1, after) for i in range(n - 1)]
    return entries


def scattered(source, n, symmetric):
    """Random entries with a larger diagonal, so that the matrix is well conditioned."""
    places = {}
    for i in range(n):
        for _ in range(3):
            j = source.randrange(n)
            if i != j:
                x = source.random() - 0.5
                places[i, j] = x
                if symmetric:
                    places[j, i] = x
    sums = [0.0] * n
    for (i, _), x in places.items():
        sums[i] += abs(x)
    return [(i, j, x) for (i, j), x in places.items()] + [(i, i, 1.0 + sums[i]) for i in range(n)]


def scaled(entries, factors):
    return [(i, j, x * factors[i] * factors[j]) for i, j, x in entries]


def solver_cases(kind, source, largest):
    tolerance = TOLERANCES[kind]

    def case(routine, name, entries, b, restart, steps, wanted, limit=tolerance):
        return Case(routine, kind, name, (len(b), len(b)), entries, b, restart, steps, limit, wanted)

    symmetric = [(f"grid", side * side, grid(side)) for side in (1, 2, 3, 6, 10)]
    symmetric += [("line", n, line_differences(n)) for n in (1, 2, 3, 8, 33, 100)]
    symmetric += [("scattered", n, scattered(source, n, True)) for n in (1, 2, 3, 8, 33, 100)]
    general = [("drift", n, line_differences(n, -1.75, -0.25)) for n in (1, 2, 3, 8, 33, 100)]
    general += [("uneven", n, scattered(source, n, False)) for n in (1, 2, 3, 8, 33, 100)]
    reach = 2.0 ** (40 if kind == "F32" else 400)
    for name, n, entries in symmetric + general:
        if n > largest:
            continue
        b = [source.random() - 0.5 for _ in range(n)]
        for routine in SOLVERS:
            if routine.startswith("cg") and (name, n, entries) in general:
                continue
            # Enough steps to finish, a restart on the way, and too few steps.
            yield case(routine, name, entries, b, n, 10 * n + 20, True)
            if routine.startswith("gmres") and name in ("scattered", "uneven"):
                yield case(routine, name + "-restarted", entries, b, 5, 40 * n + 20, True)
            if n >= 33:
                yield case(routine, name + "-stopped", entries, b, 5, 7, False)
            for size, factor in (("large", reach), ("small", 1 / reach)):
                yield case(routine, f"{name}-{size}", entries, [x * factor for x in b], n, 10 * n + 20, True)
    for n in (3, 33):
        if n > largest:
            continue
        b = [source.random() - 0.5 for _ in range(n)]
        # Dividing by the diagonal repairs very different sizes of rows.
        factors = [2.0 ** source.randrange(-8, 9) for _ in range(n)]
        yield case("cg-jacobi", "badly-scaled", scaled(line_differences(n), factors), [x * f for x, f in zip(b, factors)], n, 60 * n, None)
        for routine in ("cg", "gmres"):
            yield case(routine, "zero", [], b, n, 50, False)
            yield case(routine, "no-steps", line_differences(n), b, n, 0, False)
            yield case(routine, "zero-right-side", line_differences(n), [0.0] * n, n, 50, True)
            yield case(routine, "zero-tolerance", line_differences(n), b, n, 4 * n, None, 0.0)
        # Neither positive nor negative definite, and singular ones.
        yield case("cg", "indefinite", [(i, i, (-1.0) ** i * (i + 1)) for i in range(n)], b, n, 50, None)
        yield case("gmres", "indefinite", [(i, i, (-1.0) ** i * (i % 5 + 1)) for i in range(n)], b, n, 50, True)
        yield case("gmres", "rotation", [(i, (i + 1) % n, 1.0) for i in range(n)], b, n, 2 * n + 2, True)
        yield case("gmres", "rotation-stuck", [(i, (i + 1) % n, 1.0) for i in range(n)], [1.0] + [0.0] * (n - 1), 2, 500, False)
        yield case("gmres", "singular", [(i, i, float(i > 0)) for i in range(n)], b, n, 50, False)
        # Entries near the largest numbers, whose squares are too large.
        huge = 2.0 ** (90 if kind == "F32" else 900)
        yield case("gmres", "huge-matrix", [(i, j, x * huge) for i, j, x in line_differences(n, -1.75, -0.25)], b, n, 10 * n, True)
        yield case("cg", "huge-matrix", [(i, j, x * huge) for i, j, x in line_differences(n)], b, n, 10 * n + 20, True)


def cases(kinds, largest):
    for kind in kinds:
        source = random.Random(20261229)
        for routine in ("product", "transposed"):
            for m, n, count in ((0, 0, 0), (0, 3, 0), (3, 0, 0), (1, 1, 1), (1, 1, 5), (3, 5, 0), (4, 4, 9), (7, 3, 40), (33, 50, 200), (100, 100, 700)):
                # Many entries share a place, and some rows have none.
                entries = [(source.randrange(m), source.randrange(n), source.random() - 0.5) for _ in range(count)]
                vector = [source.random() - 0.5 for _ in range(m if routine == "transposed" else n)]
                yield Case(routine, kind, "random", (m, n), entries, vector)
        yield from solver_cases(kind, source, largest)


def read(case, line):
    """The exact numbers of a result, and for solvers the steps and the flag."""
    words = [int(word) for word in line.split()]
    width = 3 if case.kind == "F128" else 1

    def numbers(part):
        assert len(part) % width == 0, f"{case.label()}: {len(part)} words"
        found = [decode(case.kind, bits) for bits in part]
        if not all(map(math.isfinite, found)):
            return None
        return [sum(map(Fraction, found[i:i + width])) for i in range(0, len(found), width)]

    if case.routine not in SOLVERS:
        return numbers(words), None, None, None
    x, (steps, met), residual = words[:-width - 2], words[-width - 2:-width], words[-width:]
    residual = numbers(residual)
    return numbers(x), steps, met, residual and residual[0]


def product_share(case, exact, found):
    out, sizes, counts = exact
    worst = Fraction(0)
    for want, total, count, got in zip(out, sizes, counts, found, strict=True):
        limit = (count + 2) * UNITS[case.kind] * total
        if want != got:
            worst = max(worst, abs(want - got) / limit) if limit else math.inf
    return worst


def residual_share(case, exact, reported):
    """The error of the reported residual as a share of its limit."""
    residual, limit = exact
    error = abs(reported - residual)
    # The exact residual itself has a rounded root.
    if error <= Fraction(1, 10**50):
        return Fraction(0)
    return error / limit if limit else math.inf


def exact_residual(case, x):
    b = [Fraction(value) for value in case.vector]
    whole = norm(b)
    if whole == 0:
        return (Fraction(0) if not any(x) else math.inf), Fraction(0)
    out, _, _ = case.applied(x)
    places = {}
    for i, j, value in case.entries:
        places[i, j] = places.get((i, j), 0) + Fraction(value)
    limit = 100 * len(b) * UNITS[case.kind] * norm(places.values()) * norm(x) / whole
    return norm([p - q for p, q in zip(b, out)]) / whole, limit


def rounding(case, x):
    """The largest error that computing `a x` may add to the reported residual."""
    _, sizes, counts = case.applied(x)
    errors = [(count + 2) * UNITS[case.kind] * total for total, count in zip(sizes, counts)]
    return norm(errors) / norm([Fraction(value) for value in case.vector])


def check(every, lines):
    assert len(lines) == len(every), f"{len(lines)} results for {len(every)} cases"
    worst, problems = {}, []
    for case, line in zip(every, lines):
        found, steps, met, reported = read(case, line)

        def problem(text):
            problems.append(f"{case.label()} {case.name}: {text}")

        solver = case.routine in SOLVERS
        length = case.shape[1] if case.routine == "transposed" else case.shape[0]
        if found is None or solver and reported is None:
            problem("a result is not finite")
            continue
        if len(found) != length:
            problem(f"{len(found)} numbers instead of {length}")
            continue
        if solver:
            exact = exact_residual(case, found)
            value = residual_share(case, exact, reported)
            if not 0 <= steps <= case.steps:
                problem(f"{steps} steps of {case.steps}")
            if met != (reported <= Fraction(case.tolerance)):
                problem(f"the flag is {met} for a residual of {float(reported):.3g}")
            wanted = case.expected
            if wanted and not met and reported <= rounding(case, found):
                wanted = False
            if wanted is not None and met != wanted:
                problem(f"the tolerance was {'' if met else 'not '}met after {steps} steps; the residual is {float(reported):.3g}")
            damaged = residual_share(case, exact, reported + 4 * exact[1] + Fraction(1, 10**40))
        else:
            exact = case.applied([Fraction(x) for x in case.vector])
            value = product_share(case, exact, found)
            damaged = math.inf
            if found:
                at = max(range(length), key=lambda i: exact[1][i])
                found[at] += 4 * (exact[2][at] + 2) * UNITS[case.kind] * exact[1][at] or 1
                damaged = product_share(case, exact, found)
        if not value <= 1:
            problem(f"{float(value):.3g} of the limit")
        if damaged <= 1:
            problem("damage was not noticed")
        key = case.routine, case.kind
        worst[key] = max(worst.get(key, (-1.0, "")), (float(value), case.label()))
    report = [f"{len(every)} cases, each damaged once"]
    for (routine, kind), (value, label) in sorted(worst.items()):
        report.append(f"{routine} {kind}: at most {value:.3f} of the limit ({label})")
    return report, problems


# ------------------------------------------------------------- self-test


def model(case):
    """The same methods in plain Python, for F64 only."""
    def norm_of(xs):
        return math.hypot(*xs)

    places = {}
    for i, j, x in case.entries:
        places[i, j] = places.get((i, j), 0.0) + x
    if case.routine == "transposed":
        places = {(j, i): x for (i, j), x in places.items()}
    rows = {}
    for (i, j), x in sorted(places.items()):
        rows.setdefault(i, []).append((j, x))

    def product(xs, length):
        out = [0.0] * length
        for i, row in rows.items():
            for j, x in row:
                out[i] += x * xs[j]
        return out

    if case.routine not in SOLVERS:
        return product(case.vector, case.shape[1] if case.routine == "transposed" else case.shape[0])
    n = len(case.vector)
    largest = max(map(abs, case.vector), default=0.0)
    power = 1.0
    while largest > power:
        power += power
    while largest and power * 0.5 > largest:
        power *= 0.5
    b = [x / power for x in case.vector]
    whole = norm_of(b)
    if not whole > 0:
        return [0.0] * n, 0, True, 0.0
    d = [places[i, i] for i in range(n)] if case.routine.endswith("jacobi") else [1.0] * n
    dot = lambda xs, ys: sum(x * y for x, y in zip(xs, ys))
    small = lambda x: x <= case.tolerance

    def cg(step, x, r):
        p = [a / c for a, c in zip(r, d)]
        before = dot(p, r)
        while step < case.steps:
            q = product(p, n)
            step += 1
            curvature = dot(p, q)
            if not curvature > 0:
                break
            length = before / curvature
            x = [a + length * c for a, c in zip(x, p)]
            r = [a - length * c for a, c in zip(r, q)]
            z = [a / c for a, c in zip(r, d)]
            now = dot(z, r)
            if small(norm_of(r) / whole) or not now > 0:
                break
            p = [a + now / before * c for a, c in zip(z, p)]
            before = now
        return step, x

    def gmres(step, x, r):
        width = min(case.restart, max(1, n), max(1, case.steps))
        first = norm_of(r)
        basis, columns, turns, right = [[a / first for a in r]], [], [], [first]
        while len(columns) < width and step < case.steps:
            w = product([a / c for a, c in zip(basis[-1], d)], n)
            step += 1
            column = []
            for v in basis:
                share = dot(w, v)
                w = [a - share * c for a, c in zip(w, v)]
                column.append(share)
            below = norm_of(w)
            for i, (c, s) in enumerate(turns):
                a, e = column[i], column[i + 1]
                column[i], column[i + 1] = c * a + s * e, c * e - s * a
            length = math.hypot(column[-1], below)
            if not length > 0:
                break
            c, s = column[-1] / length, below / length
            column[-1] = length
            columns.append(column)
            turns.append((c, s))
            right[-1:] = [c * right[-1], -s * right[-1]]
            if small(abs(right[-1]) / whole) or not below > 0:
                break
            basis.append([a / below for a in w])
        shares = right[:len(columns)]
        for i in reversed(range(len(columns))):
            for j in range(i + 1, len(columns)):
                shares[i] -= columns[j][i] * shares[j]
            shares[i] /= columns[i][i]
        for share, v in zip(shares, basis):
            x = [a + share * c / e for a, c, e in zip(x, v, d)]
        return step, x

    step, x, r, residual = 0, [0.0] * n, b, 1.0
    while residual > case.tolerance and step < case.steps:
        step, x = (cg if case.routine.startswith("cg") else gmres)(step, x, r)
        r = [p - q for p, q in zip(b, product(x, n))]
        now = norm_of(r) / whole
        better, residual = residual > now, now
        if not better:
            break
    return [a * power for a in x], step, residual <= case.tolerance, residual


def self_test():
    every = list(cases(["F64"], 100))
    lines = []
    for case in every:
        result = model(case)
        if case.routine in SOLVERS:
            x, steps, met, residual = result
            words = [*(encode("F64", a) for a in x), steps, int(met), encode("F64", residual)]
        else:
            words = [encode("F64", a) for a in result]
        lines.append(" ".join(map(str, words)))
    return check(every, lines)


def run(command, lines):
    done = subprocess.run(command, input="\n".join(lines) + "\n", text=True, stdout=subprocess.PIPE, check=True)
    return done.stdout.splitlines()


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--self-test", action="store_true")
    parser.add_argument("--report")
    parser.add_argument("--largest", type=int, default=100)
    parser.add_argument("--same-as", help="a program that must print the same numbers as the command")
    parser.add_argument("command", nargs="*")
    options = parser.parse_args()
    if options.self_test == bool(options.command):
        parser.error("give either --self-test or a command")
    if options.self_test:
        report, problems = self_test()
    else:
        every = list(cases(list(UNITS), options.largest))
        lines = [case.line() for case in every]
        found = run(options.command, lines)
        report, problems = check(every, found)
        if options.same_as:
            for case, one, other in zip(every, found, run([options.same_as], lines), strict=True):
                if one != other:
                    problems.append(f"{case.label()}: not the numbers of {options.same_as}")
    text = "\n".join(report + problems) + "\n"
    print(text, end="")
    if options.report:
        with open(options.report, "w", encoding="utf-8") as out:
            out.write(text)
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
