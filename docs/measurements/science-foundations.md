# Science foundations: frozen contract

Milestone 9 adds pseudorandom number generators (PRNGs), special functions,
probability distributions and descriptive statistics. This contract was written on 2026-12-27, before any
implementation, against main `875585be`. A limit that is missed stays recorded as
missed; it is not relaxed after seeing results.

## Four modules, loaded only when imported

| Module | Contents |
|---|---|
| `prng` | PRNG values, child streams, uniform numbers, ranges, shuffle, sampling |
| `special` | Gamma, beta and error functions; deterministic `ln` and `exp` |
| `dist` | Distributions: density, cumulative, quantile, sampling |
| `stats` | Sums, moments, quantiles, correlation, histograms |

Today every bundled library file is parsed and checked on every start, whether a
program uses it or not. These four are bundled with the compiler too, but are read
only after `import prng` and so on. A bundled module may import another. If a
program imports one of these names and also has a local file with that name,
compilation stops with an error naming both; neither silently wins.

The global `random.u64` and `random.f64` stay as the source of unpredictable
numbers, with the `Random` effect. `prng.from-entropy` draws a seed from them.
Everything else in the four modules is pure.

Function names below describe the required behavior. A spelling may change if
the language rejects it; the change is recorded here.

## PRNG

**Philox4x32-10** (Salmon and others, 2011). It turns a 64-bit key and a 128-bit
counter into 128 random bits, with no other state:

    key      = seed
    counter  = (stream, block)          64 bits each, block in the low half
    output   = philox(key, counter)     two U64 numbers, low words first

It suits fwp for three reasons. A PRNG is a small immutable value. Any
position can be reached directly, so later parallel work can give each piece its
own numbers regardless of worker count. It needs only 32-bit products, which
WebGPU also has.

Rules:

- `prng.seed s` has key `s`, stream 0 and position 0. No seed is altered.
- Draw `n` is half `n mod 2` of block `n div 2`. A cached second half must not
  change any result. A stream gives 2^64 − 1 numbers; the next draw traps.
- `prng.skip n` moves the position by `n` without computing the skipped numbers.
- `prng.child i`, for `i` below 2^63, evaluates the parent's block `2^63 + i`; its
  two outputs are the child's key and stream. Ordinary draws use only blocks
  below 2^63, so they never expose these values.
- A child depends on the parent's key and stream, not on its position: asking
  twice for the same child gives the same child.

For a fixed key, Philox maps different counters to different outputs. Two children
of one parent therefore always differ. Children of different parents could
coincide only by chance in 128 bits.

Conversions:

| Function | Definition |
|---|---|
| `prng.f64` | Top 53 bits times 2^−53: in [0, 1) |
| `prng.open-f64` | (Top 52 bits + 0.5) times 2^−52: in (0, 1), for logarithms and quantiles |
| `prng.below n` | Lemire's method: high half of the 128-bit product `x * n`; redraw while the low half is under `(2^64 − n) mod n`. Unbiased; zero traps |
| `prng.between low high` | Inclusive I64 range, including the full range; `low > high` traps |
| `prng.shuffle` | Fisher–Yates from the last element, using `prng.below` |
| `prng.sample k` | First `k` picks of the same process, without replacement; `k` above the length traps |
| `prng.f64s n` | Array of the next `n` values of `prng.f64`, and the PRNG after them |

## Same results everywhere

Platform C libraries disagree about the last digits of `ln` and `exp`. The four
modules must not call them. `special.ln` and `special.exp` are written in fwp from
`+ - * /`, square root, rounding and bit access, which IEEE 754 defines exactly;
fwp already disables fused operations. One source serves both engines.

This needs new primitives: `f64.to-bits` and `f64.from-bits`, and the same for
`f32`. Their contracts enter the primitive inventory. They preserve every bit,
including NaN payloads.

**Acceptance:** each function's results on the frozen inputs must be bit-identical
in the interpreter, native O1 and O2, on all six native platforms and in
WebAssembly. NaN results need only be NaN.

## Functions and accuracy limits

