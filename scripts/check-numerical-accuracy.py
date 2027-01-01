"""Check `interpolate`, `integrate`, `root`, `optimize` and `ode` with 90-digit arithmetic.

    check-numerical-accuracy.py [--report FILE] [--largest N] [--same-as PROGRAM] MODULE -- COMMAND...
    check-numerical-accuracy.py --self-test

MODULE is one of these library modules, and the command a build of that module's
tests/fixtures/*_accuracy.fwp, or the interpreter running it. It reads one line for
each case and prints the result. The limits for values and integrals come from
docs/measurements/numerical-methods.md. That contract has no limit for slopes and
samples. Here a slope may miss by 1000 u times the largest value over the shortest
interval, and samples by (n + 8) u times the sum of the sizes of the terms.

Every checked case also gets a damaged result, which must fail.
"""

import argparse
import json
import math
import random
import struct
import subprocess
import sys
from decimal import Decimal, getcontext
from pathlib import Path

getcontext().prec = 90
UNITS = {"F32": Decimal(2) ** -24, "F64": Decimal(2) ** -53, "F128": Decimal(2) ** -113}
WIDTHS = {"F32": 1, "F64": 1, "F128": 3}
SEEDS = (20261231, 11)


def encode(kind, x):
    number, word = ("<f", "<I") if kind == "F32" else ("<d", "<Q")
    return struct.unpack(word, struct.pack(number, x))[0]


def decode(kind, bits):
    number, word = ("<f", "<I") if kind == "F32" else ("<d", "<Q")
    return struct.unpack(number, struct.pack(word, bits))[0]


def rounded(kind, x):
    return decode(kind, encode(kind, x))


# ------------------------------------------------------------ Interpolation


def solved(rows):
    """The solution of a system whose rows are (first column, elements, right side)."""
    rows = [(start, list(row), right) for start, row, right in rows]
    n = len(rows)
    for k in range(n):
        _, row, right = rows[k]
        for i in range(k + 1, min(n, k + 3)):
            start, other, value = rows[i]
            if start <= k < start + len(other) and other[k - start]:
                share = other[k - start] / row[0]
                size = max(len(other), len(row) + k - start)
                other = other + [Decimal(0)] * (size - len(other))
                for j, x in enumerate(row):
                    other[k - start + j] -= share * x
                rows[i] = (start, other, value - share * right)
        # Later rows start at the pivot of their own column.
        if k + 1 < n:
            start, other, value = rows[k + 1]
            rows[k + 1] = (k + 1, other[k + 1 - start:], value)
    out = [Decimal(0)] * n
    for k in reversed(range(n)):
        _, row, right = rows[k]
        out[k] = (right - sum(x * out[k + j] for j, x in enumerate(row) if j and k + j < n)) / row[0]
    return out


def spline(method, xs, ys, first, last):
    """The second derivatives at the points: another system than the library's."""
    n = len(xs)
    h = [b - a for a, b in zip(xs, xs[1:])]
    line = [(b - a) / w for a, b, w in zip(ys, ys[1:], h)]
    if method == "not-a-knot" and n == 2:
        return [Decimal(0)] * 2
    if method == "not-a-knot" and n == 3:
        return [2 * (line[1] - line[0]) / (h[0] + h[1])] * 3
    rows = [(i - 1, [h[i - 1], 2 * (h[i - 1] + h[i]), h[i]], 6 * (line[i] - line[i - 1])) for i in range(1, n - 1)]
    if method == "natural":
        return [Decimal(0), *solved([shifted(i, start, row, r, n) for i, (start, row, r) in enumerate(rows)]), Decimal(0)] if rows else [Decimal(0)] * 2
    if method == "slopes":
        return solved([
            (0, [2 * h[0], h[0]], 6 * (line[0] - first)),
            *rows,
            (n - 2, [h[-1], 2 * h[-1]], 6 * (last - line[-1])),
        ])
    # Not-a-knot: the ends continue the neighboring straight line of second derivatives.
    a, b = h[0], h[1]
    start, row, r = rows[0]
    rows[0] = (1, [row[1] + a * (a + b) / b, row[2] - a * a / b], r)
    c, d = h[-1], h[-2]
    start, row, r = rows[-1]
    if len(rows) == 1:
        raise ValueError("three points are a parabola")
    rows[-1] = (start, [row[0] - c * c / d, row[1] + c * (c + d) / d], r)
    inner = solved([(start - 1, row, r) for start, row, r in rows])
    left = inner[0] + (inner[0] - inner[1]) * a / b
    right = inner[-1] + (inner[-1] - inner[-2]) * c / d
    return [left, *inner, right]


def shifted(i, start, row, r, n):
    """Row `i` of the natural spline without the two ends, whose curvature is 0."""
    if i == 0:
        start, row = start + 1, row[1:]
    if i == n - 3:
        row = row[:-1]
    return start - 1, row, r


def monotone_slopes(xs, ys):
    n = len(xs)
    h = [b - a for a, b in zip(xs, xs[1:])]
    line = [(b - a) / w for a, b, w in zip(ys, ys[1:], h)]
    if n == 2:
        return [line[0]] * 2
    slopes = [((2 * h[0] + h[1]) * line[0] - h[0] * line[1]) / (h[0] + h[1])]
    slopes += [(h[i] * line[i - 1] + h[i - 1] * line[i]) / (h[i - 1] + h[i]) for i in range(1, n - 1)]
    slopes.append(((2 * h[-1] + h[-2]) * line[-1] - h[-1] * line[-2]) / (h[-1] + h[-2]))
    for i, m in enumerate(slopes):
        for d in line[max(0, i - 1):i + 1]:
            m = Decimal(0) if m * d <= 0 else min(m, 3 * d) if d > 0 else max(m, 3 * d)
        slopes[i] = m
    return slopes


def curve(method, xs, ys, first, last):
    """A function that gives the exact value and slope at a position."""
    if method == "linear":
        def pieces(i, t, w):
            d = (ys[i + 1] - ys[i]) / w
            return ys[i] + t * d, d
    elif method == "monotone":
        slopes = monotone_slopes(xs, ys)

        def pieces(i, t, w):
            d, a, b = (ys[i + 1] - ys[i]) / w, slopes[i], slopes[i + 1]
            c2, c3 = (3 * d - 2 * a - b) / w, (a + b - 2 * d) / (w * w)
            return ys[i] + t * (a + t * (c2 + t * c3)), a + t * (2 * c2 + 3 * t * c3)
    else:
        bends = spline(method, xs, ys, first, last)

        def pieces(i, t, w):
            d, p, q = (ys[i + 1] - ys[i]) / w, bends[i], bends[i + 1]
            a = d - w * (2 * p + q) / 6
            return ys[i] + t * (a + t * (p / 2 + t * (q - p) / (6 * w))), a + t * (p + t * (q - p) / (2 * w))

    def at(x):
        if not xs[0] <= x <= xs[-1]:
            return None
        low, high = 0, len(xs) - 1
        while high - low > 1:
            middle = (low + high) // 2
            low, high = (middle, high) if xs[middle] <= x else (low, middle)
        return pieces(low, x - xs[low], xs[low + 1] - xs[low])
    return at


