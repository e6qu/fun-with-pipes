# Compile cost of `sparse` and of deleting the old `cg`

**Within the limits for the four maintained applications.** Programs that import none of
the modules may take 2% more time and 5% more memory. All 13 qualified comparisons of
the applications stay within that; three on AMD64 do not qualify. Candidate `4eb2c20e`,
reference main `04cd6d4a`,
[run 52912237777](https://github.com/e6qu/fun-with-pipes/actions/runs/52912237777),
under the [frozen contract](../linear-algebra.md#time-memory-and-compile-cost).

Change in complete emit-C time:

| Application | AMD64, session 1 | AMD64, session 2 | ARM64, session 1 | ARM64, session 2 |
|---|---|---|---|---|
| Word counting | not qualified | -2.1% | +0.1% | -0.7% |
| Numerical | -0.2% | +1.8% | -0.1% | -0.1% |
| Queued callbacks | -1.4% | not qualified | -0.0% | -0.5% |
| HTTP | +0.0% | not qualified | -0.1% | +0.2% |

- **Two synthetic programs are above 2% in one AMD64 session each:** `generic-512` by
  2.1% and `generic-32` by 2.6%. In the other session they changed by -1.9%, and by
  +1.4% without qualifying. On ARM64 all changes of synthetic programs are from -0.9%
  to +0.2%. The contract's limit names the four applications only.
- **Not qualified:** identical compiler copies may differ by at most 2%. Eight of the 64
  comparisons, all on AMD64, exceed that. None was measured again.
- **Generated C** is 903 bytes smaller in every program, because the old `cg` left the
  runtime. **Peak memory** falls by up to 1.3% and grows nowhere.

Each session has one warmup and eight balanced rounds per compiler, timing fresh
processes that emit C; the C compiler and the program's execution are excluded.
Session 1 on AMD64 ran on a Xeon Platinum 8573C, session 2 on an EPYC 9V45, and ARM64
on a Neoverse-N2. [All medians](summary.json).