Reference values come from mpmath 1.4.1 (wheel SHA-256
`dc4f0ea2304480d4a9a48a94c1020571558ade522b44a6912efac63a586e140f`) at 60
significant digits, recomputed at 90; the two must round to the same F64. A runner
generates them, and the inputs, references and generator script are committed.
Inputs include each algorithm's switching points and their F64 neighbors, plus
500 fixed pseudorandom points per function, spread logarithmically where the
domain spans several powers of ten.

One ulp is the gap between neighboring F64 values at the reference result. Limits
are for the **worst** tested input, where the true result is a normal F64.

| Function | Domain tested | Limit |
|---|---|---|
| `special.ln`, `special.exp` | All positive normal and subnormal; all finite results | 1 ulp |
| `special.erf`, `special.erfc` | All finite | 2 ulp |
| `special.ln-gamma` | 1e−300 to 1e300 | 4 ulp |
| `special.digamma` | 1e−6 to 1e15 | 8 ulp, or 1e−15 absolute near its zero |
| `special.ln-beta` | Both parameters 1e−3 to 1e6 | 1e−13 relative, or absolute below 1 |
| `special.gamma-p`, `gamma-q`, `beta-inc` | Parameters 1e−2 to 1e4 | 1e−12 relative |
| The same three | Parameters 1e4 to 1e6 | 1e−11 relative |

Results below 1e−290 are excluded from relative limits for the last two rows but
must be finite and nonnegative. `ln-gamma` accepts positive inputs only.
Inputs outside a domain give NaN, as existing scalar functions do.

Distributions:

| Continuous | Discrete |
|---|---|
| uniform, normal, log-normal, exponential, gamma, chi-squared, beta, Student t, Cauchy, Weibull | Bernoulli, binomial, geometric, negative binomial, Poisson, categorical |

Each has density (or probability), its logarithm, cumulative, upper tail,
quantile, mean, variance and sampling. The upper tail is computed directly, not as
one minus the cumulative. Each distribution is its own record type behind a common
trait, so a known distribution compiles without a run-time choice. Invalid
parameters give `None` when the distribution is made; sampling cannot then fail.

| Result | Limit, with parameters 1e−2 to 1e4 |
|---|---|
| Density, cumulative, upper tail | 1e−12 relative for results of at least 1e−290 |
| Normal quantile | 1e−15 relative |
| Other continuous quantiles | 1e−11 relative, or a cumulative within 1e−11 relative of the request |
| Discrete quantiles | Smallest value whose reference cumulative reaches the request; requests closer than 1e−12 relative to a step are excluded and counted |

Normal sampling applies the normal quantile to one `prng.open-f64` value, so
every normal number uses exactly one draw. The other samplers may use rejection,
but none may call a platform math function.

Statistics:

| Function | Definition | Limit, against exact rational arithmetic on the F64 inputs |
|---|---|---|
| `stats.sum`, `mean` | Neumaier compensated summation | Sum error at most 2^−52·\|sum\| + n²·2^−104·Σ\|x\| |
| `stats.variance`, `sd` | Two passes, both compensated; divisor n − 1, with a population form | 1e−14 relative, for mean/deviation ratios up to 1e7 and n up to 1e6 |
| `stats.covariance`, `correlation` | Same method | 1e−13 relative, or absolute below 1 for correlation |
| `stats.skewness`, `kurtosis` | Population moment ratios; excess kurtosis | 1e−12 relative, or absolute below 1 |
| `stats.quantile`, `median` | Linear interpolation at (n − 1)p, the default in R and NumPy | 2 ulp of the larger neighbor |
| `stats.histogram` | Equal bins; upper edge belongs to the last bin; counts outside values | Exact |

Too few values give `None`. NaN inputs give NaN; a sum holding one sign of infinity
gives that infinity. The NIST univariate datasets are included as inputs, judged
against exact results for their F64 values rather than their decimal text.

## Statistical checks

Streams are fixed, so each check gives the same answer on every run. Seeds are
chosen here, before any sampler exists: **20261227** and **9**.

