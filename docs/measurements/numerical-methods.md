# Numerical methods: frozen contract

Milestone 11 adds interpolation, integrals, root finding, optimizers and solvers for
ordinary differential equations (ODEs). This contract was written on 2026-12-31,
before any implementation. A limit that is missed stays recorded as missed; it is not
relaxed after seeing results.

## Reuse before adding

The library has none of these methods yet, but it has parts of them:

| Existing | Decision |
|---|---|
| `linear.Real` and `sparse.Real`, two traits for the same numbers | One trait in a small module `real`, used by both and by the new modules, with the helpers for indexing, norms and powers of two that they repeat |
| `dist._solve`, a safeguarded Newton method | Replaced by `root.newton` if every quantile keeps its limit and takes at most 1.10 times as long; otherwise it stays and the miss is recorded |
| `linear.lu`, `linear.qr`, `linear.least-squares` | Used for every linear system; no second elimination |
| `derivative`, `jacobian`, `value-and-grad` | Used for every derivative; no finite differences |
| `special.exp`, `special.ln` | Used for step sizes and variable changes, so bits do not depend on the platform |

## Five modules, loaded only when imported

Function names describe the required behavior. A spelling may change if the language
rejects it; the change is recorded here.

| Function | Method | Number types |
|---|---|---|
| `interpolate.linear` | Straight lines between points | F32, F64, F128 |
| `interpolate.spline` | Cubic, with an explicit end condition: natural, given slopes, or not-a-knot | F32, F64, F128 |
| `interpolate.monotone` | Fritsch and Carlson's cubic, which adds no new extremes | F32, F64, F128 |
| `integrate.adaptive` | Gauss–Kronrod with 10 and 21 points, halving the interval with the largest error | F64 |
| `integrate.endpoints` | Tanh-sinh, for integrands that are infinite at an end | F64 |
| `integrate.samples` | Simpson's rule for equally spaced values | F32, F64, F128 |
| `root.bracketed` | Brent's method between two points with different signs | F32, F64, F128 |
| `root.newton` | Newton's method with `Dual`, kept inside a bracket | F32, F64, F128 |
| `root.system` | Newton's method with the Jacobian matrix and a line search | F64 |
| `optimize.minimum` | Brent's method for one variable, without derivatives | F64 |
| `optimize.bfgs`, `optimize.l-bfgs` | Quasi-Newton with reverse-mode gradients and a Wolfe line search | F64 |
| `optimize.least-squares` | Levenberg–Marquardt with the Jacobian matrix | F64 |
| `optimize.simplex` | Nelder and Mead's method, without derivatives | F64 |
| `ode.adaptive` | Dormand and Prince's method of order 5 with an error estimate of order 4 | F64 |
| `ode.stiff` | Radau IIA of order 5, with the Jacobian matrix from `Dual` | F64 |
| `ode.leapfrog` | Fixed steps for positions and velocities; keeps the energy error bounded | F32, F64, F128 |

Infinite intervals use an explicit change of variable. Both ODE solvers can give values
at requested times without shortening their steps. Differential-algebraic, partial and
delay equations, constrained optimization and events are outside this milestone.

**Derivatives.** Interpolated values carry `Dual` derivatives of the position and of the
data. The other functions reject `Dual` when the program is compiled.

**Added on 2026-12-31, by decision, before any ODE solver was written:** `ode.rk4`, the
classic Runge–Kutta method of order 4 with fixed steps, for F32, F64 and F128. It has no
error estimate, so it reports none and has no tolerance; the number of steps is an
argument. It is for a predictable cost, a fixed time grid, and derivatives: unlike the
other solvers it accepts `Dual`, for the start, the parameters and the length of a step.

