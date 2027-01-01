# Numerical methods against C, Rust, Swift and Go

**fwp takes 2.4 to 20 times as long as C.** Splines, integrals and BFGS with 100
variables take 2.4–4.9 times as long, orbits 3.3–9.2 times, curve fits 7.7–10 times,
BFGS with 10 variables 10–15 times and stiff reactions 15–20 times. All five programs
print the same bits on every machine.

Source `6d0eee55`, [run 53055594788](https://github.com/e6qu/fun-with-pipes/actions/runs/53055594788), under the
[frozen contract](../numerical-methods.md). No ratio is a target.

**The work differs in one way:** the peers' derivatives are written by hand, while fwp
calculates them from the function. This concerns BFGS, curve fits and `stiff`.

## Time

Each number is fwp's median time divided by the peer's; above 1 fwp is slower. A range
covers two sessions. All four processors differ: EPYC 9V45 and 9V74 for AMD64,
Neoverse-N2 and V3 for ARM64.

| Workload | Size | Machine | C | Rust | Swift | Go |
|---|---:|---|---:|---:|---:|---:|
| Spline | 1,000 | AMD64 | 3.60–4.09 | 4.74–5.01 | 5.54–5.72 | 4.38–4.76 |
|  |  | ARM64 | 4.03–4.05 | 4.84–5.45 | 3.13–3.19 | 3.43–4.62 |
|  | 1,000,000 | AMD64 | not qualified | not qualified | not qualified | not qualified |
|  |  | ARM64 | 2.59–3.21 | 1.23–2.03 | 2.05–2.15 | 1.22–1.92 |
| Oscillating integral | 100 | AMD64 | 3.72–4.90 | 3.77–5.07 | 3.76–5.04 | 2.91–3.61 |
|  |  | ARM64 | 2.40–3.02 | 2.38–2.89 | 2.26–2.77 | 2.03–2.40 |
| BFGS | 10 | AMD64 | 14.08–14.57 | 21.71 * | 21.35–22.60 | 11.47–11.93 |
|  |  | ARM64 | 10.28–13.56 | 14.11–14.60 | 14.62–15.29 | 9.76–12.71 |
|  | 100 | AMD64 | 2.89 * | 5.10–6.08 | 5.11–6.12 | 2.79–2.86 |
|  |  | ARM64 | 2.46–3.05 | 3.37–4.05 | 3.37–4.05 | 2.46–3.00 |
| Curve fit | 100 | AMD64 | 9.07 * | 11.97 * | 7.35 * | 6.97 * |
|  |  | ARM64 | 9.00–10.04 | 8.99–9.96 | 4.97–5.46 | 7.94–8.03 |
|  | 10,000 | AMD64 | 7.69–7.95 | 10.04–10.50 | 5.94–6.54 | 6.52–6.56 |
|  |  | ARM64 | 8.22–9.43 | 8.12–9.29 | 4.52–5.07 | 7.64–7.92 |
| Orbits, `adaptive` | 100 | AMD64 | 5.30–5.84 | 5.87 * | 6.88–7.35 | 5.63–5.99 |
|  |  | ARM64 | 6.31–9.15 | 5.14–8.01 | 5.16–7.87 | 5.56–7.19 |
| Orbits, `rk4` | 100 | AMD64 | 3.31–4.24 | 6.29–7.91 | 6.71–8.40 | 4.37–5.41 |
|  |  | ARM64 | 5.44–8.90 | 7.51–11.78 | 7.42–11.92 | 5.20–8.87 |
| Reactions, `stiff` | 10,000 | AMD64 | 14.97–16.89 | 17.80–18.00 | 11.86–12.49 | 8.45–8.65 |
|  |  | ARM64 | 15.62–20.26 | 20.13–25.23 | 11.24–13.70 | 10.87–12.70 |

\* One session only. A comparison qualifies if two identical copies of each program
differ by at most 2%. Fifteen of 80 do not, all on AMD64; none was measured again.

Sizes are points for splines and fits, half-waves for the integral, variables for BFGS,
orbits, and the end time for the reactions.

## Why fwp is slower

- **Numbers with derivatives are boxed.** A function called with `Dual` numbers gets each
  one in its own 32 bytes on the heap. `stiff` and the curve fits do this for every
  evaluation. This is a candidate for milestone 12.
- **A gradient costs 155–260 times its function.** For BFGS, fwp records each operation
  of the function on a tape and then walks back through it. The function alone runs in a
  loop without the heap, so it is a strict comparison. The time per variable stays the
  same:

| Variables | Function, ns | Gradient, µs | Gradient / function |
|---:|---:|---:|---:|
| 10 | 10–16 | 1.9–3.7 | 171–231 |
| 100 | 83–166 | 19–37 | 155–250 |
| 1,000 | 746–1,659 | 194–369 | 157–260 |

- **States are arrays on the heap.** For orbits, the peers keep the four numbers of a
  state in local variables. fwp's solvers accept any number of variables, so each step
  makes new arrays.

## Arrays from written lists

An equation usually ends in `[a, b, c, d] | array.from-list`. The compiler made a linked
list of four numbers and copied it into an array. Now it fills the array directly, for
lists of 1 to 16 calculated numbers. Time after the change divided by time before,
source `e68a29e3` in run 53054959337, for the three sessions with the same processor:

| Workload | EPYC 9V74 | Neoverse-N2 | Neoverse-V3 | Bytes requested before | After |
|---|---:|---:|---:|---:|---:|
| `rk4` | 0.55 | 0.54 | 0.53 | 81,600,064 | 30,400,064 |
| `adaptive` | 0.80 | 0.81 | 0.80 | 31,212,496 | 19,976,208 |

The other workloads change by at most 2.3%, except the large spline: it took 1.60 times as
long on the EPYC 9V74, 1.23 on the N2 and 1.02 on the V3. Its loops do not use the
changed code: programs that only use `interpolate` get the same C as before, apart from a
setting that is now read once. On an ARM64 Mac both versions take the same time. On the EPYC its rounds
range from 430 to 742 ms within one session. The likely cause is other load on the shared
machines' memory; this is not verified.

## Against SciPy

fwp's time divided by SciPy's, one thread, medians of nine rounds without identical
copies. The functions for SciPy are written in Python, and its algorithms differ.

| Workload | Size | AMD64 | ARM64 |
|---|---:|---:|---:|
| `CubicSpline` | 1,000 | 1.07–1.15 | 0.90–1.09 |
| | 1,000,000 | 1.18–2.05 | 0.73–1.73 |
| `quad` | 100 | 0.33–0.44 | 0.32–0.33 |
| `minimize`, BFGS | 10 | 0.06 | 0.06 |
| | 100 | 0.39–0.45 | 0.22–0.25 |
| `least_squares`, `lm` | 100 | 2.46–2.48 | 2.49–2.65 |
| | 10,000 | 12.22–13.29 | 13.54–17.95 |
| `solve_ivp`, `RK45` | 100 | 0.04 | 0.04–0.05 |
| `solve_ivp`, `Radau` | 10,000 | 0.04–0.05 | 0.05 |

Where SciPy calls a Python function for each number, that call takes most of its time. In the
curve fit, each call handles all points at once in compiled loops, and SciPy is faster.
SciPy has no solver with fixed Runge–Kutta steps.

## Storage

Bytes requested for one more repeat, from fwp's own statistics, a counting `malloc` for C,
Rust and Swift, and Go's `runtime.MemStats`:

| Workload | Size | fwp | C | Rust | Swift |
|---|---:|---:|---:|---:|---:|
| Spline | 1,000 | 16,496 | 16,000 | 16,000 | 16,000 |
| | 1,000,000 | 16,000,128 | 16,000,000 | 16,000,000 | 16,000,000 |
| Integral | 100 | 7,360 | 3,840 | 4,000 | 4,400 |
| BFGS | 10 | 328,656 | 1,600 | 1,600 | 1,600 |
| | 100 | 19,342,776 | 88,000 | 88,000 | 88,000 |
| Curve fit | 100 | 760,880 | 12,992 | 12,992 | 13,056 |
| | 10,000 | 69,792,736 | 1,280,192 | 1,280,192 | 1,280,256 |
| `adaptive` | 100 | 19,976,208 | 0 | 0 | 352 |
| `rk4` | 100 | 30,400,064 | 0 | 0 | 64 |
| `stiff` | 10,000 | 473,824 | 0 | 0 | 6,384 |

Go requests at most 7,168 bytes more than C, except for the large fit, where it requests
30,528 more. fwp frees what it requests at once: process memory is at most 2.5 MB above
C's in every case.

## Import cost

Front-end time that an import adds to a small program, which itself takes 169–237 ms:

| Module | ms |
|---|---:|
| `real` | 2–4 |
| `interpolate` | 8–15 |
| `root` | 10–12 |
| `integrate` | 37–49 |
| `optimize` | 78–106 |
| `ode` | 124–168 |

## Method

GitHub runners with Ubuntu 24.04. `fwp build -O2` with GCC 13.3.0, `gcc -O2
-ffp-contract=off`, `rustc -O` 1.99.1, `swiftc -O` 6.4.2, `go build` 1.27.4 and 1.27.5, and SciPy
1.11.4 with NumPy 1.26.4. On AMD64 the peers are built for x86-64-v3, which fwp's
programs choose when they start. Two warmups and 20 balanced rounds per program and
copy. Each program times its own work, without process start and input preparation.
[Medians, copies and storage of both runs](summary.json);
`scripts/measure-science-peers.py --set numerical` repeats the measurement.
