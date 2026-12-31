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
import decimal
import math
import struct
import subprocess
import sys
from decimal import Decimal
from fractions import Fraction
from operator import mul

SIZES = (1, 2, 3, 8, 33, 100)
SEEDS = (20261229, 10)
# Room for squares of numbers from 1e-150 to 1e150.
decimal.setcontext(decimal.Context(prec=60, Emin=-99999, Emax=99999))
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


def reference_eigenvalues(n, a, tiny=Decimal(10) ** -55):
    """Eigenvalues of a symmetric matrix in 60-digit arithmetic, ascending.

    A separate, textbook version: reflections, then implicit QL without vectors.
    """
    zero, one = Decimal(0), Decimal(1)
    a = [[Decimal(x.numerator) / x.denominator for x in map(Fraction, a[i * n:(i + 1) * n])] for i in range(n)]
    for k in range(n - 2):
        v = [a[i][k] if i > k else zero for i in range(n)]
        if not any(v[k + 2:]):
            continue
        length = sum(x * x for x in v).sqrt()
        v[k + 1] += length if v[k + 1] > 0 else -length
        half = sum(x * x for x in v) / 2
        w = [sum(map(mul, row, v)) / half for row in a]
        part = sum(map(mul, v, w)) / (2 * half)
        w = [y - part * x for x, y in zip(v, w)]
        a = [[x - v[i] * w[j] - w[i] * v[j] for j, x in enumerate(row)] for i, row in enumerate(a)]
    d = [a[i][i] for i in range(n)]
    e = [a[i + 1][i] for i in range(n - 1)] + [zero]
    for l in range(n):
        for _ in range(300):
            m = l
            while m < n - 1 and abs(e[m]) > tiny * (abs(d[m]) + abs(d[m + 1])):
                m += 1
            if m == l:
                break
            g = (d[l + 1] - d[l]) / (2 * e[l])
            r = (g * g + one).sqrt()
            g = d[m] - d[l] + e[l] / (g + r if g >= 0 else g - r)
            s, c, p, i = one, one, zero, m - 1
            while i >= l:
                f, b = s * e[i], c * e[i]
                r = e[i + 1] = (f * f + g * g).sqrt()
                if r == 0:
                    d[i + 1] -= p
                    break
                s, c, g = f / r, g / r, d[i + 1] - p
                r = (d[i] - g) * s + 2 * c * b
                p = s * r
                d[i + 1], g, i = g + p, c * r - b, i - 1
            else:
                d[l] -= p
                e[l] = g
            e[m] = zero
        else:
            raise AssertionError("the reference did not converge")
    return [Fraction(x) for x in sorted(d)]


def reference_singular_values(rows, cols, a):
    """Singular values, descending, as roots of the eigenvalues of A At or At A.

    Squaring halves the correct digits, so this works with 120.
    """
    if rows < cols:
        rows, cols, a = cols, rows, [a[i * cols + j] for j in range(cols) for i in range(rows)]
    m = Matrix.of(rows, cols, a)
    gram = m.transposed().times(m)
    scale = Fraction(2) ** gram.exponent
    with decimal.localcontext() as context:
        context.prec = 120
        squares = reference_eigenvalues(cols, [x * scale for x in gram.whole], Decimal(10) ** -112)
    return [root(max(x, Fraction(0))) for x in reversed(squares)]


def reference_condition(n, a):
    """The exact 1-norm condition number of a square matrix, or None when it is singular."""
    rows = [[Decimal(x.numerator) / x.denominator for x in map(Fraction, a[i * n:(i + 1) * n])] for i in range(n)]
    sums = max(sum(abs(row[j]) for row in rows) for j in range(n))
    rows = [row + [Decimal(int(i == j)) for j in range(n)] for i, row in enumerate(rows)]
    for k in range(n):
        p = max(range(k, n), key=lambda i: abs(rows[i][k]))
        if abs(rows[p][k]) <= sums * Decimal(10) ** -50 and not (n > 1 and rows[p][k] and not any(rows[p][:k] + rows[p][k + 1:n])):
            return None
        rows[k], rows[p] = rows[p], rows[k]
        pivot = [x / rows[k][k] for x in rows[k]]
        rows[k] = pivot
        for i in range(n):
            if i != k and rows[i][k]:
                factor = rows[i][k]
                rows[i] = [x - factor * y if y else x for x, y in zip(rows[i], pivot)]
    return Fraction(sums * max(sum(abs(row[n + j]) for row in rows) for j in range(n)))


