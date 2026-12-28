"""Write the frozen inputs and reference values for `tests/special.rs`.

Each line is `function a b x reference rest`: hexadecimal F64 encodings (`-` for
an unused parameter), then the exact result minus the reference, in units of the
reference's last place. Contract: docs/measurements/science-foundations.md.
"""

import argparse
import math
import random
import struct
import sys

import mpmath
from mpmath import mp, mpf

DIGITS = (60, 90)
RANDOM_POINTS = 500
SMALLEST_NORMAL = sys.float_info.min
LARGEST = sys.float_info.max


def encode(value):
    return "-" if value is None else struct.pack(">d", value).hex()


def erfc(x):
    # mpmath 1.4.1 fails for huge inputs. Beyond 100 the result differs from 0
    # or 2 by less than 1e-4000.
    if abs(x) > 100:
        return mpf(0 if x > 0 else 2)
    return mpmath.erfc(x)


def gamma_shares(a, x):
    """The regularized incomplete gamma functions, the smaller one directly."""
    tiny = mpf(10) ** -(mp.dps + 5)
    factor = mpmath.exp(a * mpmath.log(x) - x - mpmath.loggamma(a + 1))
    if x < a + 1:
        term = total = mpf(1)
        d = a
        while term > total * tiny:
            d += 1
            term *= x / d
            total += term
        return factor * total, 1 - factor * total
    b = x + 1 - a
    c = 1 / tiny**20
    d = product = 1 / b
    n = 0
    while True:
        n += 1
        top = n * (a - n)
        b += 2
        d = 1 / (top * d + b)
        c = b + top / c
        product *= c * d
        if abs(c * d - 1) < tiny:
            break
    return 1 - factor * a * product, factor * a * product


def beta_below(a, b, x, y):
    """The regularized incomplete beta function for `x` below about a / (a + b)."""
    tiny = mpf(10) ** -(mp.dps + 5)
    factor = mpmath.exp(
        a * mpmath.log(x)
        + b * mpmath.log(y)
        + mpmath.loggamma(a + b)
        - mpmath.loggamma(a)
        - mpmath.loggamma(b)
    )
    c = mpf(1)
    d = product = 1 / (1 - (a + b) * x / (a + 1))
    n = 0
    while True:
        n += 1
        even = n * (b - n) * x / ((a + 2 * n - 1) * (a + 2 * n))
        d = 1 / (1 + even * d)
        c = 1 + even / c
        product *= c * d
        odd = -(a + n) * (a + b + n) * x / ((a + 2 * n) * (a + 2 * n + 1))
        d = 1 / (1 + odd * d)
        c = 1 + odd / c
        product *= c * d
        if abs(c * d - 1) < tiny:
            return factor * product / a


def beta_inc(a, b, x):
    if x > (a + 1) / (a + b + 2):
        return 1 - beta_below(b, a, 1 - x, x)
    return beta_below(a, b, x, 1 - x)


FUNCTIONS = {
    "ln": lambda a, b, x: mpmath.log(x),
    "exp": lambda a, b, x: mpmath.exp(x),
    "erf": lambda a, b, x: mpmath.erf(x),
    "erfc": lambda a, b, x: erfc(x),
    "ln-gamma": lambda a, b, x: mpmath.loggamma(x),
    "digamma": lambda a, b, x: mpmath.digamma(x),
    "ln-beta": lambda a, b, x: mpmath.loggamma(a)
    + mpmath.loggamma(x)
    - mpmath.loggamma(a + x),
    "gamma-p": lambda a, b, x: gamma_shares(a, x)[0],
    "gamma-q": lambda a, b, x: gamma_shares(a, x)[1],
    "beta-inc": lambda a, b, x: beta_inc(a, b, x),
}


def reference(name, a, b, x):
    """The result as an F64 and what remains, in units of its last place."""
    rounded = []
    for digits in DIGITS:
        mp.dps = digits
        exact = FUNCTIONS[name](*(None if v is None else mpf(v) for v in (a, b, x)))
        rounded.append(float(exact))
    if rounded[0] != rounded[1]:
        raise SystemExit(f"{name} {a} {b} {x}: {rounded} disagree")
    value = rounded[1]
    if math.isinf(value) or value == 0:
        return value, 0.0
    return value, float((exact - mpf(value)) / mpf(math.ulp(value)))


def around(*points):
    """Each point with its neighbors on both sides."""
    return [
        value
        for point in points
        for value in (
            math.nextafter(point, -math.inf),
            point,
            math.nextafter(point, math.inf),
        )
    ]


def logarithmic(source, low, high):
    x = math.exp(source.uniform(math.log(low), math.log(high)))
    return min(max(x, low), high)