| Check | Size | Pass rule |
|---|---|---|
| PRNG | The three published Random123 vectors for `philox4x32 10`, counters at every 32-bit carry | Exact |
| `prng.below` for 3, 6, 1000 and 2^63 + 1 | 1,000,000 draws | Chi-squared p above 1e−6 |
| All orders of a 5-element shuffle | 1,200,000 shuffles | Chi-squared p above 1e−6 |
| Continuous samplers, three parameter sets each | 1,000,000 draws | √n times the Kolmogorov–Smirnov distance below 2.69 (p about 1e−6) |
| Discrete samplers, three parameter sets each | 1,000,000 draws | Chi-squared p above 1e−6, bins with expected count of at least 10 |
| 64 sibling streams | 100,000 draws each | Every pairwise correlation under 6/√n; merged draws pass Kolmogorov–Smirnov |

Around 120 such tests give roughly one chance in 8,000 of a false failure. A
failure must be explained; changing a seed is not a repair. Each kind of test also
gets a deliberately biased sampler that must fail. These checks cover our
conversions and samplers. The PRNG's own quality rests on its authors'
published BigCrush results, which this milestone cites and does not repeat.

## Time, memory and compile cost

**Programs that import none of the modules.** Reference: main `875585be`. For the
four maintained applications:

- generated C is byte-identical, apart from code for the two bit primitives if
  the runtime text itself changes;
- complete emit-C time grows by at most 2%, and peak memory by at most 5%, using
  the existing paired schedule and 2% identical-copy qualification.

Also report, without a limit, the added front-end time for importing each module.

PR A2 changes generated code for all programs on purpose, so byte identity cannot
apply to it. The same holds for PR B, whose standard-input repair changes the
runtime text in every program: there, the C may differ only in that repair. The
rule for A2 was added on 2026-12-28, before its measurement: against
main `bcce8c2e`, the same applications keep the 2% time and 5% memory limits, each
compiler must still print the same C as its identical copy, and changes in C size
are reported.

PR C also keeps the state of a fold over an array out of the heap, which again
changes generated code on purpose. It follows the rule of A2, against main after
PR B; this was added before its measurement.

**Peers.** C, Rust, Swift and Go programs implement the same algorithms and must
print the same bits. These are the first Go peers. Four workloads:

| Workload | Small | Large |
|---|---|---|
| Fill an array with uniform numbers | 1,000 | 10,000,000 |
| Sum normal samples without storing them | 1,000 | 10,000,000 |
| Shuffle an I64 array | 1,000 | 1,000,000 |
| Mean, deviation, minimum and maximum of an array | 1,000 | 10,000,000 |

Two sessions on each native Linux architecture, balanced order, and the existing
2% identical-copy qualification. Report time ratios, allocation requests and bytes,
peak managed memory and process memory. No ratio is set as a target here, because
no starting point has been measured. Two structural requirements do apply:

- summing samples and summarizing an array make no allocation per element;
- filling, and shuffling a uniquely owned array, allocate one result buffer at
  most.

## Results so far

Runs before the rename call the module `rng`; its algorithm and seeds are unchanged.

- **Compile cost: met** for all four applications.
  [Four-session report](science-compile-cost-2026-12-28/README.md).
- **Compile cost of PR A2: met** at `8ed7431c`, after `a838a3fe` missed the time
  limit for HTTP. [Both comparisons](loop-storage-compile-cost-2026-12-28/README.md).
- **Compile cost of PR B: within limits** at `ac12e04a`; HTTP does not qualify in one
  of four sessions. [Report](special-compile-cost-2026-12-28/README.md).
- **PRNG statistics: met.** Both seeds pass every `prng` check, and every biased
  control fails, on Linux ARM64 and AMD64 with identical output (`81b35aa2`).
