"""Check the transforms of `lib/fourier.fwp` against 60-digit arithmetic.

    check-fourier-accuracy.py [--report FILE] [--largest N] [--same-as PROGRAM] -- COMMAND...
    check-fourier-accuracy.py --self-test

The command is a build of tests/fixtures/fourier_accuracy.fwp, or the interpreter
running it. It reads one line for each case and prints the encodings of the result.
The limits are those of docs/measurements/linear-algebra.md: the error of a whole
result over the size of the exact one, both as the root of the sum of squares. That
contract has no limit for convolution. Here it is the one for other lengths, over
the product of the sizes of both inputs.

Every case also gets a damaged result, which must fail.
"""

import argparse
import math
import random
import struct
import subprocess
import sys
from decimal import Decimal, localcontext

LENGTHS = (*range(1, 65), 97, 100, 127, 128, 243, 625, 1000, 1009, 1024, 2187, 2401, 4096)
UNITS = {"F32": 2.0**-24, "F64": 2.0**-53}
# Fixed-point numbers have this many bits after the point: about 77 digits.
BITS = 256
PI = Decimal("3.14159265358979323846264338327950288419716939937510582097494459230781640628620899862803482534211706798214808651")


def encode(kind, x):
    return struct.unpack("<I" if kind == "F32" else "<Q", struct.pack("<f" if kind == "F32" else "<d", x))[0]


def decode(kind, bits):
    return struct.unpack("<f" if kind == "F32" else "<d", struct.pack("<I" if kind == "F32" else "<Q", bits))[0]


def rounded(kind, x):
    return decode(kind, encode(kind, x))


# ------------------------------------------------------- exact transforms


def first_root(n):
    """The cosine and sine of one n-th of a turn, in fixed point."""
    with localcontext() as context:
        context.prec = 100
        angle = 2 * PI / n
        sums, term = [Decimal(0), Decimal(0)], Decimal(1)
        for k in range(200):
            sums[k % 2] += term if k % 4 < 2 else -term
            term *= angle / (k + 1)
        return tuple(int((x * 2**BITS).to_integral_value()) for x in sums)


ROOTS = {}


def roots(n):
    """All powers of exp(-2 pi i / n)."""
    if n not in ROOTS:
        re, im = first_root(n)
        x, y = 1 << BITS, 0
        table = []
        for _ in range(n):
            table.append((x, -y))
            x, y = (x * re - y * im) >> BITS, (x * im + y * re) >> BITS
        ROOTS[n] = table
    return ROOTS[n]


def exact(xs):
    """The forward transform of pairs of fixed-point numbers."""
    n = len(xs)
    if n <= 1:
        return list(xs)
    p = next((p for p in range(2, math.isqrt(n) + 1) if n % p == 0), n)
    m = n // p
    parts = [exact(xs[j::p]) for j in range(p)] if m > 1 else [[x] for x in xs]
    table, out = roots(n), []
    for k in range(n):
        re = im = 0
        for j, part in enumerate(parts):
            a, b = part[k % m]
            c, d = table[j * k % n]
            re += a * c - b * d
            im += a * d + b * c
        out.append((re >> BITS, im >> BITS))
    return out


def scale_of(numbers):
    """The power of 2 that makes the largest of these numbers about 1."""
    largest = max((abs(x) for x in numbers), default=0.0)
    return math.frexp(largest)[1] if largest else 0


def fixed(x, scale):
    numerator, denominator = x.as_integer_ratio()
    shift = BITS - scale
    return (numerator << shift if shift >= 0 else numerator >> -shift) // denominator


def size(pairs):
    """The root of the sum of squares of fixed-point pairs, as a float."""
    total = sum(a * a + b * b for a, b in pairs)
    return math.sqrt(total >> BITS) / 2.0 ** (BITS / 2) if total else 0.0


# ------------------------------------------------------------------ cases


