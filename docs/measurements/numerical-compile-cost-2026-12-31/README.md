# Compile cost of `interpolate`, `integrate` and the compiler change for loops

**The first version missed the limit; the second compiles faster than main.** Programs
that import none of the modules may take 2% more time and 5% more memory, under the
[frozen contract](../numerical-methods.md#time-memory-and-compile-cost). Both versions
are compared with main `7c71a737`.

Change in complete emit-C time:

| Application | First: AMD64 | First: ARM64 | Second: AMD64 | Second: ARM64 |
|---|---|---|---|---|
| Word counting | -1.7%, -1.7% | +0.2%, -0.3% | +0.4%, +0.7% | -0.0%, -0.1% |
| Numerical | **+2.3%, +3.2%** | +1.7%, **+2.2%** | -15.7%, -17.9% | -17.6%, -17.8% |
| Queued callbacks | +0.2%, -0.9% | +0.2%, -0.1% | +0.2%, -0.3% | -0.1%, -0.2% |
| HTTP | not qualified, **+5.3%** | **+5.0%, +6.4%** | -22.5%, -23.3% | -23.9%, -23.7% |

Each cell has sessions 1 and 2. Bold: above the limit.

- **First:** `a878c1a4`, [run 52984619537](https://github.com/e6qu/fun-with-pipes/actions/runs/52984619537).
  Loops may now carry captured functions in their state. That needs to know whether the
  program uses sockets, and the answer came from a search through the type of every
  variable, repeated for every program.
- **Second:** `c29265c5`, [run 52997661485](https://github.com/e6qu/fun-with-pipes/actions/runs/52997661485).
  The search runs only when a loop captures something that needs the answer. It also
  remembers the types already searched. Three older parts of the compiler run the same
  search, which is why the result is faster than main.
- **Qualified:** all 64 comparisons of the second version, and 60 of the first. One
  synthetic program of the second, `definitions-16`, takes 2.4% longer in one of four
  sessions; the contract's limit names the four applications only.
- **Generated C** has the same size in every program. **Peak memory** changes by at most
  0.3% in the second version.

Each session has one warmup and eight balanced rounds per compiler, timing fresh
processes that emit C; the C compiler and the program's execution are excluded.
[All medians and processors](summary.json).