class Case:
    def __init__(self, routine, kind, name, rows, cols, a, b=(), answer=None, solve_limit=True):
        self.routine, self.kind, self.name = routine, kind, name
        self.rows, self.cols = rows, cols
        self.a = [rounded(kind, x) for x in a]
        self.b = [rounded(kind, x) for x in b]
        # True when there must be a result, False when there must be none.
        self.answer, self.solve_limit = answer, solve_limit
        self.eigenvalues, self.rank = None, None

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
    if case.routine == "eigen-symmetric":
        n = case.rows
        values, vectors = parts
        assert len(values) == n and all(x <= y for x, y in zip(values, values[1:])), "values do not ascend"
        if case.eigenvalues is None:
            case.eigenvalues = reference_eigenvalues(n, case.a)
        exact = case.eigenvalues
        error = max(abs(Fraction(x) - y) for x, y in zip(values, exact))
        v = Matrix.of(n, n, vectors)
        products = Matrix.of(n, n, [Fraction(x) * Fraction(values[i % n]) for i, x in enumerate(vectors)])
        return {
            "eigenvalues": (share(error, max(map(abs, exact))), 10 * k * u),
            "AV-VL": (share(norm(a.times(v).minus(products)), size), 20 * k * u),
            "VtV-I": (norm(v.transposed().times(v).minus(Matrix.identity(n))), 20 * k * u),
        }
    if case.routine == "qr-pivoted":
        order, (rank,), q, r = parts
        steps, cols = min(case.rows, case.cols), case.cols
        assert sorted(order) == list(range(cols)), "not an order of the columns"
        assert all(r[i * cols + j] == 0 for i in range(steps) for j in range(min(i, cols))), "not triangular"
        assert case.rank is None or rank == case.rank, f"rank {rank} instead of {case.rank}"
        diagonal = [abs(Fraction(r[i * cols + i])) for i in range(steps)]
        # Equal lengths can come out in another order by rounding.
        assert all(y <= x * (1 + 100 * k * u) for x, y in zip(diagonal, diagonal[1:])), "the diagonal does not descend"
        ordered = Matrix.of(case.rows, cols, [case.a[i * cols + j] for i in range(case.rows) for j in order])
        q, r = Matrix.of(case.rows, steps, q), Matrix.of(steps, cols, r)
        return {
            "AP-QR": (share(norm(ordered.minus(q.times(r))), size), 10 * k * u),
            "QtQ-I": (norm(q.transposed().times(q).minus(Matrix.identity(steps))), 20 * k * u),
        }
    if case.routine == "condition":
        assert parts[0] is not None, "no condition number"
        (condition,), estimate = parts
        if case.eigenvalues is None:
            case.eigenvalues = reference_singular_values(case.rows, case.cols, case.a), reference_condition(case.rows, case.a)
        values, true = case.eigenvalues
        found = {}
        # Both singular values can be off by 10 k u times the largest one.
        if values[-1] and values[0] / values[-1] * 1000 * k * u < 1:
            exact = values[0] / values[-1]
            found["condition"] = (share(abs(Fraction(condition) - exact), exact), 25 * k * u * exact)
        if true is not None and true < 10 ** 10 and true * 1000 * k * u < 1:
            assert estimate is not None, "no estimate"
            low, high = Fraction(1, 10), 1 + Fraction(1, 10 ** 6)
            if case.kind == "F32":
                high += 25 * k * u * true
            part = Fraction(estimate[0]) / true
            assert part >= low, f"the estimate is only {float(part):.3g} of the true value"
            found["estimate"] = (part, high)
        return found
    if case.routine == "least-squares-svd":
        (x,) = parts
        x = [Fraction(y) for y in x]
        b = case.b[:-1]
        if case.name == "ones":
            # All unknowns are the same: the mean of b, shared by the columns.
            exact = sum(map(Fraction, b)) / (case.rows * case.cols)
            return {"shortest": (share(max(abs(y - exact) for y in x), abs(exact)), 50 * k * u)}
        b, m = Matrix.of(case.rows, 1, b), Matrix.of(case.cols, 1, x)
        slope = norm(a.transposed().times(b.minus(a.times(m))))
        found = {"At(b-Ax)": (share(slope, size * (size * norm(m) + norm(b))), 20 * k * u)}
        if case.name == "repeated-columns":
            # Equal columns get equal shares in the shortest solution.
            found["shortest"] = (share(abs(x[0] - x[-1]), norm(m)), 20 * k * u)
        return found
    if case.routine == "eigen":
        n = case.rows
        re, im, real, imaginary = parts
        assert len(re) == len(im) == n, "wrong number of eigenvalues"
        real, imaginary = Matrix.of(n, n, real), Matrix.of(n, n, imaginary)
        re, im = ([Fraction(x) for x in xs] for xs in (re, im))
        across = [Matrix.of(n, n, [x if i == j else 0 for i, x in enumerate(xs) for j in range(n)]) for xs in (re, im)]
        first = a.times(real).minus(real.times(across[0]).minus(imaginary.times(across[1])))
        second = a.times(imaginary).minus(real.times(across[1])).minus(imaginary.times(across[0]))
        lengths = [real.transposed().row(j) for j in range(n)], [imaginary.transposed().row(j) for j in range(n)]
        squares = [sum(x * x for x in xs) * Fraction(2) ** (2 * m.exponent) for m, part in zip((real, imaginary), lengths) for xs in part]
        apart = max(abs(root(x + y) - 1) for x, y in zip(squares, squares[n:]))
        trace = sum(Fraction(x) for x in case.a[::n + 1])
        return {
            "AV-VL": (share(root(first.square_sum() + second.square_sum()), size), 50 * k * u),
            "length": (apart, 20 * k * u),
            # Finds a value given twice in place of another. Its limit is what
            # the one above allows for every value, not part of the contract.
            "sum": (share(abs(sum(re) - trace) + abs(sum(im)), size), 50 * k * k * u),
        }
    if case.routine == "svd":
        steps = min(case.rows, case.cols)
        values, left, right = parts
        assert len(values) == steps and all(x >= y for x, y in zip(values, [*values[1:], 0])), "values do not descend"
        left, right = Matrix.of(case.rows, steps, left), Matrix.of(case.cols, steps, right)
        if case.eigenvalues is None:
            case.eigenvalues = reference_singular_values(case.rows, case.cols, case.a)
        exact = case.eigenvalues
        error = max(abs(Fraction(x) - y) for x, y in zip(values, exact))
        scaled = Matrix.of(steps, steps, [x if i == j else 0.0 for i, x in enumerate(values) for j in range(steps)])
        one = Matrix.identity(steps)
        apart = max(norm(m.transposed().times(m).minus(one)) for m in (left, right))
        return {
            "singular values": (share(error, exact[0]), 10 * k * u),
            "A-USVt": (share(norm(a.minus(left.times(scaled).times(right.transposed()))), size), 20 * k * u),
            "UtU-I, VtV-I": (apart, 20 * k * u),
        }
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
    found = [found[i:i + 3] for i in range(0, len(found), 3)]
    return [sum(map(Fraction, xs)) if math.isfinite(xs[0]) else xs[0] for xs in found]


