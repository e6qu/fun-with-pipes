#!/usr/bin/env python3
"""Reference solutions for differential equations without a formula.

    generate-ode-references.py OUTPUT

Lorenz's equations are solved with Taylor series, the stiff problems of Robertson and
Van der Pol with an implicit method of order 16 (collocation at eight Gauss points), in
40-digit arithmetic. Every solution is calculated twice, with a tighter control of the
steps the second time. Both must agree to 18 digits, and the second is written.
"""
import json
import sys
from decimal import Decimal as D, getcontext

getcontext().prec = 40
STAGES = 8


def gauss_points(count):
    """The zeros of Legendre's polynomial, moved to the interval from 0 to 1."""
    points = []
    for k in range(count):
        # Start from the points between extremes; each zero is found by halving.
        x = None
        grid = 400
        found = 0
        for i in range(grid):
            a, b = D(i) / grid, D(i + 1) / grid
            if legendre(count, a) * legendre(count, b) < 0:
                if found == k:
                    x = (a, b)
                    break
                found += 1
        low, high = x
        sign = legendre(count, low) > 0
        for _ in range(140):
            middle = (low + high) / 2
            if (legendre(count, middle) > 0) == sign:
                low = middle
            else:
                high = middle
        points.append((low + high) / 2)
    return points


def legendre(n, x):
    x = 2 * x - 1
    before, value = D(1), x
    for k in range(1, n):
        before, value = value, ((2 * k + 1) * x * value - k * before) / (k + 1)
    return value


def solve(rows, wanted):
    """Gaussian elimination with row exchanges."""
    n = len(rows)
    rows = [list(row) + [b] for row, b in zip(rows, wanted)]
    for k in range(n):
        best = max(range(k, n), key=lambda i: abs(rows[i][k]))
        rows[k], rows[best] = rows[best], rows[k]
        top = rows[k]
        for i in range(k + 1, n):
            if rows[i][k]:
                share = rows[i][k] / top[k]
                row = rows[i]
                for j in range(k + 1, n + 1):
                    if top[j]:
                        row[j] -= share * top[j]
    x = [D(0)] * n
    for i in reversed(range(n)):
        x[i] = (rows[i][n] - sum(rows[i][j] * x[j] for j in range(i + 1, n))) / rows[i][i]
    return x


def polynomial(points, at):
    """Lagrange's polynomials through `points`: their coefficients, lowest first."""
    coefficients = [D(1)]
    for j, p in enumerate(points):
        if j != at:
            scale = points[at] - p
            shifted = [D(0)] + coefficients
            lower = [c * p for c in coefficients] + [D(0)]
            coefficients = [(a - b) / scale for a, b in zip(shifted, lower)]
    return coefficients


def integral(coefficients, x):
    return sum(c * x ** (k + 1) / (k + 1) for k, c in enumerate(coefficients))


POINTS = gauss_points(STAGES)
BASIS = [polynomial(POINTS, j) for j in range(STAGES)]
MATRIX = [[integral(BASIS[j], c) for j in range(STAGES)] for c in POINTS]
WEIGHTS = [integral(BASIS[j], D(1)) for j in range(STAGES)]


def step(f, slopes, y, h, guess):
    """The speeds at the stages of a step, by Newton's method, or None."""
    n = len(y)
    ks = guess
    before = None
    for _ in range(30):
        stages = [[y[i] + h * sum(MATRIX[s][j] * ks[j][i] for j in range(STAGES)) for i in range(n)]
                  for s in range(STAGES)]
        rows, wanted = [], []
        for s in range(STAGES):
            speed, jacobian = f(stages[s]), slopes(stages[s])
            for i in range(n):
                row = [D(0)] * (n * STAGES)
                for j in range(STAGES):
                    for k in range(n):
                        row[j * n + k] = -h * MATRIX[s][j] * jacobian[i][k]
                row[s * n + i] += 1
                rows.append(row)
                wanted.append(speed[i] - ks[s][i])
        change = solve(rows, wanted)
        ks = [[ks[s][i] + change[s * n + i] for i in range(n)] for s in range(STAGES)]
        size = max(abs(h * c) for c in change)
        if size < D('1e-34'):
            return ks
        if before is not None and size > before:
            return None
        before = size
    return None


