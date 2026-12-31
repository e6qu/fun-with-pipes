# Linear algebra, transforms and sparse products against C, Rust, Swift and Go

**fwp is slower than Rust and Swift almost everywhere, and faster than C and Go on
larger LU factorizations.** For matrices from 64 rows on it takes 0.54–1.28 times as
long as C and 0.99–2.37 times as long as Rust. Matrices of 8 rows take 1.4–2.1 times as
long as in C, transforms 1.6–2.9 times and sparse products 2.3–4.4 times. No storage
is allocated for each element.

Source `42260488`, [run 52914983259](https://github.com/e6qu/fun-with-pipes/actions/runs/52914983259), under the
[frozen contract](../linear-algebra.md#time-memory-and-compile-cost). All five
programs use the same algorithms and print the same checksums. No ratio is a target.

## Time

Each number is fwp's median time divided by the peer's; below 1 fwp is faster. A
range covers two sessions. The ARM64 sessions ran on different processors, a
Neoverse-V3 and a Neoverse-N2.

| Workload | Size | Machine | C | Rust | Swift | Go |
|---|---:|---|---:|---:|---:|---:|
| Solve equations by LU | 8 | AMD64 | 1.78 | 2.00–2.01 | 1.44 | 1.29 |
|  |  | ARM64 | 1.52–2.12 | 1.93–2.32 | 1.27–1.45 | 1.19–1.48 |
|  | 64 | AMD64 | 0.68 | 1.65 | 1.57–1.58 | 0.51 |
|  |  | ARM64 | 0.68–0.72 | 1.21–1.24 | 1.16–1.23 | 0.65–0.66 |
|  | 512 | AMD64 | 0.62 | 1.39–1.40 | 1.40 | 0.62 |
|  |  | ARM64 | 0.54–0.70 | 0.99–1.19 | 1.00–1.20 | 0.53–0.69 |
| Symmetric eigenvalues | 8 | AMD64 | 2.09 | 2.13 | 2.00 | 1.86 |
|  |  | ARM64 | 1.58–2.12 | 1.70–2.16 | 1.58–2.01 | 1.45–1.87 |
|  | 64 | AMD64 | 1.28 | 2.37 | 2.36 | 1.18 |
|  |  | ARM64 | 0.86–0.98 | 1.37–1.51 | 1.36–1.48 | 0.86–0.95 |
|  | 256 | AMD64 | 1.02 | not qualified | 1.97 | 0.99 |
|  |  | ARM64 | 0.74–0.82 | 1.28–1.37 | 1.27–1.37 | 0.75–0.81 |
| Singular values | 8 | AMD64 | 1.64–1.65 | 1.83 | 1.87 | 1.47 |
|  |  | ARM64 | 1.38–1.68 | 1.52–1.81 | 1.53–1.82 | 1.24–1.42 |
|  | 64 | AMD64 | 1.16 | 1.65–1.66 | 1.64–1.65 | 1.00 |
|  |  | ARM64 | 0.92–0.98 | 1.34–1.37 | 1.36 | 0.92–0.94 |
|  | 256 | AMD64 | 1.03 | 1.41 | 1.39 | 0.99 |
|  |  | ARM64 | 0.87 | 1.21–1.22 | 1.22 | 0.85–0.86 |
| Fourier transform | 1,009 | AMD64 | 2.86 | 3.21–3.22 | 2.61–2.62 | 2.04–2.05 |
|  |  | ARM64 | 1.67–2.37 | 1.86–2.47 | 1.54–1.98 | 1.53–1.76 |
|  | 1,024 | AMD64 | 2.33–2.34 | 3.00 | 2.29 | 1.74 |
|  |  | ARM64 | 1.61–2.16 | 1.98–2.55 | 1.56–1.86 | 1.39–1.55 |
|  | 1,048,576 | AMD64 | 2.49–2.52 | 2.99–3.01 | 2.41–2.43 | 2.11 |
|  |  | ARM64 | 1.72–2.00 | 1.97–2.15 | 1.69–1.89 | 1.58–1.60 |
| Sparse product | 1,000 | AMD64 | 4.38 | 3.61 | 4.01 | 2.61–2.63 |
|  |  | ARM64 | 2.94–2.96 | 2.29–2.36 | 2.80–2.96 | 1.95–2.03 |
|  | 1,000,000 | AMD64 | 2.47–2.71 | 2.20–2.55 | 2.49–2.73 | 1.99 * |
|  |  | ARM64 | 2.26–2.55 | 1.79–2.02 | 2.36–2.55 | 1.65–1.69 |

\* One session only. A comparison qualifies if two identical copies of each program
differ by at most 2%. Three do not, all on AMD64: Rust for eigenvalues of size 256 in
both sessions, and Go for the large sparse product in session 2. None was measured
again.

- **C is not the fastest peer.** GCC 13 at `-O2` seldom uses vector instructions for
  loops of unknown length, while fwp marks its range updates for it. Rust and Swift
  compile the same loops with LLVM.
- **Sparse products are the largest gap.** The library's loop is written for any number
  type. In the generated C, its state has 11 values, copied for every element; that this
  causes the gap has not been measured. The kernel behind `sparse.apply-on`, for F64
  only, does the same work on one thread in 33–54% of the time.

## Against LAPACK and FFTW

These libraries use other algorithms, so their last digits differ. fwp's time divided
by theirs, one thread, medians of nine rounds without identical copies:

| Workload | Size | Library | AMD64 | ARM64 |
|---|---:|---|---:|---:|
| Solve equations | 8 | OpenBLAS `dgesv` | 1.26–1.29 | 0.99–1.04 |
| | 64 | | 1.71–1.72 | 1.16–1.42 |
| | 512 | | 4.21–4.25 | 2.48–3.42 |
| Symmetric eigenvalues | 8 | OpenBLAS `dsyevd` | 1.40 | 1.15–1.23 |
| | 64 | | 2.84 | 1.94–2.14 |
| | 256 | | 5.50–5.73 | 3.88–4.26 |
| Singular values | 8 | OpenBLAS `dgesdd` | 1.48 | 1.45 |
| | 64 | | 8.39–8.63 | 6.15–6.88 |
| | 256 | | 19.36–19.54 | 13.28–15.31 |
| Fourier transform | 1,009 | FFTW, `FFTW_ESTIMATE` | 1.57–1.58 | 2.00–2.48 |
| | 1,024 | | 0.55–0.56 | 1.12–1.22 |
| | 1,048,576 | | 7.69–8.00 | 4.60–5.16 |

FFTW prepares a new plan for each transform, as fwp prepares its table of angles; that
preparation dominates at 1,024. `linear.svd` uses one-sided Jacobi rotations, which cost
more and give small singular values more accurately. fwp does not adapt to the size of
the caches.

## Growing matrices

Nanoseconds for each multiplication of an LU solution, medians of nine rounds in
session 1 on AMD64 and in both ARM64 sessions:

| LU size | Matrix KiB | Xeon, fwp | Xeon, C | V3, fwp | V3, C | N2, fwp | N2, C |
|---:|---:|---:|---:|---:|---:|---:|---:|
| 16 | 2 | 0.96 | 0.68 | 0.91 | 0.87 | 1.19 | 0.93 |
| 32 | 8 | 0.52 | 0.48 | 0.50 | 0.70 | 0.62 | 0.70 |
| 64 | 32 | 0.34 | 0.49 | 0.41 | 0.60 | 0.42 | 0.58 |
| 128 | 128 | 0.31 | 0.44 | 0.34 | 0.55 | 0.36 | 0.53 |
| 256 | 512 | 0.25 | 0.40 | 0.30 | 0.53 | 0.34 | 0.51 |
| 512 | 2,048 | 0.24 | 0.39 | 0.28 | 0.52 | 0.35 | 0.51 |
| 1,024 | 8,192 | 0.32 | 0.43 | 0.28 | 0.53 | 0.35 | 0.52 |
| 2,048 | 32,768 | 0.30 | 0.41 | 0.28 | 0.53 | 0.33 | 0.50 |

The Xeon has 48 KiB of first-level and 2 MiB of second-level cache for each core. Beyond
the second level, its time per multiplication rises from 0.24 to 0.32 ns. The
Neoverse-V3 (64 KiB and 3 MiB) and N2 (64 KiB and 1 MiB) change little.

**Vector instructions:** in the disassembly of fwp's program, on both architectures, six
functions for updating a range of an array multiply two or more F64 numbers at once. Those
for transforms and sparse products multiply one at a time. Sums of products do so too,
because another order of additions would change the bits.

## Sparse products on workers

Microseconds for one product, the median of nine rounds. All give the same bits.

| Unknowns | Processor | `sparse.apply` | 1 worker | 2 workers | 4 workers |
|---:|---|---:|---:|---:|---:|
| 1,000 | Xeon 6975P-C | 12.0 | 4.0–4.1 | 39.5 | 58.2–60.8 |
| | Neoverse-V3 | 8.8 | 4.0 | 26.3 | 58.4 |
| | Neoverse-N2 | 10.7 | 5.1 | 31.7 | 72.8 |
| 1,000,000 | Xeon 6975P-C | 12,025–13,358 | 5,136–6,790 | 2,734–3,032 | 2,581–2,701 |
| | Neoverse-V3 | 10,534 | 5,712 | 2,889 | 1,577 |
| | Neoverse-N2 | 10,827 | 5,362 | 2,854 | 1,586 |

Starting threads costs more than a small product: with 1,000 unknowns, workers make it
slower. The Xeon runner has two cores with two threads each, so four workers gain little.

## Storage

Bytes requested for one more repeat, from fwp's own statistics, a counting `malloc` for C,
Rust and Swift, and Go's `runtime.MemStats`:

| Workload | Size | fwp | C and Rust | Swift |
|---|---:|---:|---:|---:|
| Solve equations | 512 | 2,107,512 | 2,105,344 | 2,105,440 |
| Symmetric eigenvalues | 256 | 536,824 | 532,480 | 532,640 |
| Singular values | 256 | 2,109,160 | 2,103,296 | 2,103,488 |
| Fourier transform | 1,048,576 | 50,332,112 | 50,331,648 | 50,331,840 |
| Sparse product | 1,000,000 | 8,000,184 | 8,000,000 | 8,000,032 |

Go requests the same as C, apart from up to 5,336 bytes of its runtime. Process memory is
within 1,500 KiB of C's in every case but one: the large sparse product takes 214 MB
against 104 MB in C, because `sparse.from-entries` sorts and merges entries that the
peers write in order.

## Import cost

Importing `linear` adds 56–72 ms to the front-end time of a small program, which itself
takes 178–226 ms; `fourier` adds 48–62 ms and `sparse` 15–18 ms.

## Method

GitHub runners with Ubuntu 24.04. `fwp build -O2` with GCC 13.3.0, `gcc -O2
-ffp-contract=off`, `rustc -O` 1.99.1, `swiftc -O` 6.4.2 and `go build` 1.27.4. fwp's
programs choose x86-64-v3 instructions when they start, so the peers are built for them,
Go with `GOAMD64=v3`. Swift's inner loops use pointers, without index checks. Two warmups
and 20 balanced rounds per program and copy. Each program times its own work, without
process start and input preparation. [Medians, copies and storage](summary.json);
`scripts/measure-science-peers.py --set linear` repeats the measurement.

The first run, 52912199105, compared all results but stopped before saving its times: the
formula for test matrices overflowed at 1,024 rows, where fwp traps.