class Curve:
    def __init__(self, method, kind, name, xs, ys, positions, first=0.0, last=0.0, usable=True, dense=False):
        self.method, self.kind, self.name, self.usable, self.dense = method, kind, name, usable, dense
        self.xs, self.ys, self.positions = ([rounded(kind, x) for x in part] for part in (xs, ys, positions))
        self.ends = [rounded(kind, first), rounded(kind, last)]

    def label(self):
        return f"{self.method} {self.kind} {self.name} {len(self.xs)}"

    def line(self):
        words = [self.method, self.kind, len(self.xs)]
        return " ".join(map(str, words + [encode(self.kind, x) for x in (*self.xs, *self.ys, *self.ends, *self.positions)]))

    def exact(self):
        xs, ys, ends = ([Decimal(x) for x in part] for part in (self.xs, self.ys, self.ends))
        at = curve(self.method, xs, ys, *ends)
        return [at(Decimal(x)) for x in self.positions]

    def read(self, text):
        out, words, width = [], text.split(), WIDTHS[self.kind]
        while words:
            if words[0] == "-":
                out.append(None)
                words = words[1:]
            else:
                out.append(sum(Decimal(decode(self.kind, int(w))) for w in words[:width]))
                words = words[width:]
        return list(zip(out[::2], out[1::2]))

    def problems(self, found, exact, worst):
        """What is wrong with the values and slopes, and the largest shares of the limits."""
        out, unit = [], UNITS[self.kind]
        if len(found) != len(exact):
            return [f"{len(found)} results for {len(exact)} positions"]
        largest = max(abs(Decimal(y)) for y in self.ys)
        shortest = min(Decimal(b) - Decimal(a) for a, b in zip(self.xs, self.xs[1:]))
        steepest = max([largest / shortest, *(abs(Decimal(x)) for x in self.ends)])
        if self.method == "slopes":
            # Given slopes are data too: over an interval they change the value.
            widest = max(Decimal(b) - Decimal(a) for a, b in zip(self.xs, self.xs[1:]))
            largest = max([largest, *(abs(Decimal(x)) * widest for x in self.ends)])
        knots = dict(zip(self.xs, self.ys))
        for x, got, want in zip(self.positions, found, exact):
            if want is None or got[0] is None:
                if want is not None or got != (None, None):
                    out.append(f"at {x}: {got} instead of {want}")
                continue
            if x in knots:
                if got[0] != Decimal(knots[x]):
                    out.append(f"at point {x}: {got[0]} instead of {knots[x]}")
            for part, limit in ((0, 100 * unit * largest), (1, 1000 * unit * steepest)):
                error = abs(got[part] - want[part])
                share = error / limit if limit else Decimal(0 if not error else 10**9)
                worst[part] = max(worst[part], share)
                if share > 1:
                    out.append(f"{('value', 'slope')[part]} at {x} misses by {float(share):.3g} of its limit")
        if self.dense:
            # Between two points no value may leave the range of theirs, or turn around.
            for i, (a, b) in enumerate(zip(self.xs, self.xs[1:])):
                values = [g[0] for x, g in zip(self.positions, found) if a <= x <= b]
                low, high = sorted((Decimal(self.ys[i]), Decimal(self.ys[i + 1])))
                if any(not low <= v <= high for v in values):
                    out.append(f"a new extreme between {a} and {b}")
        return out


def curve_cases(kinds, largest):
    for kind in kinds:
        for seed in SEEDS:
            source = random.Random(seed)
            for n in (2, 3, 4, 10, 100, 10000):
                # The exact reference for many points takes long; one type is enough.
                if n > largest or n == 10000 and (kind != "F64" or seed != SEEDS[0]):
                    continue
                xs, x = [], source.uniform(-2, 2)
                for _ in range(n):
                    x += source.uniform(0.5, 1.5)
                    xs.append(rounded(kind, x))
                shapes = {
                    "random": [source.uniform(-1, 1) for _ in xs],
                    "steps": [float(source.random() < 0.5) for _ in xs],
                    "runge": [1 / (1 + 25 * x * x) for x in xs],
                    "large": [source.uniform(1e6, 1e6 + 1) for _ in xs],
                }
                positions = [*(xs if n <= 100 else xs[:50]), xs[-1], xs[0] - 1, xs[-1] + 1]
                positions += [source.uniform(xs[0], xs[-1]) for _ in range(40)]
                for name, ys in shapes.items():
                    for method in ("linear", "monotone", "natural", "slopes", "not-a-knot"):
                        yield Curve(method, kind, name, xs, ys, positions, source.uniform(-1, 1), source.uniform(-1, 1))
        # Whole numbers keep the cubic itself exact in F32.
        xs = [-3.0, -2.0, 0.0, 1.0, 4.0, 5.0, 7.0]
        cubic = [x**3 - 2 * x * x + 3 * x - 5 for x in xs]
        between = [i / 8 for i in range(-24, 57)]
        yield Curve("not-a-knot", kind, "cubic", xs, cubic, between)
        yield Curve("slopes", kind, "cubic", xs, cubic, between, 42.0, 122.0)
        source = random.Random(SEEDS[0])
        for name, ys in (("steps", [0.0, 0.0, 1.0, 1.0, 0.0, 0.0, 5.0]), ("rising", [0.0, 1e-3, 1.0, 1.5, 100.0, 100.0, 101.0]), ("random", [source.uniform(-1, 1) for _ in xs])):
            count = 1000 if largest >= 1000 else 50
            dense = [a + (b - a) * i / count for a, b in zip(xs, xs[1:]) for i in range(count)]
            yield Curve("monotone", kind, "dense-" + name, xs, ys, dense, dense=True)
        for name, bad in (("equal", [0.0, 1.0, 1.0, 2.0]), ("descending", [0.0, 2.0, 1.0, 3.0]), ("infinite", [0.0, 1.0, 2.0, float("inf")]), ("nan", [0.0, float("nan"), 2.0, 3.0]), ("one", [0.0])):
            for method in ("linear", "monotone", "natural", "slopes", "not-a-knot"):
                yield Curve(method, kind, name, bad, [1.0] * len(bad), [0.5], usable=False)