def scalar_inputs(name, source):
    draw = source.uniform
    if name == "ln":
        points = around(SMALLEST_NORMAL, math.sqrt(0.5), 1.0, math.sqrt(2.0), 2.0)
        points += [5e-324, 1e-320, LARGEST]
        points += [logarithmic(source, SMALLEST_NORMAL, 1e308) for _ in range(250)]
        points += [draw(0.5, 2.0) for _ in range(200)]
        return points + [source.randrange(1, 2**52) * 5e-324 for _ in range(50)]
    if name == "exp":
        half = math.log(2.0) / 2.0
        points = around(-half, half, 3 * half, 1.0, -1.0, 709.782712893384)[:-1]
        points += around(-708.3964185322641, -707.7032713517043, -745.1332191019411)
        points += [0.0, 5e-324, 1e-17, -1e-17, 709.0895657128241]
        points += [draw(-708.39, 709.78) for _ in range(250)]
        points += [draw(-745.0, -708.4) for _ in range(50)]
        return points + [draw(-1.5, 1.5) for _ in range(200)]
    if name in ("erf", "erfc"):
        edges = (2.0**-56, 2.0**-28, 0.25, 0.5, 0.84375, 1.25, 1 / 0.35, 6.0, 28.0)
        points = around(*edges, *(-edge for edge in edges))
        points += [0.0, 5e-324, 1e-300, 26.5, LARGEST, -LARGEST]
        points += [draw(-6.5, 27.3) for _ in range(200)]
        points += [draw(-3.0, 3.0) for _ in range(200)]
        return points + [logarithmic(source, 1e-300, 1.0) for _ in range(100)]
    if name == "ln-gamma":
        points = around(0.23164, 0.7316, 0.9, 1.0, 1.23163, 1.4616321449683622)
        points += around(1.7316, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 2.0**56)
        points += [1e-300, 1e300]
        points += [logarithmic(source, 1e-300, 1e300) for _ in range(200)]
        return points + [logarithmic(source, 1e-3, 1e3) for _ in range(300)]
    points = around(1.0, 1.4616321449683622, 2.0, 3.0, 5.0, 9.0, 10.0)
    points += [1e-6, 1e15]
    points += [logarithmic(source, 1e-6, 1e15) for _ in range(250)]
    return points + [draw(0.5, 12.0) for _ in range(250)]


def parameter(source, wide):
    return logarithmic(source, 1e4, 1e6) if wide else logarithmic(source, 1e-2, 1e4)


def gamma_inputs(source):
    points = []
    for a in (0.01, 0.5, 1.0, *around(8.0), 100.0, 1e4, 1e6):
        points += [(a, None, x) for x in around(a / 2, a, a + 1, 2 * a)]
    for i in range(RANDOM_POINTS):
        a = parameter(source, i % 5 == 0)
        kind = i % 4
        if kind == 0:
            x = a * logarithmic(source, 1e-3, 1e3)
        elif kind == 1 and a < 8:
            x = logarithmic(source, 1e-250, 1.0)
        else:
            x = abs(a + math.sqrt(a) * source.uniform(-12.0, 25.0))
        points.append((a, None, x))
    return points


def beta_inputs(source):
    points = []
    pairs = [(0.01, 0.01), (0.5, 0.5), (1.0, 1.0), (0.01, 1e4), (1e4, 0.01)]
    pairs += [(a, b) for a in around(8.0) for b in around(8.0)]
    pairs += [(1e4, 1e4), (1e6, 1e4), (1e6, 1e6)]
    for a, b in pairs:
        switch = (a + 0.5) / (a + b + 1.0)
        points += [(a, b, x) for x in around(switch, 0.5) if 0.0 < x < 1.0]
    for i in range(RANDOM_POINTS):
        wide = i % 5 == 0
        a, b = parameter(source, wide), parameter(source, wide)
        mean = a / (a + b)
        spread = math.sqrt(mean * (b / (a + b)) / (a + b + 1.0))
        x = mean + spread * source.uniform(-20.0, 20.0)
        kind = i % 4
        if kind == 0 or not 0.0 < x < 1.0:
            x = source.random() if i % 3 else logarithmic(source, 1e-200, 1.0)
        points.append((a, b, x))
    return [point for point in points if 0.0 < point[2] < 1.0]


def inputs(name):
    source = random.Random(f"20261227 {name}")
    if name == "ln-beta":
        points = [(a, None, b) for a in around(1.0, 8.0) for b in around(1.0, 8.0)]
        ends = (1e-3, 1e6)
        points += [(a, None, b) for a in ends for b in ends]
        return points + [
            (logarithmic(source, *ends), None, logarithmic(source, *ends))
            for _ in range(RANDOM_POINTS)
        ]
    if name in ("gamma-p", "gamma-q"):
        return gamma_inputs(source)
    if name == "beta-inc":
        return beta_inputs(source)
    return [(None, None, x) for x in scalar_inputs(name, source)]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output")
    parser.add_argument("--only", choices=FUNCTIONS, action="append")
    options = parser.parse_args()
    if mpmath.__version__ != "1.4.1":
        raise SystemExit(f"expected mpmath 1.4.1, found {mpmath.__version__}")
    # Two independent methods must agree before the faster one is used.
    mp.dps = 30
    for a, x in ((0.01, 0.5), (3.3, 9.0), (120.0, 100.0), (50.0, 90.0)):
        direct = mpmath.gammainc(mpf(a), mpf(x), regularized=True)
        assert abs(gamma_shares(mpf(a), mpf(x))[1] / direct - 1) < 1e-20, (a, x)
    for a, b, x in ((0.3, 0.7, 0.2), (5.0, 2.5, 0.9), (50.0, 80.0, 0.3)):
        direct = mpmath.betainc(mpf(a), mpf(b), 0, mpf(x), regularized=True)
        assert abs(beta_inc(mpf(a), mpf(b), mpf(x)) / direct - 1) < 1e-20, (a, b, x)
    with open(options.output, "w", encoding="ascii", newline="\n") as output:
        for name in options.only or FUNCTIONS:
            points = inputs(name)
            for a, b, x in points:
                value, rest = reference(name, a, b, x)
                fields = (*(encode(v) for v in (a, b, x, value)), f"{rest:.4f}")
                output.write(" ".join((name, *fields)) + "\n")
            print(f"{name}: {len(points)} inputs", flush=True)


if __name__ == "__main__":
    main()
