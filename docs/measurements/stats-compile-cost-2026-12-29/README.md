# Compile cost of `stats` and the loop-state changes

**No measurable extra cost, except that word counting on AMD64 is inconclusive.**
All 56 qualified comparisons stay within 2% more time and 5% more memory; the
slowest takes 1.0% more. Eight do not qualify. Candidate `a6cce346`, reference main
`e5ab8778`, [run 52435249139](https://github.com/e6qu/fun-with-pipes/actions/runs/52435249139), under the
[frozen contract](../science-foundations.md#time-memory-and-compile-cost).

Change in complete emit-C time for the four maintained applications:

| Application | AMD64, session 1 | AMD64, session 2 | ARM64, session 1 | ARM64, session 2 |
|---|---|---|---|---|
| Word counting | -0.5%, not qualified | -1.8%, not qualified | +0.2% | +0.3% |
| Numerical | +0.2% | -0.5% | +0.2% | +0.3% |
| Queued callbacks | -1.6% | +0.4% | +0.2% | -0.4% |
| HTTP | +0.7% | -1.6% | +0.6% | -0.4% |

- **Not qualified:** identical compiler copies may differ by at most 2%. For word
  counting they differed by 2.4% and 2.2% on AMD64. The other six are synthetic
  programs on AMD64: `generic-128` in both sessions, and `generic-32`,
  `generic-512`, `definitions-1024` and `nesting-512` in session 2. None was
  measured again.
- **Generated C** has the same size in 15 of 16 programs; the numerical application
  is one byte smaller.
- **Peak memory** grows by at most 0.7%.

Differences of up to about 2% show neither a cost nor a gain. Each session has one
warmup and eight balanced rounds per compiler, timing fresh processes that emit C;
the C compiler and the program's execution are excluded. The two AMD64 sessions ran
on different Intel Xeon models. [All medians](summary.json).
