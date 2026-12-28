"""Write the frozen inputs and exact references for `tests/stats.rs`.

`stats_references.txt` holds groups of lines. A group starts with its data:

    values HEX...              F64 encodings
    nist NAME                  a line of `nist_univariate.txt`
    made KIND N SEED A B       a formula, see `made` below

and continues with one line `NAME REFERENCE REST ALLOWED` for each result: the
exact result rounded to F64, the exact result minus that in units of its last
place, and the largest error the contract allows. All arithmetic on the F64
inputs is exact; square roots are taken to at least 200 bits.

`histogram_references.txt` has pairs of lines: `LOW HIGH BINS HEX...`, then the
counts of all bins, of the values below and of the values above.

Contract: docs/measurements/science-foundations.md.
"""

import argparse
import math
import struct
from fractions import Fraction
from pathlib import Path

MASK = 2**64 - 1
SHARES = (0.0, 0.001, 0.1, 0.25, 1 / 3, 0.5, 0.9, 0.99, 1.0)
LARGEST = float.fromhex("0x1.fffffffffffffp1023")


def encode(value):
    return struct.pack(">d", value).hex()


def rounded(value):
    try:
        return float(value)
    except OverflowError:
        return math.inf if value > 0 else -math.inf


def mixed(state):
    """The output function of SplitMix64."""
    state = (state ^ state >> 30) * 0xBF58476D1CE4E5B9 & MASK
    state = (state ^ state >> 27) * 0x94D049BB133111EB & MASK
    return state ^ state >> 31


def made(kind, count, seed, a, b):
    """`tests/fixtures/stats_values.fwp` computes the same values."""
    result = []
    for i in range(count):
        bits = mixed(seed + (i + 1) * 0x9E3779B97F4A7C15 & MASK)
        u = (bits >> 11) * 2.0**-53
        if kind == "uniform":
            x = a + b * u
        elif kind == "skewed":
            square = u * u
            fourth = square * square
            x = a + b * (fourth * fourth)
        elif kind == "opposed":
            x = a + b * u
            if i % 2:
                x = 0.0 - x
        elif kind == "wide":
            power = 2.0 ** (bits % 120 - 60)
            x = (0.0 - b if bits >> 10 & 1 else b) * (u * power)
        result.append(x)
    return result


def whole(values):
    """Integers and one exponent with `value = integer * 2**exponent`."""
    parts = [math.frexp(x) for x in values]
    exponent = min((e - 53 for m, e in parts if m), default=0)
    return [int(m * 2**53) << e - 53 - exponent if m else 0 for m, e in parts], exponent


def power_of_two(exponent):
    return Fraction(2) ** exponent


def root(value):
    """The square root of a nonnegative rational, to at least 200 bits."""
    if not value:
        return Fraction(0)
    size = value.numerator.bit_length() - value.denominator.bit_length()
    shift = max(0, 420 - size) // 2
    scaled = (value.numerator << 2 * shift) // value.denominator
    return Fraction(math.isqrt(scaled), 1 << shift)


class Column:
    """Exact central moments of a column."""

    def __init__(self, values):
        self.values = values
        self.count = len(values)
        self.integers, exponent = whole(values)
        self.unit = power_of_two(exponent)
        s1, s2, s3, s4 = (sum(x**k for x in self.integers) for k in (1, 2, 3, 4))
        n = self.count
        self.total = s1
        # Sums of powers of `n * x - total`, divided by the right power of n.
        self.second = Fraction(n * s2 - s1 * s1, n)
        self.third = Fraction(n * n * s3 - 3 * n * s1 * s2 + 2 * s1**3, n * n)
        self.fourth = Fraction(
            n**3 * s4 - 4 * n * n * s1 * s3 + 6 * n * s1 * s1 * s2 - 3 * s1**4, n**3
        )


def results(values):
    """Pairs of a name and `(exact, allowed error)`."""
    x = Column(values)
    n = x.count
    total = x.total * x.unit
    size = sum(map(abs, x.integers)) * x.unit
    sum_error = abs(total) / 2**52 + Fraction(n * n, 2**104) * size
    yield "sum", total, sum_error
    # The division rounds once more.
    yield "mean", total / n, sum_error / n + abs(total / n) / 2**52
    variance = x.second * x.unit**2
    for prefix, divisor in (("", n - 1), ("population-", n)):
        yield prefix + "variance", variance / divisor, variance / divisor / 10**14
        deviation = root(variance / divisor)
        yield prefix + "sd", deviation, deviation / 10**14
    skewness = root(n * x.third**2 / x.second**3) * (1 if x.third >= 0 else -1)
    yield "skewness", skewness, max(abs(skewness), 1) / Fraction(10**12)
    kurtosis = n * x.fourth / x.second**2 - 3
    yield "kurtosis", kurtosis, max(abs(kurtosis), 1) / Fraction(10**12)
    ordered = sorted(values)
    for p in SHARES:
        position = (n - 1) * Fraction(p)
        i = math.floor(position)
        low, high = ordered[i], ordered[min(i + 1, n - 1)]
        exact = Fraction(low) + (position - i) * (Fraction(high) - Fraction(low))
        yield "quantile", exact, 2 * Fraction(math.ulp(max(abs(low), abs(high))))
    backward = values[::-1]
    blended = [a + 0.5 * b for a, b in zip(values, backward)]
    for name, other in (("backward", backward), ("blended", blended)):
        y = Column(other)
        products = sum(a * b for a, b in zip(x.integers, y.integers))
        both = Fraction(n * products - x.total * y.total, n)
        assert both, "a covariance of zero has no relative error"
        covariance = both * x.unit * y.unit / (n - 1)
        yield name + "-covariance", covariance, abs(covariance) / 10**13
        size = root(both**2 / (x.second * y.second))
        yield name + "-correlation", size if both > 0 else -size, Fraction(1, 10**13)
    yield "summary-mean", total / n, sum_error / n + abs(total / n) / 2**52
    deviation = root(variance / (n - 1))
    yield "summary-sd", deviation, deviation / 10**14
    yield "smallest", Fraction(ordered[0]), Fraction(0)
    yield "largest", Fraction(ordered[-1]), Fraction(0)


