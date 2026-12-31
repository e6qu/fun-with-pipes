"""Write the frozen inputs and references for `tests/special.rs` and `tests/dist.rs`.

`special_references.txt` has lines `function a b x reference rest`: hexadecimal
F64 encodings (`-` for an unused parameter), then the exact result minus the
reference, in units of the reference's last place.

`dist_references.txt` has lines `distribution a b x density cumulative upper p
quantile rest sensitivity`: three results at `x`, then the quantile of `p`, its
rest, and by how much a relative error in the quantile is magnified in the
smaller of `p` and `1 - p`. A sensitivity of `skip` marks a whole-number quantile
that the contract excludes because `p` is too close to a step.

Contract: docs/measurements/science-foundations.md.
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
        # Rounding alone can keep this ratio a few last digits away from 1.
        if abs(c * d - 1) < tiny * 10**8:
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
    "sin-pi": lambda a, b, x: mpmath.sinpi(x),
    "cos-pi": lambda a, b, x: mpmath.cospi(x),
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
    if name in ("sin-pi", "cos-pi"):
        points = around(*(quarters / 4 for quarters in range(-9, 10)))
        points += around(1e-9, 1000.5, 2.0**51, 2.0**52, 2.0**53, -(2.0**52))
        points += [5e-324, 1e-320, SMALLEST_NORMAL, LARGEST, -LARGEST]
        points += [draw(-1.0, 1.0) for _ in range(200)]
        points += [draw(-1000.0, 1000.0) for _ in range(100)]
        points += [logarithmic(source, 1e-300, 1e17) for _ in range(150)]
        # Results near a power of two have the smallest units for their size.
        return points + [draw(0.249, 0.251) for _ in range(50)]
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


def solve(share, slope, target, start, rising):
    """The positive `x` where `share x` reaches `target`, by Newton's method on
    logarithms inside a shrinking interval."""
    low, high, x = mpf(0), mpmath.inf, mpf(start)
    goal = mpmath.log(target)
    tolerance = mpf(10) ** -(mp.dps // 2 + 5)
    for _ in range(500):
        value = share(x)
        if (value < target) == rising:
            low = x
        else:
            high = x
        steepness = slope(x)
        step = None
        if value > 0 and steepness > 0:
            step = (goal - mpmath.log(value)) * value / steepness
            step = step if rising else -step
            if abs(step) < tolerance:
                return x * mpmath.exp(step)
            # A longer step overshoots where a share is nearly flat.
            step = max(min(step, 3), -3)
        following = x * mpmath.exp(step) if step else low
        if not low < following < high:
            if low == 0:
                following = x / 16
            elif high == mpmath.inf:
                following = x * 16
            else:
                following = mpmath.sqrt(low * high)
        x = following
    raise SystemExit(f"no quantile for {target} from {start}")


def lower_beta(a, b, x, y):
    """The beta shares below and above `x`, where `x + y` is 1."""
    if x > (a + 1) / (a + b + 2):
        above = beta_below(b, a, y, x)
        return 1 - above, above
    below = beta_below(a, b, x, y)
    return below, 1 - below


def exp_shares(power):
    """The shares below and above for an upper tail of `exp (-power)`."""
    return -mpmath.expm1(-power), mpmath.exp(-power)


def normal_shares(z):
    root = mpmath.sqrt(2)
    return erfc(-z / root) / 2, erfc(z / root) / 2


def normal_density(z):
    return mpmath.exp(-z * z / 2) / mpmath.sqrt(2 * mpmath.pi)


def log_beta(a, b):
    return mpmath.loggamma(a) + mpmath.loggamma(b) - mpmath.loggamma(a + b)


def student(v, z):
    """Density and shares of Student's t."""
    x, y = v / (v + z * z), z * z / (v + z * z)
    density = mpmath.exp(-log_beta(v / 2, mpf(1) / 2) - (v + 1) / 2 * mpmath.log1p(z * z / v))
    density /= mpmath.sqrt(v)
    if z == 0:
        return density, mpf(1) / 2, mpf(1) / 2
    beyond = lower_beta(v / 2, mpf(1) / 2, x, y)[0] / 2
    return (density, 1 - beyond, beyond) if z > 0 else (density, beyond, 1 - beyond)


def gamma_values(shape, scale, x):
    z = x / scale
    density = mpmath.exp(shape * mpmath.log(z) - z - mpmath.loggamma(shape)) / x
    return (density, *gamma_shares(shape, z))


