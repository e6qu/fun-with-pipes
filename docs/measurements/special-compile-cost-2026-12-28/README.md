# Compile cost of `special`, `dist` and the standard-input repair

**Programs that import neither module compile without a measurable extra cost.**
All 64 comparisons stay within 2% more time and 5% more memory, but two of them do
not qualify as measurements. Candidate `ac12e04a`, reference main `328eabe6`,
[run 52312072174](https://github.com/e6qu/fun-with-pipes/actions/runs/52312072174),
under the [frozen contract](../science-foundations.md#time-memory-and-compile-cost).

Change in complete emit-C time for the four maintained applications:

| Application | AMD64, session 1 | AMD64, session 2 | ARM64, session 1 | ARM64, session 2 |
|---|---|---|---|---|
| Word counting | 0.0% | +0.1% | 0.0% | +0.1% |
| Numerical | +0.8% | +0.6% | -0.1% | +0.3% |
| Queued callbacks | +1.1% | +0.2% | -0.6% | +0.1% |
| HTTP | -0.2%, not qualified | -0.5% | -0.1% | +0.5% |

- **Not qualified:** identical compiler copies may differ by at most 2%. In AMD64
  session 1 they differed by 2.4% for HTTP and by 2.2% for the synthetic program
  `definitions-256`. Neither was measured again; HTTP qualifies and passes in the
  other three sessions.
- **Generated C** grows by 1,113 bytes in every program. All changed lines belong
  to the repair of standard input in the runtime: none of the 64 programs differs
  in any other line.
- **Peak memory** grows by at most 0.7%.

GitHub's runner for AMD64 session 2 stalled before it had fetched the source. That
session was started again; it had measured nothing.

Differences of up to about 2% show neither a cost nor a gain. Each session has one
warmup and eight balanced rounds per compiler, timing fresh processes that emit C;
the C compiler and the program's execution are excluded. [All medians](summary.json).
