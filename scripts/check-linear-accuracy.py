#!/usr/bin/env python3
"""Check matrix factorizations against docs/measurements/linear-algebra.md.

    check-linear-accuracy.py [--report FILE] [--largest ROWS] -- COMMAND...
    check-linear-accuracy.py --self-test

COMMAND runs tests/fixtures/linear_accuracy.fwp. Every residual is computed with
whole numbers, so the checker adds no rounding of its own. Every result is also
damaged on purpose, and the check of the damaged result must fail. The self-test
checks plain Python versions of the routines, without fwp.
"""
import argparse
import math
import struct
import subprocess
import sys
from fractions import Fraction
from operator import mul

SIZES = (1, 2, 3, 8, 33, 100)
SEEDS = (20261229, 10)
# Each type is read as F64 or F32 encodings; an F128 result is the sum of three.
FORMATS = {"F64": ("<d", "<Q", 53), "F32": ("<f", "<I", 24), "F128": ("<d", "<Q", 113)}


def encode(kind, x):
    number, word, _ = FORMATS[kind]
    return struct.unpack(word, struct.pack(number, x))[0]


def decode(kind, bits):
    number, word, _ = FORMATS[kind]
    return struct.unpack(number, struct.pack(word, bits))[0]


def rounded(kind, x):
    return decode(kind, encode(kind, float(x)))


class Matrix:
    """Whole numbers times one power of two, stored by rows."""

    def __init__(self, rows, cols, whole, exponent):
        self.rows, self.cols, self.whole, self.exponent = rows, cols, whole, exponent

    @classmethod
    def of(cls, rows, cols, numbers):
        assert len(numbers) == rows * cols, "wrong number of elements"
        ratios = [x.as_integer_ratio() for x in numbers]
        power = max((d.bit_length() - 1 for _, d in ratios), default=0)
        whole = [n << (power - d.bit_length() + 1) for n, d in ratios]
        return cls(rows, cols, whole, -power)

    @classmethod
    def identity(cls, n):
        return cls(n, n, [int(i == j) for i in range(n) for j in range(n)], 0)

    def row(self, i):
        return self.whole[i * self.cols:(i + 1) * self.cols]

    def transposed(self):
        whole = [self.whole[i * self.cols + j] for j in range(self.cols) for i in range(self.rows)]
        return Matrix(self.cols, self.rows, whole, self.exponent)

    def times(self, other):
        assert self.cols == other.rows
        columns = other.transposed()
        columns = [columns.row(j) for j in range(columns.rows)]
        whole = []
        for i in range(self.rows):
            row = self.row(i)
            whole.extend(sum(map(mul, row, column)) for column in columns)
        return Matrix(self.rows, other.cols, whole, self.exponent + other.exponent)

    def minus(self, other):
        assert (self.rows, self.cols) == (other.rows, other.cols)
        exponent = min(self.exponent, other.exponent)
        a, b = self.exponent - exponent, other.exponent - exponent
        whole = [(x << a) - (y << b) for x, y in zip(self.whole, other.whole)]
        return Matrix(self.rows, self.cols, whole, exponent)

    def square_sum(self):
        return Fraction(sum(x * x for x in self.whole)) * Fraction(2) ** (2 * self.exponent)

    def row_sums(self):
        scale = Fraction(2) ** self.exponent
        return [sum(map(abs, self.row(i))) * scale for i in range(self.rows)]


