# Compile cost of reference counts in one table

**The compiler takes the same time and memory as before.** The four maintained
applications may take 2% more of each, under the
[frozen contract](../runtime-ownership.md#limits). Source `0f766833` is compared with
main `881b359a` in [run 53106487928](https://github.com/e6qu/fun-with-pipes/actions/runs/53106487928).

Change in complete emit-C time, for sessions 1 and 2:

| Program | AMD64 | ARM64 |
|---|---|---|
| Word counting | +0.2%, +1.2% | -0.3%, +0.1% |
| Numerical | +0.7%, -0.3% | +0.0%, +0.1% |
| Queued callbacks | +0.4%, +0.8% | -0.4%, -0.4% |
| HTTP | +0.0%, +0.5% | +0.3%, -0.7% |

- **All 64 comparisons qualify:** these four programs and twelve that grow in size, in two
  sessions on two architectures. The largest increase among the twelve is 1.4%.
- **Peak memory** changes by at most 0.3%.
- **Generated C** is 345 bytes smaller in every program.

Each session has one warmup and eight balanced rounds per compiler, timing fresh
processes that emit C; the C compiler and the program's execution are excluded.
[All medians and processors](summary.json).