| Result of `ode.rk4` | Quantity | Limit |
|---|---|---|
| Order, on decay, the oscillator and two bodies with eccentricity 0.5 | Slope of error against step length, before rounding dominates | 3.8 to 4.2 |
| One step on y' = λy | Relative to 1 + z + z²/2 + z³/6 + z⁴/24, z = λh, for −1 ≤ z ≤ 1 | 10 *u* |
| Derivatives by the start and by a parameter | Relative difference from the derivative of the same steps in 60 digits | 1e−12 in F64 |
| Work | Evaluations per step | exactly 4 |
| Storage | Arrays of the state's size requested per step | at most 6 |

An undefined value ends the steps early and is reported. Its peers are timed on two
bodies, 100 orbits of 1,000 steps.

**Changed on 2026-12-31, before implementation:** `root.system` becomes `optimize.system`.
It needs `linear`, and importing that takes about 60 ms, which users of `root` and `dist`
should not pay.

**Clarified on 2026-12-31, after the first run of the checker:** an integral counts as
solvable only for tolerances of at least 50 *u* · ∫|f|, the smallest error that the table
below asks for. The checker had also counted high powers of x from 2 to −1 at smaller
tolerances. For x³¹ and 1e−12, rounding alone is far larger than the tolerance. The
function said `Stalled` in 27 such cases, as it should. These cases are still run
and listed, and a wrong `Met` still fails.

**Added on 2026-12-31, after the first run of the checker for part B:**

- **Values too small for the type.** In F32, x⁹ is exactly 0 for every x closer to 0
  than about 1e−5. At tolerance 1e−6 the root finders took such an x for the root and
  said `Met`, 4 and 7 times too far away. After an exact 0 they now try the
  positions one tolerance to each side, and say `Stalled` if the function is 0 there
  too. The checker lists these cases as unsolvable, as it does for tolerance 0.
- **`optimize.simplex` had no limit in the table below.** The test asks for a position
  within 100 *tol*, and within √*tol* for Powell's singular function, whose minimum is
  flat.

## Explicit limits and honest results

- Every tolerance and every largest number of steps or evaluations is an argument.
  There are no defaults.
- Every iterative method returns its answer, an error estimate, the evaluations used
  and why it stopped: `Met`, `Limit`, `Stalled` (no further progress is possible in
  this number type) or `Undefined` (the function gave a NaN or an infinity).
- An interpolation outside its points gives `None`; it never extrapolates.
- Unsorted or repeated positions, too few points, a bracket without a change of sign
  and a tolerance that is negative or NaN give `None`.
- No input causes an endless loop or an out-of-range access.

## Accuracy limits

*tol* is the requested tolerance and *u* half the gap between 1 and the next number.
References use exact or 60-digit arithmetic, never the tested type.

| Result | Quantity | Limit |
|---|---|---|
| Interpolation at its own points | Error | 0, exact |
| Interpolation elsewhere | Relative to the largest data value, against the same formula in 60 digits, condition below 100 | 100 *u* |
| Spline through a cubic, not-a-knot | Relative to the largest data value | 100 *u* |
| Monotone interpolation | New extremes in 1,000 positions per interval | none |
| Integrals reported `Met` | True error / max(*tol*, 50 *u* · ∫\|f\|) | 1 |
| Roots reported `Met` | True distance to a root / max(*tol*, 4 *u* · \|root\|) | 1 |
| Systems reported `Met` | Size of the function's value / *tol* | 1 |
| Minimum of one variable, `Met` | True distance / max(*tol*, 4 √*u* · \|x\|) | 1 |
| Optimizers with gradients, `Met` | Gradient's largest element / *tol* | 1 |
| Least squares | Parameters against certified values, *tol* 1e−12 | 6 equal digits |
| ODE solvers, `Met` | True error at the end / *tol*, problems that do not amplify errors | 100 |
| Order of both ODE solvers | Slope of error against work | at least 4.5 |
| Leapfrog, two bodies, eccentricity 0.5, 1,000 orbits of 1,000 steps | Relative energy error, first and last 100 orbits | last at most 1.1 times first |