class Samples:
    dense = False

    def __init__(self, kind, name, step, ys):
        self.kind, self.name, self.step, self.ys = kind, name, rounded(kind, step), [rounded(kind, y) for y in ys]
        self.usable = len(ys) >= 2

    def label(self):
        return f"samples {self.kind} {self.name} {len(self.ys)}"

    def line(self):
        n = len(self.ys)
        numbers = [0.0] * n + self.ys + [self.step, 0.0]
        return " ".join(map(str, ["samples", self.kind, n] + [encode(self.kind, x) for x in numbers]))

    def weights(self):
        n = len(self.ys)
        if n == 2:
            return [Decimal(1) / 2] * 2
        out = [Decimal(0)] * n
        end = n - 1 if n % 2 else n - 4
        for i in range(0, end, 2):
            for j, w in enumerate((1, 4, 1)):
                out[i + j] += Decimal(w) / 3
        if n % 2 == 0:
            for j, w in enumerate((3, 9, 9, 3)):
                out[n - 4 + j] += Decimal(w) / 8
        return out

    def exact(self):
        terms = [w * Decimal(y) * Decimal(self.step) for w, y in zip(self.weights(), self.ys)]
        return sum(terms), sum(map(abs, terms))

    def read(self, text):
        return sum(Decimal(decode(self.kind, int(w))) for w in text.split())

    def problems(self, found, exact, worst):
        limit = (len(self.ys) + 8) * UNITS[self.kind] * exact[1]
        share = abs(found - exact[0]) / limit
        worst[2] = max(worst[2], share)
        return [f"misses by {float(share):.3g} of its limit"] if share > 1 else []


def sample_cases(kinds, largest):
    source = random.Random(SEEDS[1])
    for kind in kinds:
        for n in (1, 2, 3, 4, 5, 6, 101, 1000, 10000):
            if n <= largest:
                yield Samples(kind, "random", source.uniform(0.01, 2), [source.uniform(-1, 1) for _ in range(n)])


def check_curves(every, found):
    worst, out, bad = [Decimal(0)] * 3, [], []
    if len(every) != len(found):
        return [], [f"{len(found)} results for {len(every)} cases"]
    for case, text in zip(every, found):
        missing = "-" if isinstance(case, Samples) else "none"
        if not case.usable or text == missing:
            if case.usable or text != missing:
                bad.append(f"{case.label()}: {text[:60]}, usable: {case.usable}")
            continue
        exact, result = case.exact(), case.read(text)
        bad += [f"{case.label()}: {problem}" for problem in case.problems(result, exact, worst)[:3]]
        if isinstance(case, Samples):
            damaged = result + 2 * (len(case.ys) + 9) * UNITS[case.kind] * exact[1]
        else:
            damaged = list(result)
            i = next(i for i, (value, _) in enumerate(damaged) if value is not None)
            size = max(abs(Decimal(x)) for x in (*case.ys, *case.ends))
            widest = max(Decimal(b) - Decimal(a) for a, b in zip(case.xs, case.xs[1:]))
            damaged[i] = (damaged[i][0] + 210 * UNITS[case.kind] * size * max(widest, Decimal(1)), damaged[i][1])
        if not case.problems(damaged, exact, [Decimal(0)] * 3):
            bad.append(f"{case.label()}: a damaged result passed")
    out.append(f"{len(every)} cases; largest shares of the limits: values {float(worst[0]):.3f}, slopes {float(worst[1]):.3f}, samples {float(worst[2]):.3f}")
    return out, bad


# ---------------------------------------------------------------- Integrals


def arctangent(x):
    """By halving the angle until the series converges quickly."""
    x, halvings = Decimal(x), 0
    while abs(x) > Decimal("0.01"):
        x, halvings = x / (1 + (1 + x * x).sqrt()), halvings + 1
    total, term, k = Decimal(0), x, 1
    while abs(term) > Decimal(10) ** -88:
        total += term / k
        term, k = -term * x * x, k + 2
    return total * 2**halvings


PI = 4 * arctangent(1)


def integrals():
    """Method, function, parameter, ends, exact value and size, None for no answer."""
    for k in range(32):
        yield "adaptive", "power", float(k), 0.0, 1.0, Decimal(1) / (k + 1), None
        yield "adaptive", "power", float(k), 2.0, -1.0, (Decimal(-1) ** (k + 1) - Decimal(2) ** (k + 1)) / (k + 1), (Decimal(2) ** (k + 1) + 1) / (k + 1)
    smooth = [
        ("cosine", 50.5, 0.0, 1.0, 1 / (Decimal("50.5") * PI), Decimal(1)),
        ("cosine", 0.5, 0.0, 1.0, 2 / PI, None),
    ]
    third, tenth, width = Decimal(1 / 3), Decimal(0.3), Decimal(1e-4)
    smooth.append(("peak", 1e-4, 0.0, 1.0, (arctangent((1 - tenth) / width.sqrt()) + arctangent(tenth / width.sqrt())) / width.sqrt(), None))
    for row in smooth:
        yield ("adaptive", *row)
        yield ("endpoints", *row)
    yield "adaptive", "step", 0.3, 0.0, 1.0, 1 - tenth, None
    yield "adaptive", "corner", 1 / 3, 0.0, 1.0, (third**2 + (1 - third) ** 2) / 2, None
    steep = 1 / (1 - Decimal(0.9))
    for method in ("adaptive", "endpoints"):
        yield method, "root", 0.0, 0.0, 1.0, Decimal(2), None
        yield method, "root", 0.0, 0.0, 4.0, Decimal(4), None
        yield method, "log", 0.0, 0.0, 1.0, Decimal(-1), None
        yield method, "decay", 0.0, 0.0, 1.0, Decimal(1), None
        yield method, "bell", 0.0, 0.0, 1.0, PI.sqrt(), None
        yield method, "cauchy", 0.0, 0.0, 1.0, PI, None
    yield "endpoints", "steep", 0.9, 0.0, 1.0, steep, None


# F64 cannot come close enough to an end at 1, so these need not be `met`.
HARD = [
    ("endpoints", "far-root", 0.0, 0.0, 1.0, Decimal(2), None),
    ("endpoints", "both-roots", 0.0, 0.0, 1.0, PI, None),
    ("adaptive", "far-root", 0.0, 0.0, 1.0, Decimal(2), None),
    ("endpoints", "step", 0.3, 0.0, 1.0, 1 - Decimal(0.3), None),
]
# These have no finite value, and must not be `met`.
IMPOSSIBLE = [(method, name, 0.0, 0.0, 1.0) for method in ("adaptive", "endpoints") for name in ("pole", "square-pole", "undefined")]
TOLERANCES = (1e-3, 1e-6, 1e-9, 1e-12)


def attainable(group, tolerance, row):
    """Below 50 u times the integral of |f|, rounding alone may exceed the tolerance."""
    if group != "solvable":
        return group
    size = row[6] if row[6] is not None else abs(row[5])
    return "solvable" if Decimal(tolerance) >= 50 * UNITS["F64"] * size else "hard"


def integral_cases():
    for tolerance in TOLERANCES:
        for group, rows in (("solvable", integrals()), ("hard", HARD), ("impossible", IMPOSSIBLE)):
            for row in rows:
                yield attainable(group, tolerance, row), tolerance, 20000, row
    for row in ("adaptive", "endpoints"):
        yield "short", 1e-12, 100, (row, "step", 0.3, 0.0, 1.0)
    for bad in ((-1.0, 0.0, 1.0), (float("nan"), 0.0, 1.0), (1e-3, float("inf"), 1.0), (1e-3, 0.0, float("nan"))):
        for method in ("adaptive", "endpoints"):
            yield "rejected", bad[0], 100, (method, "cosine", 0.5, *bad[1:])
    for method in ("adaptive", "endpoints"):
        yield "solvable", 0.0, 100, (method, "cosine", 0.5, 2.0, 2.0, Decimal(0), None)


