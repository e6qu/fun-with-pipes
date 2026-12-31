# Compile cost of `fourier`, `sin-pi` and `cos-pi`

**Within the limits where the measurement is steady enough.** Programs that import
none of the modules may take 2% more time and 5% more memory. All 56 qualified
comparisons stay within that; eight on AMD64 do not qualify. Candidate `f2a540a7`,
reference main `56526c03`,
[run 52871813164](https://github.com/e6qu/fun-with-pipes/actions/runs/52871813164),
under the [frozen contract](../linear-algebra.md#time-memory-and-compile-cost).

Change in complete emit-C time for the four maintained applications:

| Application | AMD64, session 1 | AMD64, session 2 | ARM64, session 1 | ARM64, session 2 |
|---|---|---|---|---|
| Word counting | -0.2% | -0.2% | +0.2% | -0.2% |
| Numerical | not qualified | -0.7% | +0.1% | -0.2% |
| Queued callbacks | not qualified | -0.2% | -0.3% | +0.1% |
| HTTP | not qualified | not qualified | -0.0% | +0.1% |

- **Not qualified:** identical compiler copies may differ by at most 2%. In session 1
  on AMD64 they differed by up to 5.8% for three applications and three synthetic
  programs, and in session 2 by 2.1% for HTTP and 2.8% for `generic-512`. The HTTP
  application therefore has a result on ARM64 only. None was measured again.
- **Generated C** has the same size in every program. **Peak memory** grows by at most
  0.3%.
- The compiler's source changed only by the entry for the new module.

Each session has one warmup and eight balanced rounds per compiler, timing fresh
processes that emit C; the C compiler and the program's execution are excluded.
Session 1 on AMD64 ran on a Xeon 6973P-C, session 2 on an EPYC 9V74, and ARM64 on a
Neoverse-V3. [All medians](summary.json).