def root(x):
    """A square root of a fraction, to more than 60 digits."""
    if x == 0:
        return Fraction(0)
    shift = max(0, 440 - x.numerator.bit_length() + x.denominator.bit_length())
    shift += shift % 2
    whole = math.isqrt((x.numerator << shift) // x.denominator)
    return Fraction(whole, 1 << (shift // 2))


def norm(m):
    return root(m.square_sum())


class Case:
    def __init__(self, routine, kind, name, rows, cols, a, b=(), answer=None, solve_limit=True):
        self.routine, self.kind, self.name = routine, kind, name
        self.rows, self.cols = rows, cols
        self.a = [rounded(kind, x) for x in a]
        self.b = [rounded(kind, x) for x in b]
        # True when there must be a result, False when there must be none.
        self.answer, self.solve_limit = answer, solve_limit

    def line(self):
        words = [encode(self.kind, x) for x in self.a + self.b]
        return " ".join(map(str, [self.routine, self.kind, self.rows, self.cols, *words]))

    def label(self):
        return f"{self.routine} {self.kind} {self.name} {self.rows}x{self.cols}"


def ratios(case, parts):
    """The quantities of the contract, as name -> (value, limit)."""
    kind = case.kind
    u = Fraction(1, 2 ** FORMATS[kind][2])
    k = max(case.rows, case.cols)
    a = Matrix.of(case.rows, case.cols, case.a)
    size = norm(a)

    def share(x, whole):
        if whole == 0:
            return Fraction(0) if x == 0 else Fraction(10) ** 30
        return x / whole

    if case.routine == "lu":
        order, factors, x = parts
        n = case.rows
        assert sorted(order) == list(range(n)), "not an order of the rows"
        low = [1.0 if i == j else factors[i * n + j] if j < i else 0.0 for i in range(n) for j in range(n)]
        high = [factors[i * n + j] if j >= i else 0.0 for i in range(n) for j in range(n)]
        low, high = Matrix.of(n, n, low), Matrix.of(n, n, high)
        permuted = Matrix.of(n, n, [case.a[i * n + j] for i in order for j in range(n)])
        found = {"PA-LU": (share(norm(permuted.minus(low.times(high))), norm(low) * norm(high)), k * u)}
        b, x = Matrix.of(n, 1, case.b), Matrix.of(n, 1, x)
        residual = max(b.minus(a.times(x)).row_sums())
        whole = max(a.row_sums()) * max(x.row_sums()) + max(b.row_sums())
        if case.solve_limit:
            found["b-Ax"] = (share(residual, whole), 10 * k * u)
        return found
    if case.routine == "cholesky":
        n = case.rows
        (factor,) = parts
        assert all(factor[i * n + j] == 0 for i in range(n) for j in range(i + 1, n)), "not triangular"
        low = Matrix.of(n, n, factor)
        return {"A-LLt": (share(norm(a.minus(low.times(low.transposed()))), size), 10 * k * u)}
    q, r, x = parts
    steps = min(case.rows, case.cols)
    assert all(r[i * case.cols + j] == 0 for i in range(steps) for j in range(min(i, case.cols))), "not triangular"
    q, r = Matrix.of(case.rows, steps, q), Matrix.of(steps, case.cols, r)
    found = {
        "A-QR": (share(norm(a.minus(q.times(r))), size), 10 * k * u),
        "QtQ-I": (norm(q.transposed().times(q).minus(Matrix.identity(steps))), 20 * k * u),
    }
    if x is not None:
        b, x = Matrix.of(case.rows, 1, case.b), Matrix.of(case.cols, 1, x)
        slope = norm(a.transposed().times(b.minus(a.times(x))))
        found["At(b-Ax)"] = (share(slope, size * (size * norm(x) + norm(b))), 20 * k * u)
    return found


def numbers_of(kind, words):
    found = [decode(kind, int(w)) for w in words]
    if kind != "F128":
        return found
    assert len(found) % 3 == 0, "an F128 has three parts"
    return [sum(map(Fraction, found[i:i + 3])) for i in range(0, len(found), 3)]


def parse(case, line):
    """The parts of a result, with None for a missing one."""
    parts = [part.split() for part in line.split(";")[:-1]]
    if parts == [["none"]]:
        return None
    first = 1 if case.routine == "lu" else 0
    result = [[int(w) for w in part] for part in parts[:first]]
    for part in parts[first:]:
        result.append(None if part == ["none"] else numbers_of(case.kind, part))
    assert len(result) == {"lu": 3, "cholesky": 1, "qr": 3}[case.routine], "wrong number of parts"
    return result


def damaged(case, parts):
    """Copies of the result, each with one number of one part changed.

    In factors it is the largest number. In a solution it is the unknown of the
    largest column, because the residual hardly depends on the others when columns
    differ in size.
    """
    change = 1 + Fraction(4096 * max(case.rows, case.cols), 2 ** FORMATS[case.kind][2])
    if case.kind != "F128":
        change = float(change)
    for index, part in enumerate(parts):
        if part and not isinstance(part[0], int) and any(part):
            if case.routine == "lu" and index == 2 and not case.solve_limit:
                continue
            copy = [None if p is None else list(p) for p in parts]
            place = max(range(len(part)), key=lambda i: abs(part[i]))
            if index == 2:
                sizes = [max(abs(x) for x in case.a[j::case.cols]) for j in range(case.cols)]
                copy[index][sizes.index(max(sizes))] += max(abs(x) for x in part)
            else:
                copy[index][place] *= change
            yield index, copy


def failures(case, parts):
    try:
        return [(name, value, limit) for name, (value, limit) in ratios(case, parts).items() if value > limit]
    except (AssertionError, OverflowError, ValueError) as problem:
        return [(str(problem), None, None)]


def cases(numbers, kinds=tuple(FORMATS)):
    """All matrices of the contract; `numbers(seed, count)` gives random ones."""
    for kind in kinds:
        reach = 15 if kind == "F32" else 150
        for n in sorted({*SIZES, 12, 21}):
            b = numbers(20261229, n)
            square = {}
            if n in SIZES:
                for seed in SEEDS:
                    square[f"random-{seed}"] = numbers(seed, n * n), True
                one = [float(i == j) for i in range(n) for j in range(n)]
                square["identity"] = one, True
                square["zero"] = [0.0] * (n * n), False
                spread = [10.0 ** (reach * (2 * i / max(1, n - 1) - 1)) for i in range(n)]
                square["diagonal"] = [spread[i] if i == j else 0.0 for i in range(n) for j in range(n)], True
                if n > 1:
                    twin = list(numbers(10, n * n))
                    for i in range(n):
                        twin[i * n + n - 1] = twin[i * n]
                    # Rounding can leave a small pivot instead of zero, so LU may
                    # give factors. All ones are eliminated without rounding.
                    square["repeated-columns"] = twin, None
                    square["ones"] = [1.0] * (n * n), False
                square["growth"] = [1.0 if i == j or j == n - 1 else -1.0 if j < i else 0.0
                                    for i in range(n) for j in range(n)], True
                square["second-difference"] = [2.0 if i == j else -1.0 if abs(i - j) == 1 else 0.0
                                               for i in range(n) for j in range(n)], True
            if n <= 12:
                square["hilbert"] = [1.0 / (i + j + 1) for i in range(n) for j in range(n)], True
            if n == 21:
                square["wilkinson"] = [float(abs(i - 10)) if i == j else float(abs(i - j) == 1)
                                       for i in range(n) for j in range(n)], True
            for name, (a, regular) in square.items():
                yield Case("lu", kind, name, n, n, a, b, regular, name != "growth")
                # Rounding decides whether nearly dependent columns count as such.
                nearest = {"zero": False, "repeated-columns": None, "ones": None}.get(name, True)
                yield Case("qr", kind, name, n, n, a, b, nearest)
            for name in ("identity", "zero", "diagonal", "second-difference", "hilbert"):
                if name in square:
                    definite = name != "zero"
                    if name == "hilbert" and n > {"F32": 3, "F64": 8, "F128": 12}[kind]:
                        definite = None
                    yield Case("cholesky", kind, name, n, n, square[name][0], (), definite)
            if n not in SIZES:
                continue
            for seed in SEEDS:
                m = Matrix.of(n, n, [rounded(kind, x) for x in square[f"random-{seed}"][0]])
                gram = m.times(m.transposed())
                scale = Fraction(2) ** gram.exponent
                a = [float(w * scale) + n * (i % (n + 1) == 0) for i, w in enumerate(gram.whole)]
                yield Case("cholesky", kind, f"random-{seed}", n, n, a, (), True)
                other = n // 2 + 1
                if other != n:
                    a = numbers(seed, n * other)
                    yield Case("qr", kind, f"tall-{seed}", n, other, a, b, True)
                    yield Case("qr", kind, f"wide-{seed}", other, n, a, b[:other], False)
        tiny = {"F32": 2e-4, "F64": 1e-8, "F128": 1e-17}[kind]
        a = [1.0] * 3 + [tiny if i == j else 0.0 for i in range(3) for j in range(3)]
        yield Case("qr", kind, "lauchli", 4, 3, a, numbers(10, 4), True)
        yield Case("cholesky", kind, "indefinite", 2, 2, [1.0, 2.0, 2.0, 1.0], (), False)


def run(answer, largest, kinds):
    """Check every case of these types up to `largest` rows; `answer` maps input lines to output lines."""
    known = {}

    def numbers(seed, count):
        if (seed, count) not in known:
            line = answer([f"numbers {seed} {count}"])[0]
            known[seed, count] = [decode("F64", int(w)) for w in line.split(";")[0].split()]
        return known[seed, count]

    every = [case for case in cases(numbers, kinds) if max(case.rows, case.cols) <= largest]
    lines = answer([case.line() for case in every])
    assert len(lines) == len(every), f"{len(lines)} results for {len(every)} cases"
    worst, problems, controls = {}, [], 0
    for case, line in zip(every, lines):
        parts = parse(case, line)
        given = parts is not None and parts[-1] is not None
        if case.answer is not None and given != case.answer:
            problems.append(f"{case.label()}: {'an' if given else 'no'} answer")
        if parts is None:
            continue
        for name, value, limit in failures(case, parts):
            text = "" if value is None else f" is {float(value):.3g}, limit {float(limit):.3g}"
            problems.append(f"{case.label()}: {name}{text}")
        try:
            found = ratios(case, parts)
        except (AssertionError, OverflowError, ValueError):
            continue
        for name, (value, limit) in found.items():
            key = case.routine, case.kind, name
            worst[key] = max(worst.get(key, (-1.0, "")), (float(value / limit), case.label()))
        for index, copy in damaged(case, parts):
            controls += 1
            if not failures(case, copy):
                problems.append(f"{case.label()}: damage to part {index} was not noticed")
    report = [f"{len(every)} cases, {controls} damaged results"]
    for (routine, kind, name), (share, label) in sorted(worst.items()):
        report.append(f"{routine} {kind} {name}: at most {share:.3f} of the limit ({label})")
    return report, problems


def python_answer(line):
    """The routines in plain Python, for the self-test."""
    routine, *rest = line.split()
    if routine == "numbers":
        state, out = int(rest[0]), []
        for _ in range(int(rest[1])):
            state = (state + 0x9E3779B97F4A7C15) % 2 ** 64
            z = (state ^ state >> 30) * 0xBF58476D1CE4E5B9 % 2 ** 64
            z = (z ^ z >> 27) * 0x94D049BB133111EB % 2 ** 64
            out.append(((z ^ z >> 31) >> 11) * 2.0 ** -53)
        return " ".join(str(encode("F64", x)) for x in out) + " ;"
    kind, rows, cols = rest[0], int(rest[1]), int(rest[2])
    xs = [decode(kind, int(w)) for w in rest[3:]]
    a = [xs[i * cols:(i + 1) * cols] for i in range(rows)]
    b = xs[rows * cols:]

    def f(x):
        return rounded(kind, x)

    def show(values):
        return " ".join(str(encode(kind, x)) for x in values) + " ;"

    def back(u, y, n):
        for i in reversed(range(n)):
            for j in range(i + 1, n):
                y[i] = f(y[i] - f(u[i][j] * y[j]))
            y[i] = f(y[i] / u[i][i])
        return y[:n]

    if routine == "lu":
        order = list(range(rows))
        for k in range(rows):
            p = max(range(k, rows), key=lambda i: (abs(a[i][k]), -i))
            if a[p][k] == 0:
                return "none ;"
            a[k], a[p], order[k], order[p] = a[p], a[k], order[p], order[k]
            for i in range(k + 1, rows):
                a[i][k] = f(a[i][k] / a[k][k])
                for j in range(k + 1, rows):
                    a[i][j] = f(a[i][j] - f(a[i][k] * a[k][j]))
        x = [b[i] for i in order]
        for i in range(rows):
            for j in range(i):
                x[i] = f(x[i] - f(a[i][j] * x[j]))
        factors = [x for row in a for x in row]
        return " ".join(map(str, order)) + " ; " + show(factors) + " " + show(back(a, x, rows))
    if routine == "cholesky":
        low = [[0.0] * rows for _ in range(rows)]
        for i in range(rows):
            for j in range(i + 1):
                s = a[i][j]
                for k in range(j):
                    s = f(s - f(low[i][k] * low[j][k]))
                if i == j and not s > 0:
                    return "none ;"
                low[i][j] = f(math.sqrt(s)) if i == j else f(s / low[j][j])
        return show([x for row in low for x in row])
    steps = min(rows, cols)
    reflections = []

    def reflect(m, k, first, v, scale):
        for j in range(first, len(m[0])):
            total = m[k][j]
            for i in range(k + 1, rows):
                total = f(total + f(v[i] * m[i][j]))
            step = f(scale * total)
            m[k][j] = f(m[k][j] - step)
            for i in range(k + 1, rows):
                m[i][j] = f(m[i][j] - f(step * v[i]))

    for k in range(steps):
        size = max(abs(a[i][k]) for i in range(k, rows))
        v, scale = [0.0] * rows, 0.0
        if size:
            total = 0.0
            for i in range(k, rows):
                y = f(a[i][k] / size)
                total = f(total + f(y * y))
            length = f(math.sqrt(total))
            head = f(a[k][k] / size)
            diagonal = -length if head > 0 else length
            scale = f(f(diagonal - head) / diagonal)
            for i in range(k + 1, rows):
                v[i], a[i][k] = f(f(a[i][k] / size) / f(head - diagonal)), 0.0
            a[k][k] = f(size * diagonal)
        reflect(a, k, k + 1, v, scale)
        reflections.append((v, scale))
    q = [[float(i == j) for j in range(steps)] for i in range(rows)]
    for k in reversed(range(steps)):
        reflect(q, k, k, *reflections[k])
    text = show([x for row in q for x in row]) + " " + show([x for row in a[:steps] for x in row])
    if cols > rows or any(a[k][k] == 0 for k in range(cols)):
        return text + " none ;"
    y = [[x] for x in b]
    for k in range(steps):
        reflect(y, k, 0, *reflections[k])
    return text + " " + show(back(a, [row[0] for row in y], cols))


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--self-test", action="store_true")
    parser.add_argument("--report")
    parser.add_argument("--largest", type=int, default=max(SIZES))
    parser.add_argument("command", nargs="*")
    options = parser.parse_args()
    if options.self_test == bool(options.command):
        parser.error("give either --self-test or a command")

    # Plain Python has no F128.
    kinds = [kind for kind in FORMATS if not (options.self_test and kind == "F128")]

    def answer(lines):
        if options.self_test:
            return [python_answer(line) for line in lines]
        done = subprocess.run(options.command, input="\n".join(lines) + "\n", text=True, stdout=subprocess.PIPE, check=True)
        return done.stdout.splitlines()

    report, problems = run(answer, options.largest, kinds)
    text = "\n".join(report + problems) + "\n"
    print(text, end="")
    if options.report:
        with open(options.report, "w", encoding="utf-8") as out:
            out.write(text)
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