def parse(case, line):
    """The parts of a result, with None for a missing one."""
    parts = [part.split() for part in line.split(";")[:-1]]
    if parts == [["none"]]:
        return None
    first = {"lu": 1, "qr-pivoted": 2}.get(case.routine, 0)
    result = [[int(w) for w in part] for part in parts[:first]]
    for part in parts[first:]:
        result.append(None if part == ["none"] else numbers_of(case.kind, part))
    assert len(result) == {"lu": 3, "cholesky": 1, "qr": 3, "eigen-symmetric": 2, "svd": 3, "eigen": 4, "qr-pivoted": 4, "condition": 2, "least-squares-svd": 1}[case.routine], "wrong number of parts"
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
            if case.routine == "eigen":
                # A part can hold rounding errors only, so scaling it would change
                # nothing. Eigenvalues change in proportion to the matrix instead,
                # and small vector parts stay.
                place = max(range(len(part)), key=lambda i: abs(part[i]))
                if index < 2:
                    more = 4 * (Fraction(change) - 1) * max(abs(Fraction(x)) for x in case.a)
                    copy[index][place] = Fraction(part[place]) + more
                elif abs(part[place]) > 0.2:
                    copy[index][place] *= change
                else:
                    continue
                yield index, copy
                continue
            place = max(range(len(part)), key=lambda i: abs(part[i]))
            if case.routine == "condition" and (index == 1 or "condition" not in ratios(case, parts)):
                continue
            if case.routine == "condition":
                copy[index][0] = Fraction(part[0]) * (1 + (Fraction(change) - 1) * Fraction(part[0]))
            elif index == 2 and case.routine in ("lu", "qr") or case.routine == "least-squares-svd":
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
                tolerance = 100.0 * n * 2.0 ** -FORMATS[kind][2]
                yield Case("condition", kind, name, n, n, a)
                pivoted = Case("qr-pivoted", kind, name, n, n, a, [tolerance], True)
                pivoted.rank = {"zero": 0, "ones": 1, "repeated-columns": n - 1, "identity": n, "second-difference": n}.get(name)
                yield pivoted
                if name != "diagonal":
                    yield Case("least-squares-svd", kind, name, n, n, a, [*b, tolerance], True)
                if name != "growth":
                    yield Case("eigen", kind, name, n, n, a, (), True)
                    yield Case("svd", kind, name, n, n, a, (), True)
            for name in ("identity", "zero", "diagonal", "second-difference", "hilbert"):
                if name in square:
                    definite = name != "zero"
                    if name == "hilbert" and n > {"F32": 3, "F64": 8, "F128": 12}[kind]:
                        definite = None
                    yield Case("cholesky", kind, name, n, n, square[name][0], (), definite)
            for name, (a, _) in square.items():
                if name in ("repeated-columns", "growth"):
                    continue
                # Only random matrices change: they take their lower triangle.
                a = [a[max(i, j) * n + min(i, j)] for i in range(n) for j in range(n)]
                yield Case("eigen-symmetric", kind, name, n, n, a, (), True)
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
                    yield Case("svd", kind, f"tall-{seed}", n, other, a, (), True)
                    for shape in ((n, other), (other, n)):
                        pivoted = Case("qr-pivoted", kind, f"random-{seed}", *shape, a, [tolerance], True)
                        pivoted.rank = other
                        yield pivoted
                        yield Case("least-squares-svd", kind, f"random-{seed}", *shape, a, [*b[:shape[0]], tolerance], True)
                    yield Case("svd", kind, f"wide-{seed}", other, n, a, (), True)
        for n in SIZES[1:]:
            jordan = [2.0 if i == j else float(j == i + 1) for i in range(n) for j in range(n)]
            yield Case("eigen", kind, "jordan", n, n, jordan, (), True)
            # Its eigenvalues are the n complex roots of 1.
            cycle = [float(j == (i + 1) % n) for i in range(n) for j in range(n)]
            yield Case("eigen", kind, "cycle", n, n, cycle, (), True)
        # The companion matrix of (x - 1) (x - 2) ... (x - 8), whose elements
        # differ in size.
        factors = [1]
        for r in range(1, 9):
            factors = [x - r * y for x, y in zip([*factors, 0], [0, *factors])]
        companion = [float(-factors[j + 1]) if i == 0 else float(j == i - 1) for i in range(8) for j in range(8)]
        yield Case("eigen", kind, "companion", 8, 8, companion, (), True)
        yield Case("eigen", kind, "rotation", 2, 2, [0.6, -0.8, 0.8, 0.6], (), True)
        yield Case("eigen", kind, "infinite", 2, 2, [math.inf, 0.0, 0.0, 1.0], (), False)
        yield Case("eigen", kind, "nan", 2, 2, [1.0, 0.0, math.nan, 1.0], (), False)
        tiny = {"F32": 2e-4, "F64": 1e-8, "F128": 1e-17}[kind]
        a = [1.0] * 3 + [tiny if i == j else 0.0 for i in range(3) for j in range(3)]
        yield Case("qr", kind, "lauchli", 4, 3, a, numbers(10, 4), True)
        yield Case("svd", kind, "lauchli", 4, 3, a, (), True)
        yield Case("svd", kind, "infinite", 2, 2, [math.inf, 0.0, 0.0, 1.0], (), False)
        yield Case("svd", kind, "nan", 2, 2, [1.0, 0.0, math.nan, 1.0], (), False)
        yield Case("cholesky", kind, "indefinite", 2, 2, [1.0, 2.0, 2.0, 1.0], (), False)
        yield Case("eigen-symmetric", kind, "infinite", 2, 2, [math.inf, 0.0, 0.0, 1.0], (), False)
        yield Case("eigen-symmetric", kind, "nan", 2, 2, [1.0, math.nan, math.nan, 1.0], (), False)