def normal_values(center, deviation, x):
    z = (x - center) / deviation
    return (normal_density(z) / deviation, *normal_shares(z))


def log_normal_values(center, deviation, x):
    z = (mpmath.log(x) - center) / deviation
    return (normal_density(z) / deviation / x, *normal_shares(z))


def beta_values(a, b, x):
    density = (a - 1) * mpmath.log(x) + (b - 1) * mpmath.log(1 - x) - log_beta(a, b)
    return (mpmath.exp(density), *lower_beta(a, b, x, 1 - x))


def student_values(degrees, _, x):
    return student(degrees, x)


def cauchy_values(center, scale, x):
    density, below, above = student(mpf(1), (x - center) / scale)
    return density / scale, below, above


def weibull_values(shape, scale, x):
    power = (x / scale) ** shape
    return (shape / x * power * mpmath.exp(-power), *exp_shares(power))


# The value of each continuous distribution at `x`: density and both shares.
CONTINUOUS = {
    "uniform": lambda a, b, x: (1 / (b - a), (x - a) / (b - a), (b - x) / (b - a)),
    "normal": normal_values,
    "log-normal": log_normal_values,
    "exponential": lambda a, b, x: (a * mpmath.exp(-a * x), *exp_shares(a * x)),
    "gamma": gamma_values,
    "chi-squared": lambda a, b, x: gamma_values(a / 2, mpf(2), x),
    "beta": beta_values,
    "student-t": student_values,
    "cauchy": cauchy_values,
    "weibull": weibull_values,
}


def binomial_values(n, p, k):
    chance = mpmath.exp(
        mpmath.loggamma(n + 1)
        - mpmath.loggamma(k + 1)
        - mpmath.loggamma(n - k + 1)
        + k * mpmath.log(p)
        + (n - k) * mpmath.log(1 - p)
    )
    if k == n:
        return chance, mpf(1), mpf(0)
    above, below = lower_beta(k + 1, n - k, p, 1 - p)
    return chance, below, above


def poisson_values(rate, _, k):
    chance = mpmath.exp(k * mpmath.log(rate) - rate - mpmath.loggamma(k + 1))
    above, below = gamma_shares(k + 1, rate)
    return chance, below, above


def negative_binomial_values(successes, p, k):
    chance = mpmath.exp(
        mpmath.loggamma(k + successes)
        - mpmath.loggamma(k + 1)
        - mpmath.loggamma(successes)
        + successes * mpmath.log(p)
        + k * mpmath.log(1 - p)
    )
    return (chance, *lower_beta(successes, k + 1, p, 1 - p))


def geometric_values(p, _, k):
    fail = mpmath.log(1 - p)
    return (p * mpmath.exp(k * fail), *exp_shares(-(k + 1) * fail))


def bernoulli_values(p, _, k):
    return (p, mpf(1), mpf(0)) if k == 1 else (1 - p, 1 - p, p)


# The categorical distribution is exact arithmetic; `tests/dist.rs` checks it
# without references.
WHOLE = {
    "bernoulli": bernoulli_values,
    "binomial": binomial_values,
    "geometric": geometric_values,
    "negative-binomial": negative_binomial_values,
    "poisson": poisson_values,
}


def moments(name, a, b):
    """The mean and variance of a whole-number distribution, as floats."""
    if name == "bernoulli":
        return a, a * (1 - a)
    if name == "binomial":
        return a * b, a * b * (1 - b)
    if name == "geometric":
        return (1 - a) / a, (1 - a) / a / a
    if name == "poisson":
        return a, a
    return a * (1 - b) / b, a * (1 - b) / b / b


def tail(p):
    """The smaller share, and whether it lies below."""
    return (p, True) if p <= 0.5 else (1 - p, False)


