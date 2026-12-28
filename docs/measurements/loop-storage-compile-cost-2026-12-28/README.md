# Compile cost of keeping loop values out of the heap

**The final compiler meets the limits: at most 2% more time and 5% more memory.**
The first version missed the time limit for the HTTP application and was repaired.
Reference main `bcce8c2e`, under the
[frozen contract](../science-foundations.md#time-memory-and-compile-cost).

Change in complete emit-C time. Bold values exceed the limit.

First version, `a838a3fe`, [run 52245420251](https://github.com/e6qu/fun-with-pipes/actions/runs/52245420251):

| Application | AMD64, session 1 | AMD64, session 2 | ARM64, session 1 | ARM64, session 2 |
|---|---|---|---|---|
| Word counting | 0.0% | -0.5% | +0.3% | +0.8% |
| Numerical | +1.8% | +0.5% | +0.9% | +1.0% |
| Queued callbacks | -0.8% | -0.2% | +0.2% | +0.6% |
| HTTP | +0.4% | **+2.5%** | **+2.3%** | **+2.5%** |

Final version, `8ed7431c`, [run 52246835214](https://github.com/e6qu/fun-with-pipes/actions/runs/52246835214):

| Application | AMD64, session 1 | AMD64, session 2 | ARM64, session 1 | ARM64, session 2 |
|---|---|---|---|---|
| Word counting | +0.9% | -1.1% | +0.2% | +0.6% |
| Numerical | +0.8% | -0.6% | +0.2% | -0.7% |
| Queued callbacks | +0.7% | -0.3% | +0.3% | 0.0% |
| HTTP | +1.2% | +0.7% | +1.1% | -0.2% |

- The first version copied function bodies, or looked up the types of their
  locals, before knowing whether a loop or nested record could change. The final
  version makes a read-only check first. Both print the same C for the six programs compared byte by byte.
- Besides HTTP, the first version missed the limit in one of 48 comparisons of
  synthetic growing programs (`generic-32`, +3.1%), and one did not qualify
  because identical compiler copies differed by 4.9% (`nesting-128`).
- All 64 comparisons of the final version, synthetic programs included, pass and
  qualify. Peak memory grows by at most 0.9%.
- Generated C grows by 900 bytes in every program: runtime functions that return
  an `Option` without a heap record. None of these programs has other changes in
  size.

Identical copies of one compiler differ by up to about 2% here, so differences of
this size show neither a cost nor a gain. Each session has one warmup and eight
balanced rounds per compiler, timing fresh processes that emit C; the C compiler
and the program's execution are excluded. [All medians](summary.json).
