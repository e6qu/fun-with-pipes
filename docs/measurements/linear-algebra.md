# Linear algebra and transforms: frozen contract

Milestone 10 adds matrix factorizations, eigenvalues, singular values, least
squares, Fourier transforms and sparse matrices. This contract was written on
2026-12-29, before any implementation. A limit that is missed stays recorded as
missed; it is not relaxed after seeing results.

## One implementation of each routine

Today `solve`, `determinant`, `inverse`, `cholesky`, `qr` and `cg` accept F64 only.
Each is written twice, in `src/linalg.rs` for the interpreter and in the C runtime
for native programs. `solve` and `determinant` also repeat the same elimination.

This milestone writes each routine once, in fwp, for every number type that has the
needed arithmetic. The Rust and C copies are then deleted, with their six
primitives. The old names move into the module below; no compatibility layer stays.

**Condition for deleting a copy.** The fwp routine takes at most 1.10 times as long
as the C routine it replaces, at sizes 8, 64 and 256, on both Linux architectures.
If it is slower, the compiler is improved first. If that fails, the copy stays and
the miss is recorded here. `qr` changes algorithm, so it is compared with a C
program using the new one.

## Three modules, loaded only when imported

| Module | Contents |
|---|---|
| `linear` | Factorizations, solving, least squares, eigenvalues, singular values, rank, condition |
| `fourier` | Transforms of any length and their inverses, real input, convolution |
| `sparse` | Compressed rows, products, iterative solvers |

`special` gains `sin-pi` and `cos-pi`, which `fourier` needs. As in milestone 9, no
module calls a platform math function: only `+ - * /`, square root, rounding and
bit access.

Function names describe the required behavior. A spelling may change if the
language rejects it; the change is recorded here.

## Routines

| Routine | Method | Result when it cannot answer |
|---|---|---|
| `linear.lu` | Partial pivoting; gives a value that solves, inverts and has a determinant without repeating the elimination | `None` if a pivot is zero |
| `linear.cholesky` | Lower triangle | `None` if not positive definite |
| `linear.qr` | Householder reflections | Always answers |
| `linear.qr-pivoted` | The same with column pivoting; rank for an explicit tolerance | Always answers |
| `linear.least-squares` | QR, for full column rank | `None` if a diagonal element of R is zero |
| `linear.least-squares-svd` | Shortest solution, for an explicit tolerance | `None` without convergence |
| `linear.eigen-symmetric` | Tridiagonal form, then implicit QL | `None` without convergence |
| `linear.eigen` | Balancing, Hessenberg form, then double-shift QR; complex values and vectors | `None` without convergence |
| `linear.svd` | QR, then one-sided Jacobi | `None` without convergence |
| `linear.condition` | Largest over smallest singular value | `None` without convergence |
| `linear.condition-estimate` | Hager and Higham's 1-norm estimate from an LU value | Always answers |
| `fourier.forward`, `inverse` | Factors 2, 3, 5 and 7; Bluestein's method for other lengths | Always answers |
| `fourier.forward-real`, `inverse-real` | Half-length transform for even lengths | Always answers |
| `sparse.cg` | Conjugate gradients | Reports that it stopped early |
| `sparse.gmres` | Restarted, with explicit restart length | Reports that it stopped early |

One-sided Jacobi usually takes longer than bidiagonal methods, but finds small
singular values more accurately. The milestone accepts that cost and reports it.

Iterative solvers take the tolerance and the largest number of steps as arguments.
They return the solution, the steps taken, the final residual and whether it met
the tolerance. A Jacobi preconditioner is a separate, explicit argument.

A NaN or infinity in the input never causes an endless loop or an out-of-range
access. The routine gives `None` or a result containing NaN.

## Number types and derivatives

| Routine | F32 | F64 | F128 | `Dual` derivatives |
|---|---|---|---|---|
| LU, solve, inverse, determinant | yes | yes | yes | yes |
| Cholesky | yes | yes | yes | yes |
| QR and least squares by QR | yes | yes | yes | yes, at full rank |
| Pivoted QR, SVD, eigenvalues, condition | yes | yes | yes | no |
| Fourier | yes | yes | no | no |
| Sparse products | yes | yes | yes | yes |
| Sparse solvers | yes | yes | yes | no |

Fourier has no F128 because `sin-pi` is accurate to F64 only. Reverse-mode
differentiation through these routines is not promised. A routine without
derivatives must reject `Dual` values when the program is compiled.

