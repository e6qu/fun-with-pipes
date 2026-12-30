# Compile cost of eigenvalues and singular values

**Within the limits, except one of 64 comparisons.** Programs that do not import
`linear` may take 2% more time and 5% more memory. The queued-callback program took
2.1% more time in one of its four sessions. Candidate `08d6adcd`, reference main
`913126ca`, [run 52833171493](https://github.com/e6qu/fun-with-pipes/actions/runs/52833171493),
under the [frozen contract](../linear-algebra.md#time-memory-and-compile-cost).

Change in complete emit-C time for the four maintained applications:

| Application | AMD64, session 1 | AMD64, session 2 | ARM64, session 1 | ARM64, session 2 |
|---|---|---|---|---|
| Word counting | +0.4% | +0.8% | -0.6% | +0.5% |
| Numerical | -0.1% | -0.5% | +0.1% | +0.1% |
| Queued callbacks | +1.1% | **+2.1%** | -0.1% | +0.7% |
| HTTP | +1.5% | +0.5% | +1.4% | +0.2% |

- **The miss has no known cause in the compiler.** Its source did not change: only the
  text of `lib/linear.fwp` inside it grew. In the same session, second copies of the
  same two compilers differed by -0.1%, and the two copies of the reference by 1.2%.
- **All 64 comparisons qualify:** identical copies differ by at most 2%.
- **Generated C** has the same size in every program. **Peak memory** grows by at most
  0.7%.

Each session has one warmup and eight balanced rounds per compiler, timing fresh
processes that emit C; the C compiler and the program's execution are excluded.
Session 1 on AMD64 ran on an EPYC 9V45, session 2 on a Xeon 6975P-C, and ARM64 on a
Neoverse-N2. [All medians](summary.json).