def integral_line(case):
    _, tolerance, limit, (method, name, p, a, b, *_) = case
    return " ".join(map(str, [method, name, encode("F64", p), limit, *(encode("F64", x) for x in (tolerance, a, b))]))


def integral_problem(case, value, error, used, outcome):
    """Why a result is wrong, and the share of its limit that a `met` one misses by."""
    group, tolerance, limit, row = case
    if used > limit:
        return f"{used} evaluations of {limit}", None
    if group == "impossible":
        return ("an answer to a problem without one" if outcome == "met" else None), None
    if group == "short":
        return (None if outcome == "limit" else f"{outcome} instead of limit"), None
    if outcome != "met":
        return None, None
    size = row[6] if row[6] is not None else abs(row[5])
    allowed = max(Decimal(tolerance), 50 * UNITS["F64"] * size)
    miss = abs(Decimal(value) - row[5])
    if error > tolerance:
        return f"met with an estimated error of {error}", None
    if not allowed:
        return (f"{value} instead of 0" if miss else None), None
    share = miss / allowed
    return (f"misses by {float(share):.3g} of its limit" if share > 1 else None), share


def check_integrals(every, found):
    out, bad, counts, worst = [], [], {}, {}
    if len(every) != len(found):
        return [], [f"{len(found)} results for {len(every)} cases"]
    for case, text in zip(every, found):
        group, tolerance, _, row = case
        label = f"{group} {row[0]} {row[1]} {row[2]} from {row[3]} to {row[4]} at {tolerance}"
        if group == "rejected" or text == "none":
            if group != "rejected" or text != "none":
                bad.append(f"{label}: {text}")
            continue
        words = text.split()
        value, error = (decode("F64", int(w)) for w in words[:2])
        used, outcome = int(words[2]), words[3]
        problem, share = integral_problem(case, value, error, used, outcome)
        if problem:
            bad.append(f"{label}: {problem}")
        if share is not None:
            worst[row[0]] = max(worst.get(row[0], Decimal(0)), share)
            moved = value + 2.1 * float(max(Decimal(tolerance), 50 * UNITS["F64"] * (row[6] or abs(row[5]))))
            if not integral_problem(case, moved, error, used, outcome)[0]:
                bad.append(f"{label}: a damaged result passed")
        if group == "solvable":
            solved, total, calls = counts.get(row[0], (0, 0, 0))
            counts[row[0]] = (solved + (outcome == "met"), total + 1, calls + used)
        if group == "hard" or group == "solvable" and outcome != "met":
            out.append(f"{label}: {outcome}, estimated error {error:.2g}, true {float(abs(Decimal(value) - row[5])):.2g}, {used} evaluations")
    for method, (solved, total, calls) in counts.items():
        out.append(f"{method}: {solved} of {total} solvable met, {calls} evaluations, largest share of the limit {float(worst.get(method, 0)):.3f}")
        if solved < total * 0.95:
            bad.append(f"{method}: more than 5% of the solvable integrals not met")
    return out, bad


# ------------------------------------------------------------ Zeros and minima


def share_met(counts, method, met):
    solved, total = counts.get(method, (0, 0))
    counts[method] = (solved + met, total + 1)


def too_few(counts):
    return [f"{method}: {solved} of {total} solvable problems met" for method, (solved, total) in counts.items() if solved < total * 0.95]


def cubic_zero():
    x = Decimal("2.0945514815423265")
    for _ in range(8):
        x -= (x**3 - 2 * x - 5) / (3 * x * x - 2)
    return x


ZEROS = {
    "square": (0.0, 2.0, Decimal(2).sqrt()),
    "cubic": (3.0, 1.0, cubic_zero()),
    "triple": (-1.0, 2.5, Decimal(1)),
    "ninth": (-1.0, 1.5, Decimal(0)),
    "third": (-1000.0, 2000.0, Decimal(1) / 3),
}
ZERO_TOLERANCES = {"F32": (1e-3, 1e-6, 0.0), "F64": (1e-3, 1e-12, 0.0), "F128": (1e-12, 1e-28, 0.0)}


def zero_cases():
    for kind, tolerances in ZERO_TOLERANCES.items():
        for method in ("bracketed", "newton"):
            for tolerance in tolerances:
                for name, (a, b, _) in ZEROS.items():
                    # Below about 1e-5 the ninth power is 0 in F32, so no value shows where
                    # its zero is. In every type that happens before a tolerance of 0.
                    flat = name == "ninth" and (not tolerance or kind == "F32" and tolerance < 1e-5)
                    yield "hard" if flat else "solvable" if tolerance else "exact", method, kind, name, 2000, tolerance, a, b
                for name in ("pole", "odd-pole"):
                    yield "impossible", method, kind, name, 2000, tolerance, -1.0, 2.0
            yield "impossible", method, kind, "undefined", 2000, tolerances[0], 0.0, 9.0
            yield "short", method, kind, "triple", 5, tolerances[1], -1.0, 2.5
            for tolerance, a, b in ((-1.0, 0.0, 2.0), (float("nan"), 0.0, 2.0), (1e-3, 2.0, 3.0), (1e-3, 0.0, float("inf"))):
                yield "rejected", method, kind, "square", 100, tolerance, a, b


def zero_line(case):
    _, method, kind, name, limit, *numbers = case
    return " ".join(map(str, [method, kind, name, limit, *(encode(kind, x) for x in numbers)]))


def zero_allowed(case, error, outcome):
    """The largest distance to the zero. `stalled` gives its own, if that is larger."""
    _, _, kind, name, _, tolerance, _, _ = case
    allowed = max(Decimal(rounded(kind, tolerance)), 4 * UNITS[kind] * abs(ZEROS[name][2]))
    return max(allowed, error) if outcome == "stalled" else allowed


def zero_problem(case, value, error, used, outcome):
    group, _, kind, name, limit, tolerance, _, _ = case
    tolerance = Decimal(rounded(kind, tolerance))
    if used > limit:
        return f"{used} evaluations of {limit}", None
    if group == "impossible":
        return ("an answer to a problem without one" if outcome == "met" else None), None
    if group == "short":
        return (None if outcome == "limit" else f"{outcome} instead of limit"), None
    if outcome == "met" and error > tolerance:
        return f"met with an error of {error}", None
    exact = ZEROS[name][2]
    if outcome in ("met", "stalled"):
        share = abs(value - exact) / zero_allowed(case, error, outcome)
        return (f"misses by {float(share):.3g} of its limit" if share > 1 else None), share
    return None, None