## Accuracy limits

*u* is half the gap between 1 and the next number: 2^−24, 2^−53 or 2^−113. ‖·‖ is the
Frobenius norm unless marked. *k* is the larger dimension. The checker computes
every residual in exact rational or 60-digit arithmetic, never in the tested type.

| Result | Quantity | Limit |
|---|---|---|
| LU | ‖PA − LU‖ / (‖L‖ ‖U‖) | *k u* |
| Solve | ‖b − Ax‖∞ / (‖A‖∞ ‖x‖∞ + ‖b‖∞), growth matrix excluded | 10 *k u* |
| Cholesky | ‖A − LLᵀ‖ / ‖A‖ | 10 *k u* |
| QR, both forms | ‖A − QR‖ / ‖A‖ | 10 *k u* |
| Least squares | ‖Aᵀ(b − Ax)‖ / (‖A‖ (‖A‖ ‖x‖ + ‖b‖)) | 20 *k u* |
| Symmetric eigenvalues | Largest error / ‖A‖₂ | 10 *k u* |
| Symmetric eigenvectors | ‖AV − VΛ‖ / ‖A‖ | 20 *k u* |
| General eigenvectors, unit length | ‖AV − VΛ‖ / ‖A‖ | 50 *k u* |
| Singular values | Largest error / ‖A‖₂ | 10 *k u* |
| Singular vectors | ‖A − UΣVᵀ‖ / ‖A‖ | 20 *k u* |
| Orthogonality of Q, V, U | ‖QᵀQ − I‖ | 20 *k u* |
| 1-norm condition estimate | Share of the true value | From 0.1 to 1 + 1e−6 where the true value is below 1e10 |
| `sin-pi`, `cos-pi` | All finite F64 | 1 ulp |
| Fourier, factors 2, 3, 5, 7 | ‖error‖₂ / ‖result‖₂ | 5 *u* · max(1, log₂ n) |
| Fourier, other lengths | The same | 20 *u* · max(1, log₂ n) |
| Sparse solvers | Reported residual against the exact one, both relative to ‖b‖ | 100 *k u* · ‖A‖ ‖x‖ / ‖b‖ |
| Derivatives | Relative difference from the exact derivative, condition below 100 | 1e−12 in F64 |

**Matrices**, at sizes 1, 2, 3, 8, 33 and 100:

- fixed pseudorandom ones from `prng`, seeds **20261229** and **10**;
- identity, zero, diagonal with entries from 1e−150 to 1e150 (1e−15 to 1e15 in
  F32), and repeated columns;
- Hilbert, to size 12; Wilkinson's W21+; and the growth matrix for partial pivoting;
- the second-difference matrix, whose eigenvalues have a formula;
- a Jordan block, a companion matrix and a rotation, for general eigenvalues;
- Läuchli's matrix, for orthogonality; tall and wide shapes for QR and SVD.

A singular input must give the stated answer. Exactly zero matrices use absolute
limits of zero. Overflowing intermediate norms count as failures.

**Transform lengths:** 1 to 64, 97, 100, 127, 128, 243, 625, 1000, 1009, 1024, 2187,
2401 and 4096, against a 60-digit reference. Lengths 65,536, 65,537 and 1,000,000
are checked by transforming back, with twice the limit.

**Engines:** interpreter, native O1 and O2 give the same bits on all six native
platforms and in WebAssembly, except for the bits of a NaN.

Each check also gets a deliberately damaged result that must fail.

## Time, memory and compile cost

**Storage.** For matrices the caller no longer needs, a factorization requests at
most its result arrays plus four vectors of length *k*. General eigenvectors and the
SVD may use two more matrices of the input's size. No loop allocates per element. A transform whose length has only factors 2, 3, 5 and 7 requests at most
three arrays of its input's size, including the table of factors.

**Peers.** C, Rust, Swift and Go use the same algorithms and must print the same
bits. Two sessions on each native Linux architecture, balanced order, with the
existing 2% identical-copy qualification.

| Workload | Sizes |
|---|---|
| LU solve | 8, 64, 512 |
| Symmetric eigenvalues and vectors | 8, 64, 256 |
| SVD | 8, 64, 256 |
| Fourier transform | 1,024; 1,009; 1,048,576 |
| Sparse product, second differences on a square grid | 1,000 and 1,000,000 unknowns |

