# Compile cost of library modules read on import

**Programs that do not import `prng` compile to the same C, with no measurable
extra time or memory.** The measured commit still called the
module `rng`. Candidate `7229abe3`, reference main `875585be`,
[run 52176866359](https://github.com/e6qu/fun-with-pipes/actions/runs/52176866359),
under the [frozen contract](../science-foundations.md#time-memory-and-compile-cost).

Change in complete emit-C time for the four maintained applications:

| Application | AMD64, session 1 | AMD64, session 2 | ARM64, session 1 | ARM64, session 2 |
|---|---|---|---|---|
| Word counting | -0.2% | -1.0% | +0.6% | +0.4% |
| Numerical | +0.1% | +0.1% | +0.4% | +0.2% |
| Queued callbacks | -1.0% | -0.3% | +0.1% | -0.4% |
| HTTP | +0.3% | +1.2% | -0.8% | +0.1% |

- The limit is +2%. All sixteen application comparisons pass and qualify.
- Generated C is byte-identical in all 64 comparisons, including twelve synthetic
  growing programs per session.
- Peak memory grows by at most 0.3% in any comparison; the limit is 5%.
- One of the 48 synthetic comparisons, `generic-8` in AMD64 session 1, does not
  qualify: its identical compiler copies differ by 2.3%. It stays recorded as
  unqualified.

Identical copies of one compiler differ by up to about 2% here, so differences of
this size show neither a cost nor a gain. Each session has one warmup and eight
balanced rounds per compiler, timing fresh processes that emit C; the C compiler
and the program's execution are excluded. [All medians](summary.json).