A result that says `Met` but misses its limit is a failure. One that stops for another
reason is not, but the checker lists it, and at most 5% of the solvable problems of each
function may do so.

**Problems**

| Function | Problems with known answers |
|---|---|
| Interpolation | Random points from `prng`, seeds **20261231** and **11**; a cubic; steps; Runge's function; 2, 3, 4, 10, 100 and 10,000 points |
| Integrals | Polynomials to degree 31; oscillating, peaked and discontinuous integrands; 1/√x, ln x; Gaussian and 1/(1+x²) on infinite intervals; a divergent one, which must not say `Met` |
| Roots | Simple, triple and very flat ones; the pole of 1/x, which must not say `Met`; systems by Rosenbrock, Powell and Broyden |
| Optimizers | Rosenbrock with 2, 10 and 100 variables, Beale, Powell's singular function, a quadratic with condition 1e6 |
| Least squares | NIST's certified nonlinear problems Misra1a, Thurber, MGH09, MGH10, Eckerle4 and Rat43, from both starting points |
| ODEs, not stiff | Decay, oscillator, two bodies with eccentricity 0, 0.5 and 0.9, Lorenz to time 5 |
| ODEs, stiff | Robertson, Van der Pol with μ = 1000, a linear system with rates 1 and 1e6 |

`ode.stiff` must take at most a hundredth of the steps of `ode.adaptive` on the last
problem at *tol* 1e−6.

**Engines.** The interpreter, native O1 and O2 give the same bits on all six native
platforms and in WebAssembly, except for the bits of a NaN. User functions in the tests
call `special`, not platform math functions.

Each check also gets a deliberately damaged result that must fail.

## Time, memory and compile cost

**Storage.** No loop of the library allocates per element. Evaluating an interpolation
allocates nothing. With an integrand or root function that allocates nothing,
evaluations allocate nothing, apart from the list of intervals. An ODE step
requests at most 16 arrays of the state's size for `adaptive`, and for `stiff` at most
8 matrices and 32 such arrays.

**Peers.** C, Rust, Swift and Go use the same algorithms and must print the same bits.
Two sessions on each native Linux architecture, balanced order, with the existing 2%
identical-copy qualification.

| Workload | Sizes |
|---|---|
| Spline, build and evaluate at as many positions | 1,000 and 1,000,000 points |
| Adaptive integral of an oscillating function | tolerance 1e−10 |
| BFGS on Rosenbrock | 10 and 100 variables |
| Levenberg–Marquardt curve fit, 4 parameters | 100 and 10,000 points |
| Two bodies, `adaptive` | 100 orbits at tolerance 1e−10 |
| Robertson, `stiff` | to time 1e4 at tolerance 1e−6 |

The peers write their derivatives by hand, while fwp calculates them automatically. The
report states that difference and also times fwp's gradient alone against its function.
Report time ratios, allocation and process memory. No ratio is a target, because no
starting point has been measured. SciPy is timed as a reference, not as a goal.

**Programs that import none of the modules.** Emit-C time grows by at most 2% and peak
memory by at most 5% for the four maintained applications, against main before each PR.
Also report the time to import each module. Importing `linear` or `sparse` may not take
more than 2% longer after `real` is split off.

## Results so far

**Part A: interpolation and integrals.** All limits that apply are met, on Linux ARM64
and AMD64, at O1, O2 and in the interpreter.

| Result | Limit | Measured |
|---|---|---|
| Interpolated values, 737 cases | share of the limit at most 1 | 0.054 |
| Integrals reported `Met`, `adaptive` | the same | 0.507 |
| Integrals reported `Met`, `endpoints` | the same | 0.434 |
| Solvable integrals not met | at most 5% | none of 307 |
| Bytes for each additional interpolated value | 0 | 0 |
| Bytes for each additional evaluation, `endpoints` | 0 | 0 |
| The same, `adaptive`, for its list of intervals | 3.1 in the test | 2.6 |
| Time to import `linear`, `sparse` | at most 1.02 times main | 1.003–1.004 |
| Emit-C time of the four applications | at most 1.02 times main | 0.76–1.01 |

