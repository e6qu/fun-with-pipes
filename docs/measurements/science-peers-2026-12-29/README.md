# Random numbers and summaries against C, Rust, Swift and Go

**fwp is slower than C in all four workloads.** It takes 3–26% more time to
summarize an array, 1–74% more to fill one, 49–73% more to sum normal samples and
about twice as long to shuffle. Summaries take less time than in Rust and Go.
fwp stores nothing per element beyond one result array.

Source `a6cce346`, [run 52435241030](https://github.com/e6qu/fun-with-pipes/actions/runs/52435241030), under the
[frozen contract](../science-foundations.md#time-memory-and-compile-cost). All
five programs use the same algorithms and print the same checksums.

## Time

Each number is fwp's median time divided by the peer's; below 1 fwp is faster. A
range covers two sessions.

| Workload | Elements | Machine | C | Rust | Swift | Go |
|---|---:|---|---:|---:|---:|---:|
| Fill an array | 1,000 | AMD64 | 1.31–1.32 | 1.38–1.39 | 1.47–1.48 | 1.14–1.15 |
| | | ARM64 | 1.74 | 1.60 | 1.92 | 1.28 |
| | 10,000,000 | AMD64 | 1.01 | 1.05–1.06 | 1.10–1.11 | 1.07 |
| | | ARM64 | 1.28–1.30 | 1.21–1.22 | 1.39–1.41 | 1.23 |
| Sum normal samples | 1,000 | AMD64 | 1.73 | 1.83 | 1.93 | 1.42–1.43 |
| | | ARM64 | 1.49 | 1.65 | 1.66 | 1.29–1.30 |
| | 10,000,000 | AMD64 | 1.73 | 1.83 | 1.93 | 1.42 |
| | | ARM64 | 1.49 | 1.65–1.66 | 1.66 | 1.29 |
| Shuffle an array | 1,000 | AMD64 | 1.91–1.92 | 1.86–1.87 | 2.03–2.04 | 1.64 |
| | | ARM64 | 2.28 | 2.06 | 2.52 | 1.32 |
| | 1,000,000 | AMD64 | 2.21 * | not qualified | 2.38 * | 1.71 * |
| | | ARM64 | 1.95–2.20 | 1.92–2.18 | not qualified | 1.58–1.65 |
| Summarize an array | 1,000 | AMD64 | 1.26 | 0.92–0.93 | 1.04 | 0.51–0.52 |
| | | ARM64 | 1.08 | 0.74 | 0.88 | 0.38 |
| | 10,000,000 | AMD64 | 1.17 | 0.85 | 0.93 | 0.48 |
| | | ARM64 | 1.03–1.05 | 0.68–0.71 | 0.83–0.87 | 0.37–0.39 |

\* One session only. A comparison qualifies if two identical copies of each program
differ by at most 2%. Seven comparisons of the large shuffle do not: all four in
AMD64 session 1, Rust in AMD64 session 2, and Swift in both ARM64 sessions. They
were not measured again.

The remaining gap has not been explained. One difference is known: for a number
below a limit, fwp builds the 128-bit product from smaller multiplications, while
the peers use one wide multiplication.

## Storage

Bytes requested for one more repeat of the large case, from fwp's own statistics,
a counting `malloc` for C, Rust and Swift, and Go's `runtime.MemStats`:

| Workload | fwp | C and Rust | Swift | Go |
|---|---:|---:|---:|---:|
| Fill | 80,000,088 | 80,000,000 | 80,000,032 | 80,003,056–80,008,504 |
| Sum normal samples | 176 | 0 | 0 | up to 5,336 |
| Shuffle | 80 | 0 | 0 | 0 |
| Summarize | 176 | 0 | 0 | 0–16 |

Both structural requirements are met. Process memory for the large fill,
in KiB: fwp 80,648–80,912, C 79,280–79,896, Rust 79,772–80,312, Swift
85,972–87,000 and Go 158,696–158,928.
Go's small negative differences are noise of its collector and count as 0 here.

## What the first measurement found

[Run 52399225711](https://github.com/e6qu/fun-with-pipes/actions/runs/52399225711) at `39a1dab3` measured the same programs. fwp
then took 2.8–5.3 times as long as C for the 1,000-element cases, and normal
samples requested 128 bytes each. Three compiler changes followed:

| Found in the generated C | Now |
|---|---|
| Shifts, bit operations and wrapping arithmetic called a helper for all integer types, which computed in 128 bits | One C operation for integers up to 64 bits |
| Array loops with a record in their state counted a reference to the array for every element | The record's numbers are separate state fields; the array moves on |
| A loop inside another loop's step allocated its state | It runs as a direct loop |

The two runs used different machines, so compare their ratios to C, not their times.

## Import cost

Extra front-end time for importing one module into a small program, which itself
takes 220–239 ms: `prng` 5–6 ms, `stats` 13–15 ms, `special` 29–30 ms and `dist`
68–73 ms. Programs that import nothing pay
[nothing measurable](../stats-compile-cost-2026-12-29/README.md).

## Method

AMD EPYC 9V74 and Neoverse-N2 runners of GitHub, Ubuntu 24.04. `fwp build -O2` with
GCC 13.3.0, `gcc -O2 -ffp-contract=off`, `rustc -O` 1.99.1, `swiftc -O` 6.4.2 and
`go build` 1.27.4. Two warmups and 20 balanced rounds per program and copy. Each
program times its own work with a monotonic clock, without process start and input
preparation. [Medians, copies and storage](summary.json);
`scripts/measure-science-peers.py` repeats the measurement.