def result_line(name, exact, allowed):
    value = rounded(exact)
    if math.isinf(value):
        return f"{name} {encode(value)} 0 {encode(0.0)}"
    unit = Fraction(math.ulp(value))
    rest = float((exact - Fraction(value)) / unit)
    # Results too small for a normal F64 can only be right to their last place.
    if abs(value) < 2.0**-1022:
        allowed = max(allowed, unit)
    return f"{name} {encode(value)} {rest:.4f} {encode(rounded(allowed))}"


VALUES = (
    (1.0, 2.0),
    (3.0, 1.0, 2.0, 7.0),
    (0.1, 0.2, 0.3),
    (1e16, 1.0, -1e16, 1.0, 3.0),
    (1e300, 1.0, -1e300, 2.5, 1e-300),
    (1e8, 1e8 + 1, 1e8 + 5, 1e8 + 7),
    (-1.7e307, 1.6e307, 3e306, 1e306),
    (5e-324, 0.0, 1.5e-323, 1e-322),
    (0.0, 0.0, 0.0, 1.0, 0.0),
    (2.0**-1022, 2.0**-1021, 2.0**-1020, 5e-324),
)

MADE = (
    ("uniform", 10, 1, 0.0, 1.0),
    ("uniform", 1000, 2, 0.0, 1.0),
    ("uniform", 999, 3, -0.5, 1.0),
    # The mean is 1e7 standard deviations from zero.
    ("uniform", 1000, 4, 2886751.0, 1.0),
    ("uniform", 1000, 5, -2886751.0, 1.0),
    ("uniform", 1000, 6, 1e300, 1e294),
    ("uniform", 1000, 7, 1e-300, 1e-306),
    ("uniform", 1000, 8, -1e-320, 2e-320),
    ("uniform", 1000, 9, -1e305, 2e305),
    ("skewed", 1000, 10, 0.0, 1.0),
    ("skewed", 5000, 11, 2886751.0, 5.0),
    ("opposed", 1000, 12, 1.0, 1e-9),
    ("opposed", 1001, 13, 1e150, 1e140),
    ("wide", 1000, 14, 0.0, 1.0),
    ("wide", 10000, 15, 0.0, 1e-200),
    ("uniform", 1000000, 16, 0.0, 1.0),
    ("uniform", 1000000, 17, 2886751.0, 1.0),
    ("skewed", 1000000, 18, 2886751.0, 5.0),
    ("wide", 1000000, 19, 0.0, 1.0),
)

HISTOGRAMS = (
    (0.0, 1.0, 1),
    (0.0, 1.0, 10),
    (0.0, 1.0, 1000),
    (-1.0, 1.0, 3),
    (0.1, 0.7, 7),
    (-0.3, 1e-20, 13),
    (1e15, 1e15 + 3, 11),
    (1.0, 1.0 + 2.0**-51, 5),
    (-1e-310, 1e-310, 9),
    (0.0, 1.5e-323, 7),
    (-1e290, 1e290, 9),
    (-1e290, 1e-300, 3),
    (-7.0, -0.1, 97),
)


def histogram_lines(low, high, bins):
    width = Fraction(high) - Fraction(low)
    points = {low, high, -LARGEST, LARGEST, -math.inf, math.inf}
    for i in range(bins + 1):
        edge = rounded(Fraction(low) + width * i / bins)
        points |= {math.nextafter(edge, -math.inf), edge, math.nextafter(edge, math.inf)}
    counts = [0] * bins
    below = above = 0
    points = sorted(points)
    for x in points:
        if x < low:
            below += 1
        elif x > high:
            above += 1
        else:
            place = math.floor((Fraction(x) - Fraction(low)) * bins / width)
            counts[min(place, bins - 1)] += 1
    yield " ".join((encode(low), encode(high), str(bins), *map(encode, points)))
    yield " ".join(map(str, (*counts, below, above)))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path, help="tests/fixtures or a copy")
    directory = parser.parse_args().directory
    groups = [("values " + " ".join(map(encode, v)), list(v)) for v in VALUES]
    nist = Path(directory, "nist_univariate.txt").read_text(encoding="ascii")
    for line in nist.splitlines():
        name, *numbers = line.split()
        groups.append((f"nist {name}", [float(x) for x in numbers]))
    for kind, count, seed, a, b in MADE:
        header = f"made {kind} {count} {seed} {encode(a)} {encode(b)}"
        groups.append((header, made(kind, count, seed, a, b)))
    path = Path(directory, "stats_references.txt")
    with path.open("w", encoding="ascii", newline="\n") as output:
        for header, values in groups:
            output.write(header + "\n")
            for result in results(values):
                output.write(result_line(*result) + "\n")
    path = Path(directory, "histogram_references.txt")
    with path.open("w", encoding="ascii", newline="\n") as output:
        for case in HISTOGRAMS:
            for line in histogram_lines(*case):
                output.write(line + "\n")


if __name__ == "__main__":
    main()