def check_zeros(every, found):
    out, bad, counts, worst = [], [], {}, Decimal(0)
    calls = {}
    if len(every) != len(found):
        return [], [f"{len(found)} results for {len(every)} cases"]
    for case, text in zip(every, found):
        group, method, kind, name, _, tolerance, a, b = case
        label = f"{group} {method} {kind} {name} from {a} to {b} at {tolerance}"
        if group == "rejected" or text == "none":
            if group != "rejected" or text != "none":
                bad.append(f"{label}: {text}")
            continue
        words, width = text.split(), WIDTHS[kind]
        value = sum(Decimal(decode(kind, int(w))) for w in words[:width])
        parts = [Decimal(decode(kind, int(w))) for w in words[width:2 * width]]
        # An infinite F128 is printed as an infinity and what is left of it.
        error = parts[0] if parts[0].is_infinite() or parts[0].is_nan() else sum(parts)
        used, outcome = int(words[-2]), words[-1]
        problem, share = zero_problem(case, value, error, used, outcome)
        if problem:
            bad.append(f"{label}: {problem}")
        if share is not None:
            worst = max(worst, share)
            moved = value + Decimal("2.1") * zero_allowed(case, error, outcome)
            if not zero_problem(case, moved, error, used, outcome)[0]:
                bad.append(f"{label}: a damaged result passed")
        if group == "hard":
            out.append(f"{label}: {outcome} with an error of {float(error):.3g}, true {float(abs(value - ZEROS[name][2])):.3g}")
        if group == "solvable":
            share_met(counts, method, outcome == "met")
            calls[method] = calls.get(method, 0) + used
            if outcome != "met":
                out.append(f"{label}: {outcome}")
    out += [f"{method}: {solved} of {total} solvable met, {calls[method]} evaluations" for method, (solved, total) in counts.items()]
    out.append(f"{len(every)} cases, largest share of the limit {float(worst):.3f}")
    return out, bad + too_few(counts)


def pairs(xs):
    return [(xs[i], xs[i + 1]) for i in range(0, len(xs), 2)]


def gradient(name, xs):
    """The exact gradient, by hand."""
    if name == "rosenbrock":
        return [g for x, y in pairs(xs) for g in (-400 * x * (y - x * x) - 2 * (1 - x), 200 * (y - x * x))]
    if name == "bowl":
        return [2 * Decimal(4) ** i * (x - 1) for i, x in enumerate(xs)]
    if name == "beale":
        x, y = xs
        terms = [(Decimal(c) - x + x * y**k, k) for c, k in (("1.5", 1), ("2.25", 2), ("2.625", 3))]
        return [sum(2 * t * (y**k - 1) for t, k in terms), sum(2 * t * k * x * y ** (k - 1) for t, k in terms)]
    a, b, c, d = xs
    p, q, r, s = a + 10 * b, c - d, b - 2 * c, a - d
    return [2 * p + 40 * s**3, 20 * p + 4 * r**3, 10 * q - 8 * r**3, -10 * q - 40 * s**3]


def equation_values(name, xs):
    if name == "rosenbrock":
        return [10 * (xs[1] - xs[0] ** 2), 1 - xs[0]]
    if name == "powell":
        a, b, c, d = xs
        return [a + 10 * b, Decimal(5).sqrt() * (c - d), (b - 2 * c) ** 2, Decimal(10).sqrt() * (a - d) ** 2]
    around = [Decimal(0), *xs, Decimal(0)]
    return [(3 - 2 * x) * x - around[i] - 2 * around[i + 2] + 1 for i, x in enumerate(xs)]


NIST = json.loads((Path(__file__).resolve().parent.parent / "tests/fixtures/nist_nonlinear.json").read_text())["problems"]
LOWEST = {"parabola": Decimal(2), "raised": Decimal(2), "quartic": Decimal(1), "corner": Decimal(0.3), "cosine": Decimal(1), "logarithm": Decimal(1), "line": Decimal(0)}
STARTS = [("rosenbrock", [-1.2, 1.0]), ("rosenbrock", [-1.2, 1.0] * 5), ("rosenbrock", [-1.2, 1.0] * 50), ("beale", [1.0, 1.0]), ("powell", [3.0, -1.0, 0.0, 1.0]), ("bowl", [0.0] * 11)]


def minimum_cases():
    """Group, method, problem, evaluations, tolerance, extra, start and data."""
    ends = {"parabola": (0.0, 5.0), "raised": (0.0, 5.0), "quartic": (-3.0, 4.0), "corner": (1.0, -1.0), "cosine": (0.0, 1.9), "logarithm": (0.1, 9.0), "line": (0.0, 1.0)}
    for name, (a, b) in ends.items():
        for tolerance in (1e-3, 1e-6, 1e-8):
            # At 1e-8 rounding can hide the minimum; then it must not be `met`.
            yield "hard" if tolerance == 1e-8 else "solvable", "minimum", name, 500, tolerance, 0.0, [a, b], []
    for tolerance in (1e-5, 1e-8):
        for name, start in STARTS:
            yield "solvable", "bfgs", name, 3000, tolerance, 0.0, start, []
            yield "solvable", "l-bfgs", name, 3000, tolerance, 20.0, start, []
    for tolerance in (1e-4, 1e-8):
        for name, start in STARTS:
            if len(start) <= 4:
                yield "solvable", "simplex", name, 5000, tolerance, 1.0, start, []
        for name, start in (("rosenbrock", [-1.2, 1.0]), ("powell", [3.0, -1.0, 0.0, 1.0]), ("broyden", [-1.0] * 10)):
            yield "solvable", "system", name, 500, tolerance, 0.0, start, []
    for name, problem in NIST.items():
        for start in problem["starts"]:
            yield "solvable", "least-squares", name, 2000, 1e-12, 0.0, start, problem["y"] + problem["x"]
    for method in ("bfgs", "l-bfgs", "simplex"):
        yield "impossible", method, "endless", 300, 1e-6, 1.0, [1.0], []
        yield "impossible", method, "undefined", 300, 1e-6, 1.0, [1.0], []
        yield "short", method, "rosenbrock", 10, 1e-8, 1.0, [-1.2, 1.0], []
        yield "rejected", method, "rosenbrock", 100, -1.0, 1.0, [-1.2, 1.0], []
        yield "rejected", method, "rosenbrock", 100, 1e-3, 1.0, [float("nan"), 1.0], []
    yield "impossible", "system", "circle", 300, 1e-6, 0.0, [3.0, 1.0], []
    yield "impossible", "minimum", "undefined", 300, 1e-6, 0.0, [0.0, 1.0], []
    yield "short", "minimum", "quartic", 5, 1e-8, 0.0, [-3.0, 4.0], []
    yield "rejected", "minimum", "parabola", 100, float("nan"), 0.0, [0.0, 1.0], []
    yield "rejected", "least-squares", "Misra1a", 100, 1e-6, 0.0, [float("inf"), 1.0], NIST["Misra1a"]["y"] + NIST["Misra1a"]["x"]


def minimum_line(case):
    _, method, name, limit, tolerance, extra, start, data = case
    numbers = " ".join(str(encode("F64", x)) for x in (*start, *data))
    return f"{method} {name} {limit} {encode('F64', tolerance)} {encode('F64', extra)} {len(start)} {numbers}"