class Case:
    def __init__(self, routine, kind, name, length, re, im=()):
        self.routine, self.kind, self.name, self.length = routine, kind, name, length
        self.re, self.im = [rounded(kind, x) for x in re], [rounded(kind, x) for x in im]

    def label(self):
        return f"{self.routine} {self.kind} {self.name} {self.length}"

    def line(self):
        words = [encode(self.kind, x) for x in (*self.re, *self.im)]
        return " ".join(map(str, (self.routine, self.kind, self.length, len(self.re), *words)))

    def limit(self):
        """The largest error, and what it is relative to: None for the result."""
        n, u = self.length, UNITS[self.kind]
        if self.routine == "convolve":
            a, b = (math.hypot(*(x / 2.0**self.scale for x in xs)) for xs in (self.re, self.im))
            return 20 * u * max(1.0, math.log2(max(2, len(self.re) + len(self.im)))), a * b
        rest = n
        for p in (2, 3, 5, 7):
            while rest % p == 0:
                rest //= p
        return (5 if rest == 1 else 20) * u * max(1.0, math.log2(n)), None

    def expected(self):
        """The exact result as fixed-point pairs, in units of 2 ** self.scale."""
        self.scale = scale_of((*self.re, *self.im))
        re = [fixed(x, self.scale) for x in self.re]
        im = [fixed(x, self.scale) for x in self.im]
        n = self.length
        if self.routine == "convolve":
            out = [0] * (len(re) + len(im) - 1)
            for i, a in enumerate(re):
                for j, b in enumerate(im):
                    out[i + j] += a * b
            self.scale *= 2
            return [(x >> BITS, 0) for x in out]
        if self.routine == "forward":
            return exact(list(zip(re, im)))
        if self.routine == "forward-real":
            return exact([(x, 0) for x in re])[:n // 2 + 1]
        if self.routine == "inverse-real":
            # The other half of the spectrum follows from the first; the first
            # number and, for an even length, the last one are real.
            im[0] = 0
            if n % 2 == 0:
                im[-1] = 0
            for k in range(n // 2 + 1, n):
                re.append(re[n - k])
                im.append(-im[n - k])
        # Exchanging both parts before and after turns the direction around.
        out = exact(list(zip(im, re)))
        return [(b // n, a // n) for a, b in out]


def signals(kind, n, source):
    reach = 2.0 ** (60 if kind == "F32" else 500)
    noise = [source.random() - 0.5 for _ in range(2 * n)]
    yield "random", noise
    yield "large", [x * reach for x in noise]
    yield "small", [x / reach for x in noise]
    yield "constant", [1.0] * n + [0.0] * n
    yield "impulse", [float(k == n // 3) for k in range(2 * n)]
    yield "uneven", [x * 2.0 ** (-20 * (k % 5)) for k, x in enumerate(noise)]


def cases(largest):
    for kind in UNITS:
        for n in LENGTHS:
            if n > largest:
                continue
            source = random.Random(20261229 * 10000 + n)
            for name, xs in signals(kind, n, source):
                re, im = xs[:n], xs[n:]
                yield Case("forward", kind, name, n, re, im)
                yield Case("inverse", kind, name, n, re, im)
                yield Case("forward-real", kind, name, n, re)
                # The spectrum is not that of rounded numbers; any one is valid.
                half = n // 2 + 1
                yield Case("inverse-real", kind, name, n, re[:half], im[:half] if n > 1 else [im[0]])
                if name in ("random", "uneven") and n <= 1024:
                    yield Case("convolve", kind, name, n, re, im[:n // 2 + 1])


def answer_lengths(case):
    n = case.length
    if case.routine == "inverse-real":
        return n, 0
    if case.routine == "convolve":
        return len(case.re) + len(case.im) - 1, 0
    count = n // 2 + 1 if case.routine == "forward-real" else n
    return count, count


def share(case, exact_pairs, found):
    """The error as a share of its limit."""
    limit, relative = case.limit()
    if not all(map(math.isfinite, (*found[0], *found[1]))):
        return math.inf
    im = found[1] or [0.0] * len(found[0])
    pairs = [(fixed(a, case.scale), fixed(b, case.scale)) for a, b in zip(found[0], im)]
    error = size([(a - c, b - d) for (a, b), (c, d) in zip(pairs, exact_pairs)])
    whole = size(exact_pairs) if relative is None else relative
    if whole == 0.0:
        return 0.0 if error == 0.0 else math.inf
    return error / whole / limit


def check(every, lines):
    assert len(lines) == len(every), f"{len(lines)} results for {len(every)} cases"
    worst, problems = {}, []
    for case, line in zip(every, lines):
        numbers = [decode(case.kind, int(word)) for word in line.split()]
        first, second = answer_lengths(case)
        if len(numbers) != first + second:
            problems.append(f"{case.label()}: {len(numbers)} numbers instead of {first + second}")
            continue
        pairs = case.expected()
        found = numbers[:first], numbers[first:]
        value = share(case, pairs, found)
        if not value <= 1.0:
            problems.append(f"{case.label()}: {value:.3g} of the limit")
        key = case.routine, case.kind, "2, 3, 5, 7" if case.limit()[0] < 6 * UNITS[case.kind] * max(1.0, math.log2(case.length)) else "other"
        worst[key] = max(worst.get(key, (-1.0, "")), (value, case.label()))
        # One number changed by a few times the limit of the whole result.
        limit, relative = case.limit()
        whole = size(pairs) if relative is None else relative
        at = max(range(first), key=lambda k: abs(found[0][k]))
        found[0][at] += math.ldexp(4.0 * limit * whole, case.scale) or 1.0
        if share(case, pairs, found) <= 1.0:
            problems.append(f"{case.label()}: damage was not noticed")
    report = [f"{len(every)} cases, each damaged once"]
    for (routine, kind, factors), (value, label) in sorted(worst.items()):
        report.append(f"{routine} {kind}, factors {factors}: at most {value:.3f} of the limit ({label})")
    return report, problems


def self_test():
    """The fast exact transform against the definition, and rounded exact results."""
    source = random.Random(1)
    for n in (*range(1, 40), 97, 100):
        xs = [(source.getrandbits(BITS), -source.getrandbits(BITS)) for _ in range(n)]
        table = roots(n)
        for k, (re, im) in enumerate(exact(xs)):
            direct = [(a * c - b * d, a * d + b * c) for (a, b), (c, d) in ((x, table[j * k % n]) for j, x in enumerate(xs))]
            for value, part in zip((re, im), zip(*direct)):
                assert abs(value - (sum(part) >> BITS)) < 1 << 30, (n, k)
    for n in (3, 8, 100):
        re, im = roots(n)[1]
        assert math.isclose(re / 2**BITS, math.cos(2 * math.pi / n)) and math.isclose(im / 2**BITS, -math.sin(2 * math.pi / n))
    every, lines = list(cases(33)), []
    for case in every:
        pairs = case.expected()
        numbers = [math.ldexp(a / 2**BITS, case.scale) for part in zip(*pairs) for a in part]
        numbers = numbers[:sum(answer_lengths(case))]
        lines.append(" ".join(str(encode(case.kind, x)) for x in numbers))
    return check(every, lines)


def run(command, lines):
    done = subprocess.run(command, input="\n".join(lines) + "\n", text=True, stdout=subprocess.PIPE, check=True)
    return done.stdout.splitlines()


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--self-test", action="store_true")
    parser.add_argument("--report")
    parser.add_argument("--largest", type=int, default=max(LENGTHS))
    parser.add_argument("--same-as", help="a program that must print the same numbers as the command")
    parser.add_argument("command", nargs="*")
    options = parser.parse_args()
    if options.self_test == bool(options.command):
        parser.error("give either --self-test or a command")
    if options.self_test:
        report, problems = self_test()
    else:
        every = list(cases(options.largest))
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