- **Storage of PRNG loops: met by PR A2**, after PR A missed it. At `81b35aa2`,
  summing draws requested 96 bytes per draw, filling an array 112 beyond its
  result, and shuffling 208 beyond its input. At `a838a3fe`
  ([run 52243862239](https://github.com/e6qu/fun-with-pipes/actions/runs/52243862239),
  Linux ARM64 and AMD64) 100,000 elements request 112 bytes in total for summing,
  800,200 for filling and 800,168 for shuffling: the 800,000-byte array and a
  fixed remainder. `tests/prng.rs` keeps 0, 8 and 8 bytes per element as limits.
  [How the compiler does it](../design.md#loop-values-without-heap-records).
- **Special functions: met.** Interpreter, O1 and O2 give the same bits for 5,597
  inputs on Linux ARM64 and AMD64. Worst errors:

  | Function | Worst | Limit |
  |---|---|---|
  | `ln`, `exp` | 0.65 and 0.56 ulp | 1 ulp |
  | `erf`, `erfc` | 0.63 and 0.81 ulp | 2 ulp |
  | `ln-gamma` | 1.13 ulp | 4 ulp |
  | `digamma` | 1.81 ulp | 8 ulp |
  | `ln-beta` | 1.9e−15 | 1e−13 |
  | `gamma-p`, `gamma-q`, `beta-inc`, parameters to 1e4 | 1.1e−13, 1.7e−13, 5.3e−14 | 1e−12 |
  | The same three, parameters to 1e6 | below 1e−13 | 1e−11 |

- **Distributions: met.** 500 inputs for each of the 15 distributions with
  references; the categorical one is checked by exact arithmetic. No whole-number
  quantile had to be excluded. Worst errors:

  | Result | Worst | Limit |
  |---|---|---|
  | Density | 3.3e−13 (gamma) | 1e−12 |
  | Cumulative | 4.2e−13 (log-normal) | 1e−12 |
  | Upper tail | 2.4e−13 (gamma) | 1e−12 |
  | Standard normal quantile | 6.0e−16 | 1e−15 |
  | Other continuous quantiles | 1.3e−13 (log-normal) | 1e−11 |
  | Whole-number quantiles | all exact | exact |

- **Storage of summaries: met** at `5f6d03ec`
  ([run 52396929707](https://github.com/e6qu/fun-with-pipes/actions/runs/52396929707),
  Linux ARM64 and AMD64), after a miss. For every value, `sd` first requested 112
  bytes beyond the array, `summary` 176 and `kurtosis` 352, because a fold rebuilt
  its nested state for each element. Now each requests the array and less than 600
  bytes; `tests/stats.rs` keeps the limit. `quantile` sorts, which needs 16 more
  bytes per value.
- **Storage of sampling: met** at `a6cce346`
  ([run 52435237264](https://github.com/e6qu/fun-with-pipes/actions/runs/52435237264), Linux ARM64 and AMD64), after three misses.
  The peer program for normal samples requested 128 bytes per sample at `90dcb712`,
  `39a1dab3` and `e1d6779c`: a loop inside another loop's step allocated its state.
  Now 100,000 samples request 176 bytes in total. The first repairs had passed a
  simpler test program, so `tests/prng.rs` now measures the peer program itself.
- **Statistics: met.** Interpreter, O1 and O2 give the same bits on Linux ARM64 and
  AMD64. The worst error is 0.45 of its limit, for `sum`.
- **Peers: measured** at `a6cce346`. All five languages give the same checksums.
  fwp takes 1.01–2.28 times as long as C. [Report](science-peers-2026-12-29/README.md).
- **Compile cost of PR C: within limits** at `a6cce346` in every qualified comparison;
  word counting does not qualify on AMD64.
  [Report](stats-compile-cost-2026-12-29/README.md).
- **Import cost:** 5–6 ms for `prng`, 13–15 for `stats`, 29–30 for `special` and 68–73
  for `dist`.
- **Samplers: met.** All 16 distributions pass with three parameter sets and both
  seeds; the two biased controls fail in both.

Every distribution takes and returns F64, whole numbers included, so one trait
serves all of them; the contract had left this open. `student-t` has no center or
scale; `cauchy` has both. The exact reference values come from mpmath 1.4.1 at 60
and 90 digits; a runner regenerates them and compares them with the committed files.

## Delivery

| PR | Contents |
|---|---|
| A | This contract, modules loaded on import, bit primitives, `prng`, its checks and compile-cost measurement |
| A2 | Returned pairs, large loop steps and loop captures without heap storage, checked by the storage requirements above |
| B | `special` and `dist`, reference data, accuracy and sampler checks |
| C | `stats`, peer programs and measurements, Monte Carlo tutorial |

Each PR passes the nine production jobs and the documentation audit. Not included:
hypothesis tests, regression, multivariate distributions, a cryptographic
PRNG, and F32 or F128 versions of these functions.