def run(answer, largest, kinds, quick=False, share=(0, 1)):
    """Check every case of these types up to `largest` rows; `answer` maps input lines to output lines.

    `quick` leaves out general eigenvalues above 33 rows, which plain Python finds slowly.
    `share` is (i, n): of the cases in order of size and routine, take every n-th from case i on.
    """
    known = {}

    def numbers(seed, count):
        if (seed, count) not in known:
            line = answer([f"numbers {seed} {count}"])[0]
            known[seed, count] = [decode("F64", int(w)) for w in line.split(";")[0].split()]
        return known[seed, count]

    every = [case for case in cases(numbers, kinds) if max(case.rows, case.cols) <= largest]
    if quick:
        every = [case for case in every if case.routine != "eigen" or case.rows <= 33]
    first, count = share
    if count > 1:
        every = sorted(every, key=lambda case: (max(case.rows, case.cols), case.routine))[first::count]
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
    if routine == "eigen-symmetric":
        # Cyclic Jacobi, a different method from the library's.
        if not all(map(math.isfinite, xs)):
            return "none ;"
        v = [[float(i == j) for j in range(rows)] for i in range(rows)]
        for _ in range(60):
            moved = False
            for p in range(rows):
                for q in range(p + 1, rows):
                    if abs(a[p][q]) <= 2.0 ** -FORMATS[kind][2] / 4 * math.sqrt(abs(a[p][p])) * math.sqrt(abs(a[q][q])):
                        continue
                    if abs(a[p][q]) <= 2.0 ** -60 * max(abs(a[p][p]), abs(a[q][q])):
                        continue
                    moved = True
                    z = (a[q][q] - a[p][p]) / (2 * a[p][q])
                    t = math.copysign(1.0, z) / (abs(z) + math.hypot(1.0, z))
                    c = 1 / math.hypot(1.0, t)
                    s = c * t
                    for m in (a, v):
                        for row in m:
                            row[p], row[q] = c * row[p] - s * row[q], s * row[p] + c * row[q]
                    a[p], a[q] = ([c * x - s * y for x, y in zip(a[p], a[q])], [s * x + c * y for x, y in zip(a[p], a[q])])
                    a[p][q] = a[q][p] = 0.0
            if not moved:
                break
        order = sorted(range(rows), key=lambda i: a[i][i])
        return show([f(a[i][i]) for i in order]) + " " + show([f(row[i]) for row in v for i in order])
    if routine in ("condition", "least-squares-svd"):
        answer = python_answer(f"svd {kind} {rows} {cols} " + " ".join(rest[3:3 + rows * cols]))
        values, left, right = parse(Case("svd", kind, "", rows, cols, ()), answer)
        if routine == "condition":
            true = reference_condition(rows, xs)
            ratio = values[0] / values[-1] if values[-1] else math.inf
            return show([f(ratio)]) + " " + ("none ;" if true is None or true > 1e30 else show([f(true)]))
        steps, x = len(values), [0.0] * cols
        for j, value in enumerate(values):
            if value > values[0] * b[rows]:
                part = math.fsum(left[i * steps + j] * b[i] for i in range(rows)) / value
                x = [y + part * right[i * steps + j] for i, y in enumerate(x)]
        return show(map(f, x))
    if routine == "eigen":
        # Single-shift QR in complex numbers, without the library's balancing.
        if not all(map(math.isfinite, xs)):
            return "none ;"
        n, largest = rows, max(map(abs, xs)) or 1.0
        t = [[complex(x / largest) for x in row] for row in a]
        q = [[complex(i == j) for j in range(n)] for i in range(n)]

        def turn(p, r, c, s):
            above, below = t[p], t[r]
            t[p] = [c * x + s * y for x, y in zip(above, below)]
            t[r] = [c * y - s.conjugate() * x for x, y in zip(above, below)]

        def turn_columns(p, r, c, s):
            for m in (t, q):
                for row in m:
                    x, y = row[p], row[r]
                    row[p], row[r] = c * x + s.conjugate() * y, c * y - s * x

        def rotation(x, y):
            length = math.hypot(abs(x), abs(y))
            if abs(x) == 0:
                return 0.0, 1.0 + 0j
            return abs(x) / length, x / abs(x) * y.conjugate() / length

        for k in range(n - 2):
            for i in range(k + 2, n):
                if t[i][k]:
                    c, s = rotation(t[k + 1][k], t[i][k])
                    turn(k + 1, i, c, s)
                    turn_columns(k + 1, i, c, s)
                    t[i][k] = 0j
        hi, tries = n - 1, 0
        while hi > 0:
            l = hi
            # The largest element is 1, so 2^-60 is below its rounding error.
            while l > 0 and abs(t[l][l - 1]) > max(2.0 ** -60, 2.0 ** -53 * (abs(t[l][l]) + abs(t[l - 1][l - 1]))):
                l -= 1
            if l > 0:
                t[l][l - 1] = 0j
            if l == hi:
                hi, tries = hi - 1, 0
                continue
            tries += 1
            assert tries < 300, "the Python version did not converge"
            x, y, z, w = t[hi - 1][hi - 1], t[hi - 1][hi], t[hi][hi - 1], t[hi][hi]
            half = (x - w) / 2
            r = (half * half + y * z) ** 0.5
            shift = min((x + w) / 2 + r, (x + w) / 2 - r, key=lambda v: abs(v - w))
            if tries % 10 == 0:
                shift = w + abs(z)
            for i in range(n):
                t[i][i] -= shift
            turns = []
            for i in range(l, hi):
                c, s = rotation(t[i][i], t[i + 1][i])
                turn(i, i + 1, c, s)
                turns.append((i, c, s))
            for i, c, s in turns:
                turn_columns(i, i + 1, c, s)
            for i in range(n):
                t[i][i] += shift
        values, vectors = [t[i][i] for i in range(n)], []
        for k in range(n):
            x = [0j] * n
            x[k] = 1 + 0j
            for i in reversed(range(k)):
                by = t[i][i] - values[k]
                x[i] = -sum(map(mul, t[i][i + 1:k + 1], x[i + 1:k + 1])) / (by if abs(by) > 2.0 ** -53 else 2.0 ** -53)
                size = abs(x[i])
                if size > 1e100:
                    x = [y / size for y in x]
            size = max(map(abs, x))
            y = [sum(p * r / size for p, r in zip(row, x)) for row in q]
            length = math.hypot(*map(abs, y))
            vectors.append([v / length for v in y])
        flat = [vectors[j][i] for i in range(n) for j in range(n)]
        parts = [v.real * largest for v in values], [v.imag * largest for v in values], [v.real for v in flat], [v.imag for v in flat]
        return " ".join(show([f(x) for x in part]) for part in parts)
    if routine == "svd":
        # One-sided Jacobi on the matrix itself, without the library's QR step.
        if not all(map(math.isfinite, xs)):
            return "none ;"
        long, short = max(rows, cols), min(rows, cols)
        g = a if cols > rows else [list(column) for column in zip(*a)]
        g = [row + [float(i == j) for j in range(short)] for i, row in enumerate(g)]
        for _ in range(60):
            moved = False
            for i in range(short):
                for j in range(i + 1, short):
                    p, q = math.hypot(*g[i][:long]), math.hypot(*g[j][:long])
                    if p < q:
                        g[i], g[j], p, q = g[j], g[i], q, p
                    if q <= 1e-18 * p:
                        continue
                    cosine = math.fsum((x / p) * (y / q) for x, y in zip(g[i][:long], g[j][:long]))
                    if abs(cosine) <= 2.0 ** -52:
                        continue
                    moved = True
                    z = (q / p - p / q) / (2 * cosine)
                    t = math.copysign(1.0, z) / (abs(z) + math.hypot(1.0, z))
                    c = 1 / math.hypot(1.0, t)
                    s = c * t
                    g[i], g[j] = ([c * x - s * y for x, y in zip(g[i], g[j])], [s * x + c * y for x, y in zip(g[i], g[j])])
            if not moved:
                break
        values = [math.hypot(*row[:long]) for row in g]
        order = sorted(range(short), key=lambda i: -values[i])
        first, second, place = [], [], 0
        for i in order:
            u = [x / values[i] for x in g[i][:long]] if values[i] > 1e-17 * values[order[0]] else None
            while u is None:
                u, place = [float(k == place) for k in range(long)], place + 1
                for _ in range(2):
                    for other in first:
                        part = math.fsum(map(mul, other, u))
                        u = [x - part * y for x, y in zip(u, other)]
                length = math.hypot(*u)
                u = [x / length for x in u] if length > 0.5 / math.sqrt(long) else None
            first.append(u)
            second.append(g[i][long:])
        left, right = (second, first) if cols > rows else (first, second)
        parts = [values[i] for i in order], [x for row in zip(*left) for x in row], [x for row in zip(*right) for x in row]
        return " ".join(show([f(x) for x in part]) for part in parts)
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

    order = list(range(cols))
    for k in range(steps):
        if routine == "qr-pivoted":
            best = max(range(k, cols), key=lambda j: math.hypot(*(a[i][j] for i in range(k, rows))))
            for row in [*a, order]:
                row[k], row[best] = row[best], row[k]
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
    if routine == "qr-pivoted":
        rank = sum(abs(a[k][k]) > abs(a[0][0]) * b[0] for k in range(steps))
        return " ".join(map(str, order)) + f" ; {rank} ; " + text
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
    parser.add_argument("--type", choices=list(FORMATS), help="check only this type")
    parser.add_argument("--share", default="1/1", help="check only share I of N, written I/N")
    parser.add_argument("--same-as", help="a program that must print the same numbers as the command")
    parser.add_argument("command", nargs="*")
    options = parser.parse_args()
    if options.self_test == bool(options.command):
        parser.error("give either --self-test or a command")

    if options.self_test and options.same_as:
        parser.error("--same-as needs a command")
    index, count = map(int, options.share.split("/"))
    if not 1 <= index <= count:
        parser.error("--share takes I/N with I from 1 to N")

    # Plain Python has no F128.
    kinds = [kind for kind in FORMATS if options.type in (None, kind) and not (options.self_test and kind == "F128")]

    def answer(lines):
        if options.self_test:
            return [python_answer(line) for line in lines]
        outputs = []
        for command in [options.command, *([[options.same_as]] if options.same_as else [])]:
            done = subprocess.run(command, input="\n".join(lines) + "\n", text=True, stdout=subprocess.PIPE, check=True)
            outputs.append(done.stdout.splitlines())
        if options.same_as:
            found, expected = outputs
            assert len(found) == len(expected), f"{len(found)} lines, but {len(expected)} from {options.same_as}"
            for line, one, other in zip(lines, found, expected):
                if one != other:
                    differences.append(f"{' '.join(line.split()[:4])}: not the numbers of {options.same_as}")
        return outputs[0]

    differences = []
    report, problems = run(answer, options.largest, kinds, options.self_test, (index - 1, count))
    problems += differences
    text = "\n".join(report + problems) + "\n"
    print(text, end="")
    if options.report:
        with open(options.report, "w", encoding="utf-8") as out:
            out.write(text)
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