def continuous_quantile(name, a, b, p):
    """The exact quantile of `p`, at the current precision."""
    if name == "uniform":
        return a + (b - a) * p
    if name in ("normal", "log-normal"):
        share, low = tail(p)
        if p == 0.5:
            z = mpf(0)
        else:
            guess = mpmath.sqrt(-2 * mpmath.log(share))
            z = solve(
                lambda z: normal_shares(z)[1],
                lambda z: z * normal_density(z),
                share,
                max(guess - 1, mpf(1) / 2 - share),
                False,
            )
            z = -z if low else z
        x = a + b * z
        return x if name == "normal" else mpmath.exp(x)
    if name == "exponential":
        return -mpmath.log1p(-p) / a
    if name == "weibull":
        return b * (-mpmath.log1p(-p)) ** (1 / a)
    if name == "cauchy":
        return a - b * mpmath.cot(mpmath.pi * p)
    if name == "chi-squared":
        return continuous_quantile("gamma", a / 2, mpf(2), p)
    if name == "gamma":
        low = tail(p)[1]
        small = mpmath.exp((mpmath.log(p) + mpmath.loggamma(a + 1)) / a)
        return b * solve(
            lambda x: gamma_shares(a, x)[0 if low else 1],
            lambda x: x * gamma_values(a, mpf(1), x)[0],
            tail(p)[0],
            small if small < a / 10 else a,
            low,
        )
    if name == "beta":
        return beta_point(a, b, p, 1 - p)[0]
    share, low = tail(p)
    if p == 0.5:
        return mpf(0)
    x, y = beta_point(a / 2, mpf(1) / 2, 2 * share, 1 - 2 * share)
    z = mpmath.sqrt(a * y / x)
    return -z if low else z


def beta_point(a, b, p, q):
    """The point with share `p` below, and its distance from 1."""
    half = mpf(1) / 2
    if lower_beta(a, b, half, half)[0] < p:
        y, x = beta_point_below(b, a, q, p)
        return x, y
    return beta_point_below(a, b, p, q)


def beta_point_below(a, b, p, q):
    small = mpmath.exp((mpmath.log(p) + log_beta(a, b) + mpmath.log(a)) / a)
    center = a / (a + b)
    low = p <= 0.5
    # A point that rounds to 1 has everything below it.
    share = lambda x: lower_beta(a, b, x, 1 - x)[0 if low else 1] if x < 1 else mpf(low)
    slope = lambda x: x * beta_values(a, b, x)[0] if x < 1 else mpf(0)
    x = solve(share, slope, p if low else q, small if small < center / 4 else min(center, mpf(1) / 2), low)
    return x, 1 - x


def whole_quantile(name, a, b, p):
    """The smallest whole number whose cumulative reaches `p`, and whether `p` is
    clear of the steps around it."""
    if name == "bernoulli":
        value = 0 if p <= 1 - a else 1
    else:
        mean, variance = (float(v) for v in moments(name, a, b))
        share, low = tail(p)
        most = float(a) if name == "binomial" else math.inf

        def reaches(k):
            if k >= most:
                return True
            _, below, above = WHOLE[name](a, b, mpf(k))
            return below >= p if low else above <= share

        distance = math.sqrt(-2 * math.log(float(share)))
        guess = mean + math.sqrt(variance) * (-distance if low else distance)
        high = int(min(max(guess, 0), most))
        step = 1
        while not reaches(high):
            high, step = int(min(high + step, most)), step * 2
        least = -1
        step = 1
        while high - step > least:
            if reaches(high - step):
                high, step = high - step, step * 2
            else:
                least = high - step
        while high - least > 1:
            middle = (high + least) // 2
            if reaches(middle):
                high = middle
            else:
                least = middle
        value = high
    # The smaller share decides, so compare that one with its request.
    share, low = tail(p)
    clear = True
    for k in (value - 1, value):
        if k >= 0:
            reached = WHOLE[name](a, b, mpf(k))[1 if low else 2]
            if abs(reached / share - 1) < 1e-12:
                clear = False
    return mpf(value), clear


def parameters(name, source):
    wide = lambda: logarithmic(source, 1e-2, 1e4)
    chance = lambda: source.choice(
        (source.random(), logarithmic(source, 1e-2, 0.5), 1 - logarithmic(source, 1e-2, 0.5))
    )
    if name == "uniform":
        low = source.uniform(-1e4, 1e4)
        return low, low + wide()
    if name in ("normal", "cauchy"):
        center = source.choice((0.0, source.uniform(-100.0, 100.0)))
        return center, wide()
    if name == "log-normal":
        return source.uniform(-10.0, 10.0), logarithmic(source, 1e-2, 10.0)
    if name in ("gamma", "beta", "weibull"):
        return wide(), wide()
    if name in ("bernoulli", "geometric"):
        return chance(), 1.0
    if name == "binomial":
        return float(source.choice((1, 2, 10, int(logarithmic(source, 1, 1e4))))), chance()
    if name == "negative-binomial":
        return wide(), chance()
    return wide(), 1.0