- Slopes and samples have no limit in this contract. They reach 0.011 and 0.090 of the
  limits chosen for the test.
- `interpolate` adds 9 ms to the compilation of a program that imports it, and
  `integrate` 36–37 ms.
- **The first version requested memory for every evaluation:** 69 bytes in `endpoints`,
  40 in `adaptive`, and up to 224 for a value of a curve. Loops that capture a function
  or can end in a trap now keep their state in variables. Curves return tuples instead
  of calling functions with one argument at a time.
- **The first version compiled other programs up to 6.4% slower.** The second is faster
  than main. [Both comparisons](numerical-compile-cost-2026-12-31/README.md).
- **A curve inside `array.generate` stopped the compiler**, also on main. The check of
  borrowed captures rejected correct code when only one arm of a match kept a field.
  `tests/run/borrowed_field_arms.fwp` covers it.
- `tests/run/numerical_bits.fwp` compares the bits of curves and integrals on all native
  platforms and in WebAssembly.

**Part B: roots and optimizers.** The same results at O1, at O2 and in the interpreter,
on an ARM64 Mac and on Linux ARM64 and AMD64.

| Result | Limit | Measured |
|---|---|---|
| Roots reported `Met`, 58 solvable cases | share of the limit at most 1 | 0.381 |
| `minimum`, 14 cases | the same | 0.536 |
| `bfgs` and `l-bfgs`, 12 cases each | the same | 0.936 and 0.992 |
| `system`, 6 cases | the same | 0.658 |
| `least-squares`, 6 NIST problems from both starts | 6 equal digits | all; largest share 0.00004 |
| `simplex`, 6 cases | the test's own | 0.017 |
| Solvable cases not met | at most 5% | none |
| Bytes for each additional evaluation, `bracketed` and `minimum` | 0 | 0 |
| The same, `newton` | 0 | **64, missed** |

- **`root.newton` misses the storage limit.** A function that takes and gives a `Dual`
  is called through its general form, which puts the argument and the result on the
  heap, 32 bytes each. They are freed at once; at most 48 bytes are live.
- `root` adds 12–13 ms to the compilation of a program that imports it, and `optimize`
  107–108 ms, most of it for `linear`. Importing `linear` takes at most 1.003 times as
  long as on main, and `sparse` 1.009 times (limit 1.02).
- **Emit-C time missed the limit of 2% once, by 0.004 points.** The first run (53036047915)
  has word frequency at +2.004% in one of four sessions, where two copies of main's
  compiler had raw medians 2.7% apart. The other sessions gave −0.4% to +1.3%. A second run on the final
  source (53040326837) gave −0.2% to +0.4%, and at most +1.6% for the other three
  applications. Both runs count. Generated C has the same size as on main, and the only
  change of the compiler is the list of library modules.
- **The methods for several variables** request whole arrays for each evaluation, and
  the function's own tape. Gradients no longer pass through lists: with 32 variables,
  `bfgs` requests 5,216 bytes for each evaluation instead of 8,928.
- **`dist._solve` stays.** For 15 gamma quantiles it takes 2 to 5 evaluations of the
  distribution, and `root.newton` 5 to 7, although it was given an interval around the
  answer. That is far more than 1.10 times the work. `_solve` also needs no interval,
  only a start.

**Part C: differential equations.** The same results at O1, at O2 and in the interpreter,
on an ARM64 Mac and on Linux ARM64 and AMD64. The interpreter skips two cases that take
300,000 and a million steps.

