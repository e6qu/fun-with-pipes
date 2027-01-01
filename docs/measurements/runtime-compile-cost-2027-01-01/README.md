# Compile cost of cheaper reference counts

**The compiler takes the same time and memory as before.** The four maintained
applications may take 2% more of each, under the
[frozen contract](../runtime-ownership.md#limits). Source `0365f370` is compared with
main `881b359a` in [run 53113478216](https://github.com/e6qu/fun-with-pipes/actions/runs/53113478216).

Change in complete emit-C time, for sessions 1 and 2:

| Program | AMD64 | ARM64 |
|---|---|---|
| Word counting | -1.2%, -0.4% | -0.1%, +0.6% |
| Numerical | -0.0%, -0.1% | +0.0%, +0.2% |
| Queued callbacks | -0.8%, -0.8% | +0.4%, +0.3% |
| HTTP | -0.2%, +0.6% | +0.3%, +0.2% |

- **All 64 comparisons qualify and pass:** these four programs and twelve that grow in
  size, in two sessions on two architectures.
- **Generated C** is 1,471 bytes larger in every program, mostly the new JSON reader.
- **The first version**, `0f766833`, took at most 1.2% longer for the four applications
  ([run 53106487928](https://github.com/e6qu/fun-with-pipes/actions/runs/53106487928)).

Each session has one warmup and eight balanced rounds per compiler, timing fresh
processes that emit C; the C compiler and the program's execution are excluded.
[All medians and processors of both runs](summary.json).
