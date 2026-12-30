# Compile cost of `linear` and the array operations

**Within the limits.** All 61 qualified comparisons of programs that do not import
`linear` stay within 2% more time and 5% more memory. The slowest, the HTTP
application on AMD64, takes 1.7% more; three do not qualify. Candidate `899557a1`,
reference main `cef215c5`,
[run 52733807857](https://github.com/e6qu/fun-with-pipes/actions/runs/52733807857), under the
[frozen contract](../linear-algebra.md#time-memory-and-compile-cost).

Change in complete emit-C time for the four maintained applications:

| Application | AMD64, session 1 | AMD64, session 2 | ARM64, session 1 | ARM64, session 2 |
|---|---|---|---|---|
| Word counting | -1.5% | -0.9% | -0.5% | -1.1% |
| Numerical | +0.5% | +1.0% | -0.2% | -1.1% |
| Queued callbacks | +0.0% | -1.1% | -0.9% | -1.9% |
| HTTP | +1.6% | +1.7% | -0.1% | -1.2% |

- **Not qualified:** identical compiler copies may differ by at most 2%. They
  differed by more for `generic-128`, `nesting-8` and `nesting-128`, synthetic
  programs, in session 1 on AMD64. None was measured again.
- **Generated C** grows by 1,743 bytes in every program. The runtime text gained
  three array operations and lost five matrix routines.
- **Peak memory** grows by at most 0.1%.

The HTTP application took 1.6% and 1.7% more time in both AMD64 sessions, and less
on ARM64. Differences of up to about 2% show neither a cost nor a gain. Each session
has one warmup and eight balanced rounds per compiler, timing fresh processes that
emit C; the C compiler and the program's execution are excluded. Both AMD64 sessions
ran on an EPYC 7763. [All medians](summary.json).