def implicit(f, slopes, y, times, tolerance):
    time, rows, h = times[0], [y], D('1e-6')
    last, count = None, 0
    for end in times[1:]:
        while time < end:
            final = time + h >= end
            length = end - time if final else h
            if last is None:
                guess = [f(y) for _ in POINTS]
            else:
                # Continue the last step's polynomial. How far it is off estimates the error.
                at = [1 + c * length / last[0] for c in POINTS]
                guess = [[sum(sum(c * x ** k for k, c in enumerate(BASIS[j])) * last[1][j][i]
                              for j in range(STAGES)) for i in range(len(y))] for x in at]
            ks = step(f, slopes, y, length, guess)
            off = None if ks is None else max(
                abs(length * (a - b)) / max(abs(v), D('1e-13'))
                for k, g in zip(ks, guess) for a, b, v in zip(k, g, y))
            if ks is None or (last is not None and off > 8 * tolerance):
                h = length / 2
                if h < D('1e-20'):
                    sys.exit('the steps became too small')
                continue
            y = [y[i] + length * sum(WEIGHTS[j] * ks[j][i] for j in range(STAGES)) for i in range(len(y))]
            time = end if final else time + length
            count += 1
            growth = D(2) if off == 0 else min(D(2), max(D('0.5'), (tolerance / off) ** (D(1) / STAGES)))
            if last is None:
                growth = D(1)
            last = (length, ks)
            if not final or growth < 1:
                h = length * growth
        rows.append(y)
    return rows, count


def robertson(y):
    a, b, c = y
    slow, fast, square = D('0.04') * a, D(10) ** 4 * b * c, 3 * D(10) ** 7 * b * b
    return [fast - slow, slow - fast - square, square]


def robertson_slopes(y):
    a, b, c = y
    return [[-D('0.04'), D(10) ** 4 * c, D(10) ** 4 * b],
            [D('0.04'), -D(10) ** 4 * c - 6 * D(10) ** 7 * b, -D(10) ** 4 * b],
            [D(0), 6 * D(10) ** 7 * b, D(0)]]


def pol(y):
    x, v = y
    return [v, 1000 * (1 - x * x) * v - x]


def pol_slopes(y):
    x, v = y
    return [[D(0), D(1)], [-2000 * x * v - 1, 1000 * (1 - x * x)]]


def lorenz(y, times, length, order):
    rows, time = [y], times[0]
    for end in times[1:]:
        steps = int((end - time) / length)
        h = (end - time) / steps
        for _ in range(steps):
            x, u, z = [y[0]], [y[1]], [y[2]]
            for k in range(order):
                xz = sum(x[i] * z[k - i] for i in range(k + 1))
                xu = sum(x[i] * u[k - i] for i in range(k + 1))
                x.append(10 * (u[k] - x[k]) / (k + 1))
                u.append((28 * x[k] - u[k] - xz) / (k + 1))
                z.append((xu - D(8) * z[k] / 3) / (k + 1))
            y = [sum(c * h ** k for k, c in enumerate(s)) for s in (x, u, z)]
        time = end
        rows.append(y)
    return rows


def agree(name, first, second):
    for a, b in zip(first, second):
        for x, y in zip(a, b):
            if abs(x - y) > D('1e-18') * max(abs(y), D('1e-12')):
                sys.exit(f'{name}: {x} and {y} differ')


def main():
    times = {'robertson': [0, 40, 10000], 'pol': [0, 500, 2000], 'lorenz': [0, 1, 5]}
    times = {name: [D(t) for t in ts] for name, ts in times.items()}
    result = {}
    for name, f, slopes, start in [('robertson', robertson, robertson_slopes, [1, 0, 0]),
                                   ('pol', pol, pol_slopes, [2, 0])]:
        start = [D(x) for x in start]
        first, few = implicit(f, slopes, start, times[name], D('1e-13'))
        second, many = implicit(f, slopes, start, times[name], D('1e-14'))
        print(name, few, 'and', many, 'steps', *second[-1], flush=True)
        agree(name, first, second)
        result[name] = second
    start = [D(1), D(1), D(1)]
    first = lorenz(start, times['lorenz'], D('0.02'), 40)
    result['lorenz'] = lorenz(start, times['lorenz'], D('0.01'), 40)
    agree('lorenz', first, result['lorenz'])
    with open(sys.argv[1], 'w') as out:
        json.dump({name: {'times': [str(t) for t in times[name]],
                          'values': [[f'{x:.24e}' for x in row] for row in rows]}
                   for name, rows in result.items()}, out, indent=1)
        out.write('\n')


if __name__ == '__main__':
    main()
