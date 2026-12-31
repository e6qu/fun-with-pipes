"""The workloads of numerical_peer.fwp by SciPy, whose algorithms and last digits differ.

`numerical_reference.py WORKLOAD SIZE REPEATS` prints the nanoseconds taken. The functions
are written in Python, as SciPy's users write them, so calling them takes most of the time.
SciPy has no solver with the classic method of Runge and Kutta.
"""
import math
import sys
import time

import numpy as np
from scipy import integrate, interpolate, optimize

TURN = 6.283185307179586


def spline(n):
    i = np.arange(n)
    xs = i + (i * i % 7) * 0.1
    ys = ((31 * i + 17 * (i % 101)) % 1009).astype(float)
    wanted = (i * 7919 % n + 0.35) * (xs[-1] / n)
    return lambda: interpolate.CubicSpline(xs, ys, bc_type='not-a-knot')(wanted).sum()


def integral(n):
    def run():
        value, error, *others = integrate.quad(lambda x: math.sin(math.pi * n * x * x), 0.0, 1.0,
                                               epsabs=1e-10, epsrel=0.0, limit=100000)
        assert error <= 1e-10, others
    return run


def bfgs(n):
    start = np.where(np.arange(n) % 2 == 0, -1.2, 1.0)

    def run():
        found = optimize.minimize(optimize.rosen, start, jac=optimize.rosen_der, method='BFGS',
                                  options=dict(gtol=1e-8, maxiter=10000))
        assert np.abs(found.jac).max() <= 1e-5, found
    return run


def fit(n):
    i = np.arange(n)
    t = 10.0 * i / n
    y = (1 + 2 * t) / (1 + 0.5 * t + 0.1 * t * t) + (i * 37 % 101 - 50) * 0.0002

    def differences(p):
        return (p[0] + p[1] * t) / (1 + p[2] * t + p[3] * t * t) - y

    def slopes(p):
        above, below = p[0] + p[1] * t, 1 + p[2] * t + p[3] * t * t
        return np.stack([1 / below, t / below, -above * t / below**2, -above * t * t / below**2], axis=1)

    def run():
        found = optimize.least_squares(differences, [0.5, 1.0, 0.2, 0.2], jac=slopes, method='lm',
                                       xtol=1e-10, ftol=1e-15, gtol=1e-15)
        assert found.success, found
    return run


def orbit(_, state):
    x, y, u, v = state
    square = x * x + y * y
    cube = square * math.sqrt(square)
    return u, v, -x / cube, -y / cube


def adaptive(n):
    def run():
        found = integrate.solve_ivp(orbit, (0.0, n * TURN), [0.5, 0.0, 0.0, 1.7320508075688772],
                                    method='RK45', rtol=1e-10, atol=1e-10, t_eval=[n * TURN])
        assert found.success, found
    return run


def stiff(n):
    def reactions(_, x):
        slow, fast, square = 0.04 * x[0], 1e4 * x[1] * x[2], 3e7 * x[1] * x[1]
        return fast - slow, slow - fast - square, square

    def slopes(_, x):
        b, c = 1e4 * x[2], 1e4 * x[1]
        return [[-0.04, b, c], [0.04, -b - 6e7 * x[1], -c], [0.0, 6e7 * x[1], 0.0]]

    def run():
        found = integrate.solve_ivp(reactions, (0.0, n), [1.0, 0.0, 0.0], method='Radau',
                                    jac=slopes, rtol=1e-6, atol=1e-6, t_eval=[n])
        assert found.success, found
    return run


def main():
    _, workload, size, repeats = sys.argv
    prepare = dict(spline=spline, integral=integral, bfgs=bfgs, fit=fit, adaptive=adaptive, stiff=stiff)
    run = prepare[workload](int(size))
    start = time.monotonic_ns()
    for _ in range(int(repeats)):
        run()
    print(time.monotonic_ns() - start)


if __name__ == '__main__':
    main()
