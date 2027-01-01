# Compile cost of the callback fix and of arrays from written lists

**The first version compiled a program with many uses of one generic function up to four
times as slowly; the second meets every limit.** The four maintained applications may take
2% more time and 5% more memory, under the
[frozen contract](../numerical-methods.md#time-memory-and-compile-cost). Both versions
are compared with main `5ac3b7b5`.

Change in complete emit-C time:

| Program | First: AMD64 | First: ARM64 | Second: AMD64 | Second: ARM64 |
|---|---|---|---|---|
| Word counting | +0.0%, -0.4% | -0.3%, +0.1% | -2.6%, -0.1% | +0.4%, +0.5% |
| Numerical | **+2.5%**, -0.6% | -0.5%, +0.0% | -0.4%, -2.2% | +0.2%, -0.0% |
| Queued callbacks | -0.5%, +0.1% | -0.1%, +0.0% | not qualified, -0.6% | +0.4%, -0.2% |
| HTTP | not qualified, -1.6% | +0.2%, +1.2% | +0.2%, -0.2% | +0.3%, -0.6% |
| Generic function, 128 uses | +1.7%, +1.8% | **+4.4%, +4.0%** | -1.3%, +1.5% | +0.8%, +0.1% |
| Generic function, 512 uses | **+152%, +300%** | **+260%, +259%** | +1.2%, +1.2% | +1.1%, +0.8% |

Each cell has sessions 1 and 2. Bold: above 2%.

- **First:** `8b5fa236`, [run 53063049889](https://github.com/e6qu/fun-with-pipes/actions/runs/53063049889).
  At each call, the compiler searched all pipes whose input type was still unknown, for
  one that could change the effects of the function called.
- **Second:** `936f9dbe`, [run 53066421242](https://github.com/e6qu/fun-with-pipes/actions/runs/53066421242).
  An effect row is marked when a pipe waits on it, and rows joined to it inherit the mark.
  Only calls with a marked row search the pipes.
- **Qualified:** 60 of 64 comparisons of the first version and 61 of the second. The other
  three of the second give 0.5–2.4% less time than main.
- **Generated C** is 174 bytes larger in every program: a setting for derivatives is now
  read once. **Peak memory** grows by at most 0.8%.

Each session has one warmup and eight balanced rounds per compiler, timing fresh
processes that emit C; the C compiler and the program's execution are excluded.
[All medians and processors](summary.json).