| Result | Limit | Measured |
|---|---|---|
| Error at the end / tolerance, steady problems, `adaptive` | 100 | 2.03 |
| The same, `stiff` | 100 | 1.67 |
| Order of `adaptive` | at least 4.5 | 5.2–7.1 |
| Order of `stiff` | at least 4.5 | 5.2–6.7 |
| Solvable cases not met, `adaptive` | at most 5% | none of 29 |
| The same, `stiff` | at most 5% | 1 of 40 |
| Steps of `stiff` on rates 1 and 1e6, against `adaptive` | at most 1/100 | 35 against 302,453 |
| Energy error of `leapfrog`, last against first 100 orbits | at most 1.1 | 1.0 |
| Order of `rk4` | 3.8 to 4.2 | 4.04–4.07 |
| One step of `rk4` | 10 *u* | 2.8 *u* |
| Derivatives through `rk4` | 1e−12 | 1.2e−14 |
| Evaluations in a step of `rk4` | 4 | 4 |
| Arrays requested per step, `rk4`, 100 variables | 6 | 2.2 |
| The same, `adaptive` | 16 | 14 |
| Bytes per step of `stiff`, 60 variables | 245,760 | 233,889 |
| The same, 10 variables | 8,960 | **19,674, missed** |

- **`stiff` misses the storage limit for few variables.** It calls the function with
  `Dual` numbers, and each one is boxed in 32 bytes, as in `root.newton`.
- **`adaptive` requests 20 arrays per step for 10 variables**, 1,600 bytes: the headers
  of the arrays and a few small records are as large as the numbers there. The contract
  named no size; the test uses 100 variables.
- **The case of `stiff` that is not met** is Robertson's problem at tolerance 1e−4. Its
  second variable stays below 4e−5, so the tolerance permits any value of it, also a
  negative one, from which the solution diverges. The solver says `Stalled`. The module's
  documentation tells users to choose a smaller tolerance or another unit.
- `ode` adds 169–175 ms to the compilation of a program that imports it: it imports
  `optimize` and `linear`.
- **Problems that amplify errors** have no limit. After three orbits the error is 17 to
  1,530 times the tolerance, for Lorenz's equations at time 5 it is 14 to 163 times.
- **Between the ends of its steps, `stiff` is less accurate:** up to 34 times the tolerance
  on steady problems and 53 times on the others.
- `scripts/generate-ode-references.py` solves the problems without a formula in 40-digit
  arithmetic, twice with different steps; both agree to 18 digits.

**Part D: other languages.** fwp, C, Rust, Swift and Go print the same bits for all ten
workloads on Linux ARM64 and AMD64. [Times, storage and SciPy](numerical-peers-2027-01-01/README.md).

| Workload | fwp's time / C's |
|---|---:|
| Splines, integral, BFGS with 100 variables | 2.4–4.9 |
| Orbits, `adaptive` and `rk4` | 3.3–9.2 |
| Curve fits | 7.7–10.0 |
| BFGS with 10 variables | 10.3–14.6 |
| Stiff reactions | 15.0–20.3 |

- **Derivatives cause part of the gap.** The peers' are written by hand. A gradient of fwp
  takes 155–260 times as long as its function alone, and `Dual` numbers are boxed when a
  function is called. Both are candidates for milestone 12.
- **Arrays from written lists no longer pass through a list.** That makes `rk4` 45–47% and
  `adaptive` 19–20% faster on the same processors, and `rk4` requests 63% fewer bytes.
- **Writing the lessons found an error in the compiler:** it lost track of the effects of
  a function given to a callback, and rejected correct programs.
- The comparison with C for the large spline does not qualify on AMD64.
- **Emit-C time** of the four applications grows by at most 0.5%. A first version of the
  fix compiled one synthetic program up to four times as slowly.
  [Both comparisons](numerical-peers-compile-cost-2027-01-01/README.md).

## Delivery

| PR | Contents |
|---|---|
| A | `real`, `interpolate`, `integrate` |
| B | `root`, `optimize` |
| C | `ode` |
| D | Peers, storage report, and tutorials for integrating an orbit and fitting a curve |