Report time ratios, allocation and process memory. Apart from the deletion
condition above, no ratio is a target, because no starting point has been measured.
One established library, LAPACK for matrices and FFTW for transforms, is timed at
the same sizes as a reference. It is not a goal to match it.

**Cache, SIMD and workers.** Report time per operation as matrices grow past each
cache level, whether the compiled inner loops use vector instructions, and sparse
products under `CpuParallel` 1, 2 and 4. The worker count must not change any bit.

**Programs that import none of the modules.** Emit-C time grows by at most 2% and
peak memory by at most 5% for the four maintained applications, against main before
each PR. Deleting primitives shortens the runtime text, so changes in C size are
reported rather than forbidden. Also report the time to import each module.

## Results so far

- **The old copies are deleted, against the condition above.** No routine met it at
  every size on both architectures: the misses are size 8, and QR at size 64 on
  AMD64. On 2026-12-30 the maintainer decided to delete `solve`, `determinant`,
  `inverse`, `cholesky` and `qr` anyway, with the times at `1e7bc73d` below. The
  condition itself is unchanged. `cg` was deleted in part D, when
  `sparse.cg` replaced it.
  `tests/run/linear_bits.fwp` now compares bits with a separate C program.

- **Compile cost of programs that do not import `linear`: within the limits** at
  `899557a1`, at most 1.7% more time and 0.1% more memory.
  [Report](linear-compile-cost-2026-12-30/README.md).