def probability(source, kind):
    if kind == 0:
        return source.random()
    if kind == 1:
        return logarithmic(source, 1e-280, 0.5)
    if kind == 2:
        return 1.0 - logarithmic(source, 1e-15, 0.5)
    return logarithmic(source, 1e-6, 1.0)


def distribution_line(name, a, b, source, index):
    """One reference line, or None when a result is outside normal F64 numbers."""
    p_for_x, p = probability(source, (index + 1) % 4), probability(source, index % 4)
    if not (0.0 < p < 1.0 and 0.0 < p_for_x < 1.0):
        return None
    normal = lambda v: v == 0 or SMALLEST_NORMAL <= abs(v) <= LARGEST
    values = CONTINUOUS.get(name) or WHOLE[name]
    mp.dps = 30
    exact = (mpf(a), mpf(b))
    if name in CONTINUOUS:
        x = float(continuous_quantile(name, *exact, mpf(p_for_x)))
        # The far upper tail, which no F64 cumulative can ask for.
        if index % 4 == 3 and name in ("normal", "exponential", "gamma", "chi-squared"):
            x *= source.uniform(1.0, 4.0)
        inside = {"uniform": a <= x <= b, "beta": 0.0 < x < 1.0}
        if not (inside.get(name, True) and normal(x)) or x == 0:
            return None
    else:
        x = float(whole_quantile(name, *exact, mpf(p_for_x))[0])
        if index % 4 == 3 and name != "bernoulli":
            x = math.floor(x * source.uniform(1.0, 3.0))
            x = min(x, a) if name == "binomial" else x
    rounded = []
    for digits in DIGITS:
        mp.dps = digits
        results = values(mpf(a), mpf(b), mpf(x))
        rounded.append([float(value) for value in results])
    if rounded[0] != rounded[1]:
        raise SystemExit(f"{name} {a} {b} {x}: {rounded} disagree")
    if min(results) < 0:
        raise SystemExit(f"{name} {a} {b} {x}: negative {results}")
    quantiles = []
    for digits in (40, 60):
        mp.dps = digits
        if name in CONTINUOUS:
            quantile = continuous_quantile(name, mpf(a), mpf(b), mpf(p))
            density = values(mpf(a), mpf(b), quantile)[0]
            sensitivity = f"{float(abs(quantile) * density / tail(mpf(p))[0]):.3e}"
        else:
            quantile, clear = whole_quantile(name, mpf(a), mpf(b), mpf(p))
            sensitivity = "0" if clear else "skip"
        quantiles.append(float(quantile))
    if quantiles[0] != quantiles[1]:
        raise SystemExit(f"{name} {a} {b} quantile {p}: {quantiles} disagree")
    value = quantiles[1]
    if not normal(value):
        return None
    rest = 0.0 if value == 0 else float((quantile - mpf(value)) / mpf(math.ulp(value)))
    fields = [encode(v) for v in (a, b, x, *rounded[1], p, value)]
    return " ".join((name, *fields, f"{rest:.4f}", sensitivity))


def write_distributions(path, names):
    with open(path, "w", encoding="ascii", newline="\n") as output:
        for name in names:
            source = random.Random(f"20261227 {name}")
            lines, index = 0, 0
            while lines < RANDOM_POINTS:
                line = distribution_line(name, *parameters(name, source), source, index)
                index += 1
                if line:
                    output.write(line + "\n")
                    lines += 1
            print(f"{name}: {lines} inputs from {index} tries", flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", help="where to write both files")
    names = [*FUNCTIONS, *CONTINUOUS, *WHOLE]
    parser.add_argument("--only", choices=names, action="append")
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
    chosen = options.only or names
    path = f"{options.directory}/special_references.txt"
    with open(path, "w", encoding="ascii", newline="\n") as output:
        for name in (name for name in FUNCTIONS if name in chosen):
            points = inputs(name)
            for a, b, x in points:
                value, rest = reference(name, a, b, x)
                fields = (*(encode(v) for v in (a, b, x, value)), f"{rest:.4f}")
                output.write(" ".join((name, *fields)) + "\n")
            print(f"{name}: {len(points)} inputs", flush=True)
    distributions = [name for name in (*CONTINUOUS, *WHOLE) if name in chosen]
    write_distributions(f"{options.directory}/dist_references.txt", distributions)


if __name__ == "__main__":
    main()