def minimum_share(case, xs):
    """How much of its limit a `met` result misses by."""
    _, method, name, _, tolerance, _, start, _ = case
    tolerance, xs = Decimal(tolerance), [Decimal(x) for x in xs]
    if method == "minimum":
        return abs(xs[0] - LOWEST[name]) / max(tolerance, 4 * UNITS["F64"].sqrt() * abs(LOWEST[name]))
    if method == "least-squares":
        certified = next(p["certified"] for n, p in NIST.items() if n == name)
        return max(abs(x - Decimal(c)) / abs(Decimal(c)) for x, c in zip(xs, certified)) / Decimal("1e-6")
    if method == "system":
        return max(map(abs, equation_values(name, xs))) / tolerance
    if method == "simplex":
        # The contract has no limit for it. Here the position may miss by 100 times the
        # tolerance, or for Powell's flat function by its square root.
        wanted = {"rosenbrock": [1] * len(xs), "beale": [3, Decimal("0.5")], "powell": [0] * 4}[name]
        allowed = 100 * tolerance if name != "powell" else tolerance.sqrt()
        return max(abs(x - w) for x, w in zip(xs, wanted)) / allowed
    return max(map(abs, gradient(name, xs))) / tolerance


def check_minima(every, found):
    out, bad, counts, worst, calls = [], [], {}, {}, {}
    if len(every) != len(found):
        return [], [f"{len(found)} results for {len(every)} cases"]
    for case, text in zip(every, found):
        group, method, name, limit, tolerance, _, start, _ = case
        label = f"{group} {method} {name} with {len(start)} at {tolerance}"
        if group == "rejected" or text == "none":
            if group != "rejected" or text != "none":
                bad.append(f"{label}: {text[:60]}")
            continue
        words = text.split()
        used, outcome, xs = int(words[0]), words[1], [decode("F64", int(w)) for w in words[3:]]
        if used > limit:
            bad.append(f"{label}: {used} evaluations of {limit}")
        if group == "impossible" and outcome == "met":
            bad.append(f"{label}: an answer to a problem without one")
        if group == "short" and outcome != "limit":
            bad.append(f"{label}: {outcome} instead of limit")
        if group in ("solvable", "hard"):
            met = outcome == "met"
            if met:
                share = minimum_share(case, xs)
                worst[method] = max(worst.get(method, Decimal(0)), share)
                if share > 1:
                    bad.append(f"{label}: misses by {float(share):.3g} of its limit")
                step = 2.1 * max(tolerance, 4 * float(UNITS["F64"].sqrt()) * abs(xs[0])) if method == "minimum" else 0.001 * max(1.0, abs(xs[0]))
                if method == "simplex" and tolerance > 1e-6:
                    step = 0.1
                if minimum_share(case, [xs[0] + step, *xs[1:]]) <= 1:
                    bad.append(f"{label}: a damaged result passed")
            if group == "solvable":
                share_met(counts, method, met)
                calls[method] = calls.get(method, 0) + used
            if group == "hard" or not met:
                out.append(f"{label}: {outcome}, {used} evaluations")
    for method, (solved, total) in counts.items():
        out.append(f"{method}: {solved} of {total} solvable met, {calls[method]} evaluations, largest share of the limit {float(worst.get(method, 0)):.3g}")
    return out, bad + too_few(counts)


# ------------------------------------------------------------------ Running


# ------------------------------------------------------------ Differential equations

ODES = json.loads((Path(__file__).resolve().parent.parent / "tests/fixtures/ode_references.json").read_text())


def circle(x):
    """The cosine and sine of x."""
    x = Decimal(x) % (2 * PI)
    parts, term, k = [Decimal(0), Decimal(0)], Decimal(1), 0
    while abs(term) > Decimal(10) ** -85:
        parts[k % 2] += term if k % 4 < 2 else -term
        k += 1
        term = term * x / k
    return parts


def orbit(eccentricity, time):
    """Position and velocity of a body that starts at its closest point."""
    e, time = Decimal(eccentricity), Decimal(time)
    angle = time
    for _ in range(200):
        c, s = circle(angle)
        change = (angle - e * s - time) / (1 - e * c)
        angle -= change
        if abs(change) < Decimal(10) ** -70:
            break
    c, s = circle(angle)
    wide = (1 - e * e).sqrt()
    return [c - e, wide * s, -s / (1 - e * c), wide * c / (1 - e * c)]


def orbit_start(eccentricity):
    e = eccentricity
    return [1.0 - e, 0.0, 0.0, float(((1 + Decimal(e)) / (1 - Decimal(e))).sqrt())]


def ode_exact(name, start, time):
    if name == "decay":
        return [Decimal(x) * (-Decimal(time)).exp() for x in start]
    if name == "oscillator":
        c, s = circle(time)
        x, v = map(Decimal, start)
        return [x * c + v * s, v * c - x * s]
    if name == "orbit":
        return orbit(round(1.0 - start[0], 6), time)
    if name == "linear":
        rate, time = Decimal(10) ** 6, Decimal(time)
        return [(-time).exp(), rate / (rate - 1) * ((-time).exp() - (-rate * time).exp())]
    known = ODES[name]
    return [Decimal(x) for x in known["values"][[float(t) for t in known["times"]].index(time)]]


ODE_TOLERANCES = (1e-4, 1e-6, 1e-8, 1e-10)
# These bring nearby solutions together or keep their distance. The others move them
# apart, so the contract has no limit for their errors; they are reported.
STEADY = ("decay", "oscillator", "linear", "robertson")