- **All tests pass without the old copies** at `899557a1`
  ([run 52733321705](https://github.com/e6qu/fun-with-pipes/actions/runs/52733321705), Linux ARM64 and AMD64). This includes every
  size of the accuracy and derivative checks in the interpreter, up to 151 rows; its
  reports equal those of O2.
- **WebAssembly gives the same bits** at `899557a1`
  ([run 52733349548](https://github.com/e6qu/fun-with-pipes/actions/runs/52733349548)):
  `tests/run/linear_bits.fwp` prints what the C program calculated, in the
  interpreter and in compiled programs, for sizes 1 to 20. The run itself failed,
  only because `lib/linear.fwp` was not formatted. The whole suite passes at
  `14c6764f` ([run 52748232029](https://github.com/e6qu/fun-with-pipes/actions/runs/52748232029)).
- **Importing `linear` takes 11 to 12 ms** at `14c6764f`
  ([run 52748227511](https://github.com/e6qu/fun-with-pipes/actions/runs/52748227511)): emitting C for one line takes 175.6 ms without
  it and 186.3 ms with it on ARM64 (Neoverse-V3), and 207.5 and 219.7 ms on AMD64
  (Xeon 6975P-C). Medians of 40 fresh processes each.
- **LU agreement: met** at `87ac47f8`
  ([run 52470336217](https://github.com/e6qu/fun-with-pipes/actions/runs/52470336217),
  Linux ARM64 and AMD64). Interpreter, O1 and O2 give the same bits, and solutions
  and determinants equal those of the old routines.
- **LU time: missed** at `87ac47f8`
  ([run 52470806099](https://github.com/e6qu/fun-with-pipes/actions/runs/52470806099)).
  Median of 15 rounds in one program that alternates both routines:

  | Size | ARM64 (Neoverse-V3) | AMD64 (Xeon 8573C) | Limit |
  |---|---|---|---|
  | 8 | 5.71 times C | 5.21 times C | 1.10 |
  | 64 | 8.00 | 10.63 | 1.10 |
  | 256 | 8.15 | 12.29 | 1.10 |

  In the generated C, the row update checks
  the range, looks up the reference count and sets up cleanup for every element it
  writes, and checks its index arithmetic for overflow. None of this can become
  vector instructions.
- **LU time in later rounds: still missed**, except for the values in
  bold and size 256 on AMD64 at `5845d2cb`. Times C at sizes 8, 64 and 256. Runners differ between rounds, so compare a
  row with C and not with the row above it:

  | Commit | Change | ARM64 | AMD64 |
  |---|---|---|---|
  | `78a8fd8a` ([run](https://github.com/e6qu/fun-with-pipes/actions/runs/52479029693)) | `array.update-from` for row updates | 4.10, 1.87, 1.25 | 2.54, 2.22, 1.44 |
  | `5dd2e9a2` ([run](https://github.com/e6qu/fun-with-pipes/actions/runs/52487425012)) | `array.exchange`, direct `array.set` | 5.64, 1.63, 1.17 | 3.03, 1.63, 1.18 |
  | `5845d2cb` ([run](https://github.com/e6qu/fun-with-pipes/actions/runs/52502517961)) | no effective change to LU | 5.50, 1.61, 1.15 | 3.41, 1.33, 1.05 |
  | `07b13d24` ([run](https://github.com/e6qu/fun-with-pipes/actions/runs/52511820946)) | owner count read once for each loop; one elimination step | 3.58, 1.41, 1.12 | 1.72, 1.64, 1.49 |
  | `b985084e` ([run](https://github.com/e6qu/fun-with-pipes/actions/runs/52517497223)) | vector row updates; `solve` as single loops | 14.67, 4.95, 1.88 | 7.57, 5.47, 3.14 |
  | `c5626bc5` ([run](https://github.com/e6qu/fun-with-pipes/actions/runs/52529288580)) | loop state stays in locals when a step ends in nested matches | 2.31, **0.89**, **0.62** | 2.07, 1.50, 1.32 |
  | `0e7234ae` ([run](https://github.com/e6qu/fun-with-pipes/actions/runs/52537886366)) | matrices copied as one block; row updates on floating-point variables | 2.62, **0.87**, **0.72** | 1.28, 1.44, 1.68 |
  | `b212768f` ([run](https://github.com/e6qu/fun-with-pipes/actions/runs/52544746335)) | each row update in a C function of its own | 2.66, **0.99**, **0.75** | 1.67, **0.62**, **0.48** |
  | `d292383b` ([run](https://github.com/e6qu/fun-with-pipes/actions/runs/52549087896)) | `array.fold-pairs` in `solve`, still through a closure | 10.83, 4.43, 1.77 | 7.53, 3.37, 1.53 |
  | `6df784dc` ([run](https://github.com/e6qu/fun-with-pipes/actions/runs/52557620959)) | the same without a closure | 2.06, **0.84**, **0.60** | 1.68, **0.61**, **0.44** |
  | `f7b3e822` ([run](https://github.com/e6qu/fun-with-pipes/actions/runs/52562130752)) | loops step by element position | 2.35, **0.79**, **0.70** | 1.27, **0.61**, **0.51** |
  | `5e02e098` ([run](https://github.com/e6qu/fun-with-pipes/actions/runs/52565274208)) | array stores always inlined | 2.39, **0.78**, **0.70** | 1.14, **0.53**, **0.42** |
  | `d4d9c597` ([run](https://github.com/e6qu/fun-with-pipes/actions/runs/52575636466)) | the same on ARM64, where GCC had left one out | 1.63, **0.71**, **0.56** | 1.35, **0.62**, **0.57** |
  | `c000fa45` ([run](https://github.com/e6qu/fun-with-pipes/actions/runs/52589409373)) | `array.exchange` swaps words in one loop | 1.62, **0.69**, **0.55** | 1.41, **0.45**, **0.42** |
  | `10e3609b` ([run](https://github.com/e6qu/fun-with-pipes/actions/runs/52592648241)) | no change to LU; other processors | 2.08, **0.76**, **0.68** | 1.22, **0.60**, **0.50** |
  | `9f358c3a` ([run](https://github.com/e6qu/fun-with-pipes/actions/runs/52595783444)) | one loop that finds the next pivot while it eliminates | 1.54, **0.67**, **0.55** | **1.04**, **0.52**, **0.42** |
  | `e5102c4c` ([run](https://github.com/e6qu/fun-with-pipes/actions/runs/52598409365)) | no change to LU's algorithm; other processors | 1.91, **0.71**, **0.65** | 1.30, **0.50**, **0.48** |
  | `32fa07e6` ([run](https://github.com/e6qu/fun-with-pipes/actions/runs/52600725982)) | no change to LU | 1.90, **0.71**, **0.65** | 1.26, **0.66**, **0.57** |
  | `1e7bc73d` ([run](https://github.com/e6qu/fun-with-pipes/actions/runs/52612009860)) | no change to LU; EPYC 9V45 | 1.96, **0.70**, **0.65** | **1.01**, **0.53**, **0.41** |

  `5845d2cb` was meant to read the owner count once for each loop, but the compiler
  rejected every LU loop, which a test reported. Its differences from `5dd2e9a2`
  therefore show how much the runners vary. `b985084e` is slower because the
  compiler left the nested matches of a loop step in functions of their own, so the
  loops of `solve` allocated their state for every element. At `c5626bc5` the row
  update uses vector instructions on ARM64 (GCC 13) but not on AMD64 (GCC 15).
  At `b212768f` it uses them on both, so only size 8 still misses the limit.
- **Cholesky time: missed** at `b212768f` (same run), against a C program with the
  same loops: 2.34, 3.63 and 3.38 times C on ARM64, and 1.88, 4.13 and 4.10 on
  AMD64, at sizes 8, 64 and 256. The loop over columns checks the range of both
  elements and all index arithmetic for every product it subtracts. At `d292383b`
  the sums use `array.fold-pairs`, but the optimizer left its function in two
  stages, so every product allocated a closure: 15.69, 67.22 and 73.25 times C on
  ARM64, and 15.65, 80.49 and 101.33 on AMD64. A test reported it.
  Without the closure, at `6df784dc`: 1.83, 1.40 and 1.15 on ARM64, and 1.56, 1.27
  and 1.12 on AMD64. Stepping by element position, at `f7b3e822`: 1.71, 1.42 and
  1.14, and 1.40, 1.25 and **1.07**. Only the last is within the limit.
  Clearing the rest of each row at once, at `5e02e098`, was slower: 3.25, 2.15 and
  1.31, and 2.61, 2.12 and 1.40, because its function captures nothing and the
  optimizer left it in two stages. In one stage, at `d4d9c597`: **1.10**, **0.90** and
  **0.93**, and 1.14, **1.08** and **1.04**. Only size 8 on AMD64 still misses the limit.
  Unchanged code at `c000fa45` gave 1.56 there on a Xeon 6975P-C, so the ratio at
  that size depends on the processor. At `9f358c3a`: 1.17, **0.90** and **0.92** on
  ARM64, and 1.56, **0.98** and **1.01** on AMD64. At `e5102c4c`: **1.06**, **0.92**
  and **0.94**, and 1.56, **0.96** and **0.99**. At `32fa07e6`, on an EPYC 7763:
  **1.06**, **0.92** and **0.95**, and 1.105, **1.08** and **1.03**. Unchanged code at
  `1e7bc73d`: 1.24, **1.06** and **1.00**, and 1.60, **1.00** and **1.05**.
- **Determinant and inverse time: missed at size 8 on ARM64 only**, first measured at
  `1e7bc73d` (same run as LU). Determinant: 2.19, **0.68** and **0.64** times C on
  ARM64, and **0.94**, **0.50** and **0.41** on AMD64. Inverse: 1.23, **0.42** and
  **0.40**, and **1.00**, **0.33** and **0.24**. The C routine for the inverse
  eliminates in another order, so its bits differ.
- **Time of one call** at `1e7bc73d`, in nanoseconds, C then library:

  | Routine | Size 8, ARM64 | Size 8, AMD64 | Size 64, ARM64 | Size 64, AMD64 |
  |---|---|---|---|---|
  | LU and solve | 337, 661 | 402, 406 | 53,777, 37,714 | 34,991, 18,513 |
  | Determinant | 213, 466 | 300, 280 | 51,379, 34,883 | 33,429, 16,609 |
  | Inverse | 776, 954 | 542, 542 | 264,873, 112,039 | 158,107, 52,567 |
  | Cholesky | 298, 369 | 225, 360 | 33,250, 35,183 | 19,488, 19,556 |
  | QR, both factors | 840, 2,186 | 605, 1,244 | 184,219, 146,358 | 52,690, 77,899 |
- **Accuracy, F64 and F32: within every limit** at `d292383b`
  ([run 52549130251](https://github.com/e6qu/fun-with-pipes/actions/runs/52549130251),
  Linux ARM64 and AMD64): 330 cases at O1 and O2, and the 278 of up to 33 rows in
  the interpreter. The largest value is 0.21 of its limit. All 604 results damaged
  on purpose were noticed. Size 100 in the interpreter followed at `899557a1`.
- **Accuracy, F128: within every limit** at `d4d9c597`
  ([run 52575666709](https://github.com/e6qu/fun-with-pipes/actions/runs/52575666709),
  Linux ARM64 and AMD64), together with F64 and F32 again: 525 cases at O1 and O2,
  and the 441 of up to 33 rows in the interpreter. The largest F128 value is 0.161
  of its limit, and all 939 damaged results were noticed. This run also has the
  matrix of ones and the scaled reflections described below.
- **Derivatives: within the limit** at `1e7bc73d`
  ([run 52612040183](https://github.com/e6qu/fun-with-pipes/actions/runs/52612040183), Linux ARM64 and AMD64). The values below are from
  `32fa07e6` ([run 52600755496](https://github.com/e6qu/fun-with-pipes/actions/runs/52600755496)),
  before a repair of the checker.
  Of 88 cases at O1 and O2, and 56 of up to 13 rows in the interpreter, the largest
  difference is 4.5e−15, with a limit of 1e−12. The checker itself failed on one
  case: the derivative of a 1 by 1 orthogonal factor is zero, which the library
  gave, but 100 digits left a tiny remainder that the checker divided by. It now
  uses the error itself where the exact derivative is zero.
  `scripts/check-linear-derivatives.py` compares LU, solve, determinant, inverse, Cholesky, QR and least squares with exact
  derivatives, for a random direction and conditions up to 47. The contract does not
  say what its relative difference is taken over: the check uses the norm of the
  error of a whole result over the norm of the exact one.
- **Two corrections to the accuracy check.** With repeated columns, rounding can
  leave a small pivot, so LU gives factors for some matrices (38 of 201 random
  ones in plain Python). Those cases now accept either answer and check any factors.
  A matrix of ones, which is eliminated without rounding, must give `None`.
- **QR of a matrix of ones was wrong in F32.** In the plain Python version of the
  same formulas, ‖QᵀQ − I‖ was 1.21 at 33 rows, with a limit of 3.9e−5. After a few
  reflections the columns are so small that their numbers have few digits left. Each
  reflection now comes from the column divided by its largest element, which keeps
  every case of that version within 0.16 of the limit.

- **Storage, F64 at 200 rows: within every limit** at `e5102c4c`
  ([run 52598438022](https://github.com/e6qu/fun-with-pipes/actions/runs/52598438022),
  Linux ARM64 and AMD64, O2). QR was over it before: at `c000fa45` ([run 52589439994](https://github.com/e6qu/fun-with-pipes/actions/runs/52589439994),
  Linux ARM64 and AMD64, O2). Bytes requested beyond the matrix itself: LU 1,888,
  inverse 321,896, Cholesky 0. LU and Cholesky reuse the storage of the matrix. QR
  took 669,440 and QR with its orthogonal factor 695,264, over a limit of 650,496.
  At `10e3609b` ([run 52592677590](https://github.com/e6qu/fun-with-pipes/actions/runs/52592677590))
  they still took 666,240 and 688,864. One loop of `_reflect` needs nine values, and
  the compiler kept at most eight in variables: above that it built a record for
  every reflection and retained three arrays for every row.
- **QR time: missed** at `10e3609b`
  ([run 52592648241](https://github.com/e6qu/fun-with-pipes/actions/runs/52592648241)),
  against a C program with the same formulas, for both factors: 5.21, 1.26 and
  **0.76** times C on ARM64 (Neoverse-N2), and 4.88, 2.78 and 1.34 on AMD64 (EPYC
  9V74), at sizes 8, 64 and 256. With up to 16 loop values in variables, at
  `9f358c3a` ([run 52595783444](https://github.com/e6qu/fun-with-pipes/actions/runs/52595783444)):
  2.62, **0.75** and **0.56**, and 2.82, 1.64 and **1.02**. QR still requested 663,040
  bytes, and 682,464 with the orthogonal factor: the first state of that loop was
  still built as a record. Without it, at `e5102c4c`
  ([run 52598409365](https://github.com/e6qu/fun-with-pipes/actions/runs/52598409365)): 2.69,
  **0.85** and **0.67**, and 2.85, 1.78 and 1.14. Working on a contiguous copy of each
  column, at `32fa07e6` ([run 52600725982](https://github.com/e6qu/fun-with-pipes/actions/runs/52600725982)):
  2.77, **0.86** and **0.66**, and 2.49, 1.77 and **1.05**. Without an integer division
  for each element of the identity and the triangle, at `1e7bc73d`
  ([run 52612009860](https://github.com/e6qu/fun-with-pipes/actions/runs/52612009860)): 2.60, **0.79** and **0.65**, and 2.05, 1.48 and **0.97**.
  At `899557a1` ([run 52733294288](https://github.com/e6qu/fun-with-pipes/actions/runs/52733294288)), on an EPYC 7763 as at
  `32fa07e6`: 2.60, **0.80** and **0.65**, and 2.40, 1.63 and **1.04**.
  At size 64 the vector loops are those of C; the rest is checks and calls for each
  row. A first
  comparison at `c000fa45` was void: the programs factored different matrices, which
  their check values showed.
- **LU at size 8, by instruction** (same run, AMD64): retaining and releasing the
  matrix around each search for a pivot takes about 1,050 instructions for each
  system, a tenth of the library's work.

### Part B: eigenvalues, singular values and pivoted QR

- **Two results have another form than planned.** `linear.eigen` gives the real and
  the imaginary parts as two arrays, because an array of `Complex` records takes a
  separate allocation for each element. `linear.qr-pivoted` gives the QR factors and
  the column order; `linear.rank` reads the rank for an explicit tolerance.
- **Accuracy: within every limit** at `e5f4a12d`
  ([run 52821838073](https://github.com/e6qu/fun-with-pipes/actions/runs/52821838073),
  Linux ARM64 and AMD64, with equal reports): 1,683 cases in F32, F64 and F128 at O1
  and O2, and the 1,410 of up to 33 rows in the interpreter. All 2,971 damaged results
  were noticed. The 1-norm estimate reached the true value, which is its upper bound. Largest share of the other limits: orthogonality of singular vectors 0.913
  (F32, 100 rows), of symmetric eigenvectors 0.327, and general eigenvectors 0.093.
- **Storage, F64 at 200 rows: within every limit** in the same run.
- **Every size in the interpreter equals compiled code**, number by number, up to 100
  rows, at `08d6adcd` ([run 52833120482](https://github.com/e6qu/fun-with-pipes/actions/runs/52833120482),
  Linux ARM64 and AMD64). At `e5f4a12d` these jobs had reached their limit of 60
  minutes, because the interpreter copies an array for each write; they are now
  divided by number type and into four parallel shares.
- **Compile cost of programs that do not import `linear`: one miss** at `08d6adcd`,
  2.1% more time in one of 64 comparisons, with a limit of 2%.
  [Report](eigenvalues-compile-cost-2026-12-30/README.md).
- **Importing `linear` takes 73 to 77 ms** at `08d6adcd`
  ([run 52833146039](https://github.com/e6qu/fun-with-pipes/actions/runs/52833146039)):
  emitting C for one line takes 240.0 ms without it and 317.6 ms with it on ARM64
  (Neoverse-N2), and 237.9 and 311.0 ms on AMD64 (Xeon 8573C). It was 11 to 12 ms for
  part A, on other processors. The module has 4.8 times as much code now.
- **QR time with the shared reflection** (same run), at sizes 8, 64 and 256: 2.65,
  **0.79** and **0.65** times C on ARM64, and 2.54, 1.56 and **1.05** on AMD64. That is
  within the range of part A.
- **Repairs found by these checks:** F32 matrices of ones gave no singular values or
  symmetric eigenvalues; `linear.svd` read outside its array; the vectors of
  `linear.eigen` were wrong while its balancing factors shared storage with a scratch
  row; and the checker did not notice a damaged F128 condition number.
- **Same bits on every platform:** `tests/run/linear_spectra.fwp` prints a digest of
  each result for sizes up to 20. Its expected output comes from this library, not
  from a separate program; the accuracy check above is what shows the numbers right.

### Part C: `sin-pi`, `cos-pi` and `fourier`

- **`sin-pi` and `cos-pi`: within the limit** at `19d59dc0`
  ([run 52869404146](https://github.com/e6qu/fun-with-pipes/actions/runs/52869404146),
  Linux ARM64 and AMD64, equal bits): at most 0.80 and 0.62 units in the last place for
  580 inputs each, including the smallest and largest numbers.
- **Accuracy of transforms: within every limit** at `7e84364e`
  ([run 52881984085](https://github.com/e6qu/fun-with-pipes/actions/runs/52881984085),
  Linux ARM64 and AMD64): 3,940 cases at O1 and O2, up to length 4,096, and 3,796 up to
  1,024 in the interpreter, with the same bits. The largest error is 0.15 of its limit,
  and every damaged result was noticed. Transforming 65,536, 65,537 and 1,000,000
  numbers and back stays within twice the limit.
- **Storage: within the limit** in the same run, for 5,040 numbers. Two earlier
  versions were over it. At `19d59dc0` the step of 7 needed 18 loop values, above the 16
  that stay in variables, and `forward` requested 29,197,952 bytes against 246,016. With
  its constants inside the loop it requested 161,600 at `579f987c`, but `inverse` still
  requested 322,912, because its last division copied arrays that it owned.
- **Convolution has no limit in this contract.** Its check uses that of other lengths,
  relative to the product of both inputs' sizes: at most 0.013 of it.
- **`fourier.inverse-real` takes the length**, because `n / 2 + 1` numbers fit an even
  and an odd length.
- **Time:** medians of 15 rounds at `7e84364e`
  ([run 52885951599](https://github.com/e6qu/fun-with-pipes/actions/runs/52885951599)),
  F64, GCC `-O2`, Neoverse-N2 and EPYC 7763, against C with the same formulas and equal
  results. This contract sets no target.

  | Length | ARM64, times C | AMD64, times C | One transform, ARM64 | One transform, AMD64 |
  |---|---|---|---|---|
  | 1,024 | 2.17 | 2.40 | 0.095 ms | 0.089 ms |
  | 1,009 (Bluestein) | 2.35 | 2.64 | 0.47 ms | 0.46 ms |
  | 1,048,576 | 2.01 | 1.93 | 158 ms | 178 ms |

  Each includes making the input and the table of angles.
- **Importing `fourier` takes 64 to 71 ms** in the same run, including `special`.
- **Compile cost of programs that import no module: within the limits** where the
  measurement qualifies. [Report](fourier-compile-cost-2026-12-31/README.md).

### Part D: `sparse`

- **Solvers: within the limit** at `4eb2c20e`
  ([run 52912188317](https://github.com/e6qu/fun-with-pipes/actions/runs/52912188317),
  Linux ARM64 and AMD64): 1,152 cases at O1 and O2 with up to 100 unknowns, and 900 with
  up to 33 in the interpreter, with the same bits. They cover products, conjugate
  gradients and GMRES, with and without the Jacobi preconditioner, in F32, F64 and F128.
  The reported residual is off by at most 0.005 of its limit, and every damaged result was
  noticed.
- **Products have no limit in this contract.** The check allows (c + 2) *u* times the sum
  of the sizes of a row's c products. The largest error is 0.32 of that.
- **One demand of the checker was too strict.** It asked F32 solvers for a residual of
  1e−5 on the second-difference matrix with 100 rows. They stopped at 1.3e−5 to 1.5e−5 and
  said so, but computing `a x` may itself add 1.1e−4. The checker now accepts a missed
  tolerance only below that rounding error.
- **Storage:** ten more steps of conjugate gradients request at most 4,096 bytes,
  because the arrays are reused; the test also limits one product, `cg` and `gmres`.
- **Workers:** 1, 2, 4 and 256 give the bits of the serial product. Every failure joins
  the workers and releases the result.
- **`cg` in Rust and C is deleted**, with its test. `sparse.cg` replaces it.
- **Derivatives and undefined numbers** are tested at `b3b7038b`: products carry `Dual`
  derivatives, and both solvers stop for a NaN or an infinity in the matrix or the vector.
- **Peers, caches, vector instructions and workers:** C, Rust, Swift and Go give the same
  bits in all 14 cases. For matrices from 64 rows on, fwp takes 0.54–1.28 times as long as
  C and 0.99–2.37 times as long as Rust; sparse products take 2.3–4.4 times as long as in
  C. [Report](linear-peers-2026-12-31/README.md).
- **Importing `sparse` takes 15 to 18 ms** in the same run.
- **Adding `sparse` and deleting `cg` keeps the compile cost of the four applications
  within the limits** where the measurement qualifies.
  [Report](sparse-compile-cost-2026-12-31/README.md).

## Delivery

| PR | Contents |
|---|---|
| A | This contract; LU, Cholesky, QR and least squares; deletion of the old copies |
| B | Symmetric and general eigenvalues, SVD, rank and condition |
| C | `sin-pi`, `cos-pi` and `fourier` |
| D | `sparse`, workers, peer measurements and a tutorial |

Each PR passes the nine production jobs and the documentation audit. Not included:
generalized eigenvalues, banded storage, sparse direct solvers, transforms in
several dimensions, and a BLAS or LAPACK binding.