def ode_cases():
    """(group, method, problem, steps, tolerance or length, start, times)"""
    orbits = [("orbit", orbit_start(e), [0.0, 1.0, 20.0]) for e in (0.0, 0.5, 0.9)]
    mild = [("decay", [1.0, -2.0, 0.5], [0.0, 0.5, 3.0]), ("oscillator", [1.0, 0.0], [0.0, 1.0, 10.0]), ("oscillator", [1.0, 0.5], [0.0, -4.0])]
    lorenz = ("lorenz", [1.0, 1.0, 1.0], [0.0, 1.0, 5.0])
    stiff = [
        ("robertson", [1.0, 0.0, 0.0], [0.0, 40.0, 10000.0]),
        ("pol", [2.0, 0.0], [0.0, 500.0, 2000.0]),
        ("linear", [1.0, 0.0], [0.0, 0.5, 1.0]),
    ]
    for method, problems in (("adaptive", [*mild, *orbits, lorenz]), ("stiff", [*mild, *orbits, lorenz, *stiff])):
        for problem in problems:
            for tolerance in ODE_TOLERANCES:
                yield "solvable", method, problem[0], 100000, tolerance, *problem[1:]
        yield "impossible", method, "explosion", 5000, 1e-6, [1.0], [0.0, 0.5, 2.0]
        yield "short", method, "oscillator", 5, 1e-10, [1.0, 0.0], [0.0, 10.0]
        for tolerance, times in ((-1.0, [0.0, 1.0]), (float("nan"), [0.0, 1.0]), (1e-3, [0.0, 1.0, 1.0]), (1e-3, [0.0, 2.0, 1.0]), (1e-3, [0.0, float("inf")])):
            yield "rejected", method, "decay", 100, tolerance, [1.0], times
    yield "compared", "adaptive", "linear", 1000000, 1e-6, [1.0, 0.0], [0.0, 1.0]
    for kind in UNITS:
        for name, start in (("decay", [1.0, -2.0]), ("oscillator", [1.0, 0.5])):
            yield "steps", f"rk4 {kind}", name, 50, 0.0625, start, []
    for kind in ("F64", "F128"):
        for name, start, length in (("decay", [1.0], 2.0), ("oscillator", [1.0, 0.0], 4.0), ("orbit", orbit_start(0.5), 4.0)):
            first = 200 if name == "orbit" else 20
            for steps in (first, 2 * first, 4 * first):
                yield "order", f"rk4 {kind}", name, steps, length / steps, start, []
    for z in (-1.0, -0.7, -0.1, -1e-3, 1e-5, 0.3, 0.9, 1.0):
        yield "growth", "growth", "", 1, 0.25, [z / 0.25, 1.7], []
        yield "growth", "growth", "", 100, 0.25, [z / 0.25, 1.7], []
    yield "energy", "leapfrog", "", 1000, 0.0, [], []


def ode_line(case):
    group, method, name, steps, number, start, times = case
    code = [encode("F64", x) for x in (number, *start)]
    if group == "energy":
        return f"leapfrog {steps}"
    words = [method, *([name] if name else []), steps, *code]
    if group not in ("steps", "order", "growth"):
        words += [":", *(encode("F64", t) for t in times)]
    return " ".join(map(str, words))


def classic(name, start, h, steps):
    """The steps of `rk4` for a linear problem in 90 digits."""
    f = {"decay": lambda y: [-x for x in y], "oscillator": lambda y: [y[1], -y[0]]}[name]
    y, h = [Decimal(x) for x in start], Decimal(h)
    for _ in range(steps):
        a = f(y)
        b = f([x + h / 2 * k for x, k in zip(y, a)])
        c = f([x + h / 2 * k for x, k in zip(y, b)])
        d = f([x + h * k for x, k in zip(y, c)])
        y = [x + h / 6 * (p + 2 * q + 2 * r + s) for x, p, q, r, s in zip(y, a, b, c, d)]
    return y


def grown(steps, h, rate, start):
    """The value after `steps` steps on y' = rate y, and its derivatives."""
    h, rate, start = Decimal(h), Decimal(rate), Decimal(start)
    z = rate * h
    factor = 1 + z + z**2 / 2 + z**3 / 6 + z**4 / 24
    slope = 1 + z + z**2 / 2 + z**3 / 6
    rise = steps * start * factor ** (steps - 1) * slope
    return [start * factor**steps, factor**steps, rise * h, rise * rate]


def growth_share(steps, exact, values):
    """Shares of the limits: the value after one step, and the derivatives."""
    first = 10 * UNITS["F64"] if steps == 1 else Decimal(10) ** -12
    limits = [first, *[Decimal(10) ** -12] * 3]
    return max(abs(v / e - 1) / limit for v, e, limit in zip(values, exact, limits))


def fitted_order(points):
    """The least-squares slope of -log(error) against log(work)."""
    xs, ys = [math.log(w) for w, _ in points], [-math.log(e) for _, e in points]
    x, y = sum(xs) / len(xs), sum(ys) / len(ys)
    return sum((a - x) * (b - y) for a, b in zip(xs, ys)) / sum((a - x) ** 2 for a in xs)


def largest(xs, ys):
    return max(abs(x - y) for x, y in zip(xs, ys))


def check_odes(every, found):
    out, bad, counts, work, taken, worst = [], [], {}, {}, {}, {}
    if len(every) != len(found):
        return [], [f"{len(found)} results for {len(every)} cases"]

    def limited(label, group, share, damaged):
        worst[group] = max(worst.get(group, 0), share)
        if not share <= 1:
            bad.append(f"{label}: misses by {float(share):.3g} of its limit")
        if damaged <= 1:
            bad.append(f"{label}: a damaged result passed")

    for case, text in zip(every, found):
        group, method, name, steps, number, start, times = case
        label = f"{group} {method} {name} from {[float(f'{x:.3g}') for x in start]}, {steps} steps, {number:.3g}"
        if group == "rejected" or text == "none":
            if group != "rejected" or text != "none":
                bad.append(f"{label}: {text[:60]}")
            continue
        words = text.split()
        if group in ("growth", "energy"):
            values = [Decimal(decode("F64", int(w))) for w in words]
            if group == "energy":
                share = values[1] / (Decimal("1.1") * values[0])
                out.append(f"leapfrog: energy error {float(values[0]):.3g} in the first and {float(values[1]):.3g} in the last 100 of {steps} orbits")
                limited(label, group, share, values[1] * Decimal("1.2") / (Decimal("1.1") * values[1]))
            else:
                exact = grown(steps, number, *start)
                damaged = [exact[0], exact[1], exact[2] * (1 + Decimal("2.1e-12")), exact[3]]
                limited(label, f"growth, {steps} steps", growth_share(steps, exact, values), growth_share(steps, exact, damaged))
            continue
        outcome, used, n = words[0], int(words[1]), len(start)
        if used > steps:
            bad.append(f"{label}: {used} steps")
        codes = words[2:] if group in ("steps", "order") else words[3:]
        values = [Decimal(decode("F64", int(w))) for w in codes]
        if group == "steps":
            exact = classic(name, start, number, steps)
            kind = method.split()[1]
            # Each step adds a few rounding errors. F128 is printed as F64.
            allowed = 10 * steps * UNITS[kind] + UNITS["F64"]
            limited(label, f"steps of {method}", largest(values, exact) / allowed, largest([exact[0] + allowed * 2, *exact[1:]], exact) / allowed)
        elif group == "order":
            exact = ode_exact(name, start, number * steps)
            work.setdefault((method, name, "", n), []).append((steps, float(largest(values, exact))))
        elif group == "impossible":
            if outcome == "met" or len(values) != 2 * n:
                bad.append(f"{label}: {outcome} with {len(values)} values, for a solution that ends")
        elif group == "short":
            if outcome != "limit":
                bad.append(f"{label}: {outcome} instead of limit")
        else:
            taken[method, name, number] = used
            share_met(counts, method, outcome == "met")
            if outcome != "met":
                out.append(f"{label}: {outcome}")
                continue
            rows = [values[i : i + n] for i in range(0, len(values), n)]
            if len(rows) != len(times) or rows[0] != [Decimal(x) for x in start]:
                bad.append(f"{label}: {len(rows)} rows, starting with {rows[0]}")
                continue
            errors = [largest(row, ode_exact(name, start, t)) for row, t in zip(rows[1:], times[1:])]
            out.append(f"{label}: {used} steps, {words[2]} evaluations, errors / tolerance " + " ".join(f"{float(e) / number:.3g}" for e in errors))
            work.setdefault((method, name, str(start), n), []).append((int(words[2]), float(errors[-1])))
            if name in STEADY:
                allowed = 100 * Decimal(number)
                moved = ode_exact(name, start, times[-1])
                limited(label, method, errors[-1] / allowed, largest([moved[0] + Decimal("1.1") * allowed, *moved[1:]], moved) / allowed)
    for (method, name, start, _), points in work.items():
        if name in ("robertson", "pol", "linear"):
            continue
        order = fitted_order(points)
        out.append(f"order of {method} on {name} {start}: {order:.2f}")
        lowest, highest = (3.8, 4.2) if method.startswith("rk4") else (4.5, math.inf)
        if not lowest <= order <= highest:
            bad.append(f"order of {method} on {name}: {order:.2f}")
    if ("adaptive", "linear", 1e-6) in taken:
        few, many = taken["stiff", "linear", 1e-6], taken["adaptive", "linear", 1e-6]
        out.append(f"linear, rates 1 and 1e6: stiff takes {few} steps, adaptive {many}")
        if few * 100 > many:
            bad.append("stiff takes more than a hundredth of the steps of adaptive")
    out += [f"{group}: largest share of the limit {float(share):.3f}" for group, share in worst.items()]
    out += [f"{method}: {solved} of {total} solvable met" for method, (solved, total) in counts.items()]
    return out, bad + too_few(counts)


def self_test():
    """The references against known answers, and results that must be noticed."""
    bad = []
    if abs(PI - Decimal("3.14159265358979323846264338327950288419716939937510")) > Decimal(10) ** -49:
        bad.append("pi")
    xs = [Decimal(x) for x in (0, 1, 3, 4, 7)]
    f, slope = (lambda x: x**3 - x), (lambda x: 3 * x * x - 1)
    for method, ends in (("not-a-knot", (0, 0)), ("slopes", (slope(xs[0]), slope(xs[-1])))):
        at = curve(method, xs, [f(x) for x in xs], *ends)
        for x in (Decimal("0.5"), Decimal(2), Decimal(6)):
            value, rise = at(x)
            if max(abs(value - f(x)), abs(rise - slope(x))) > Decimal(10) ** -80:
                bad.append(f"{method} at {x}")
    if curve("natural", xs[:3], [Decimal(y) for y in (0, 1, 0)], 0, 0)(Decimal(0))[0] != 0:
        bad.append("natural")
    case = Curve("monotone", "F64", "test", [0.0, 1.0, 2.0], [0.0, 1.0, 1.0], [0.0, 0.5, 1.5], dense=True)
    exact = case.exact()
    if case.problems(exact, exact, [Decimal(0)] * 3):
        bad.append("a correct curve failed")
    if not case.problems([exact[0], exact[1], (Decimal(1) + Decimal(10) ** -30, exact[2][1])], exact, [Decimal(0)] * 3):
        bad.append("a new extreme passed")
    if integral_problem(("impossible", 1e-3, 100, IMPOSSIBLE[0]), 1.0, 1e-4, 50, "met")[0] is None:
        bad.append("an impossible answer passed")
    if integral_problem(("solvable", 1e-3, 100, HARD[0]), 2.0, 1e-4, 101, "met")[0] is None:
        bad.append("too many evaluations passed")
    zero = ("solvable", "newton", "F64", "square", 100, 1e-12, 0.0, 2.0)
    if zero_problem(zero, Decimal(2).sqrt(), Decimal(0), 9, "met")[0] or not zero_problem(zero, Decimal("1.4142"), Decimal(0), 9, "met")[0]:
        bad.append("a zero")
    # The gradients by hand vanish at the known minima, and not at the starts.
    for name, start in STARTS:
        exact = gradient(name, [Decimal(x) for x in start])
        known = {"rosenbrock": [1] * len(start), "beale": [3, 0.5], "powell": [0] * 4, "bowl": [1] * 11}[name]
        if any(gradient(name, [Decimal(x) for x in known])) or len(exact) != len(start) or not any(exact):
            bad.append(f"the gradient of {name}")
    # The orbit returns after 2 pi, and its energy is -1/2 everywhere.
    back, moving = orbit(0.5, 2 * PI), orbit(0.5, 1)
    energy = (moving[2] ** 2 + moving[3] ** 2) / 2 - 1 / (moving[0] ** 2 + moving[1] ** 2).sqrt()
    if largest(back, map(Decimal, orbit_start(0.5))) > Decimal(10) ** -15 or abs(energy + Decimal("0.5")) > Decimal(10) ** -60:
        bad.append("an orbit")
    if abs(classic("decay", [1.0], 0.5, 3)[0] / grown(3, 0.5, -1.0, 1.0)[0] - 1) > Decimal(10) ** -80:
        bad.append("the steps of rk4")
    if abs(fitted_order([(10, 1e-3), (100, 1e-7)]) - 4) > 1e-9:
        bad.append("an order")
    return ["self-test"], bad


def run(command, lines):
    done = subprocess.run(command, input="\n".join(lines) + "\n", text=True, stdout=subprocess.PIPE, check=True)
    return done.stdout.splitlines()


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--self-test", action="store_true")
    parser.add_argument("--report")
    parser.add_argument("--largest", type=int, default=10000)
    parser.add_argument("--same-as", help="a program that must print the same numbers as the command")
    parser.add_argument("module", nargs="?", choices=("interpolate", "integrate", "root", "optimize", "ode"))
    parser.add_argument("command", nargs="*")
    options = parser.parse_args()
    if options.self_test == bool(options.command):
        parser.error("give either --self-test or a module and a command")
    if options.self_test:
        report, problems = self_test()
    else:
        if options.module == "interpolate":
            every = [*curve_cases(list(UNITS), options.largest), *sample_cases(list(UNITS), options.largest)]
            lines, check = [case.line() for case in every], check_curves
        else:
            make, line, check = {
                "integrate": (integral_cases, integral_line, check_integrals),
                "root": (zero_cases, zero_line, check_zeros),
                "optimize": (minimum_cases, minimum_line, check_minima),
                "ode": (ode_cases, ode_line, check_odes),
            }[options.module]
            every = list(make())
            if options.largest < 10000:
                # A million and 300,000 steps take the interpreter too long.
                every = [case for case in every if case[0] not in ("compared", "energy")]
            lines = [line(case) for case in every]
        found = run(options.command, lines)
        report, problems = check(every, found)
        if options.same_as:
            for line, one, other in zip(lines, found, run([options.same_as], lines), strict=True):
                if one != other:
                    problems.append(f"{line[:80]}: not the numbers of {options.same_as}")
    text = "\n".join(report + problems) + "\n"
    print(text, end="")
    if options.report:
        with open(options.report, "w", encoding="utf-8") as out:
            out.write(text)
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
