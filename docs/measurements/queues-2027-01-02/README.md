# Deque and priority queue against lists, sorted sets and four languages

**All limits for the two modules are met.** With 1,000 numbers held, taking one and adding
one takes 0.003 times as long as with a list, and 0.01 times as long as with a sorted
`set`. A step requests no memory. C is still 10–17 times faster for the simple queue.

Source `33e30feb`, [run 53232396067](https://github.com/e6qu/fun-with-pipes/actions/runs/53232396067),
under the [frozen contract](../queues.md): Linux, two sessions on each architecture, 20
rounds, I64 numbers. AMD64 session 1 ran on AMD EPYC 9V74, session 2 on Intel Xeon
6975P-C; both ARM64 sessions on Neoverse-N2.

## Limits

| Quantity | Limit | AMD64, 1 and 2 | ARM64, 1 and 2 |
|---|---:|---:|---:|
| Queue step, 10 held, against a list | 0.50 | 0.44, 0.36 | 0.41, 0.41 |
| The same, 1,000 held | 0.01 | 0.003, 0.003 | 0.003, 0.003 |
| Queue step, 1,000,000 against 1,000 held | 3 | 0.98, 0.96 | 0.98, 0.97 |
| Both ends in turn, 1,000,000 against 10,000 | 3 | 1.04, 1.10 | 1.03, 1.02 |
| Priority queue step, 1,000 held, against a sorted `set` | 0.03 | 0.011, 0.012 | 0.010, 0.010 |
| The same, 1,000,000 against 1,000 held | 8 | 2.4, 2.4 | 3.6, 2.7 |

| Memory | Limit | Measured |
|---|---:|---:|
| Bytes requested for each step, both modules | 0 | 0 |
| Peak for each of 1,000,000 added numbers, deque | 32 | 19 |
| The same, priority queue | 64 | 31 |

`tests/queues.rs` checks both memory limits: 10,000 and 30,000 steps request the same
number of bytes.

## Against C, Rust, Swift and Go

Nanoseconds for each step or element, over the four sessions:

| Workload | Size | fwp | C | Rust | Swift | Go |
|---|---:|---:|---:|---:|---:|---:|
| Queue | 10 | 35–45 | 2.1–3.6 | 1.4–2.0 | 3.3–3.9 | 1.9–3.8 |
| | 1,000 | 29–37 | 1.9–3.6 | 1.4–1.9 | 2.3–3.8 | 1.6–3.7 |
| | 1,000,000 | 28–36 | 2.0–3.7 | 1.4–1.9 | 2.3–3.8 | 1.8–3.8 |
| Both ends | 10,000 | 27–34 | 2.4–3.2 | 1.6–1.8 | 8.3–14 | 5.3–6.7 |
| | 1,000,000 | 30–35 | 3.0–3.8 | 2.0–2.3 | 8.3–14 | 5.2–6.0 |
| Priority queue | 1,000 | 111–116 | 40–56 | 37–45 | 36–62 | 121–141 |
| | 1,000,000 | 267–420 | 139–183 | 155–291 | 158–542 | 323–528 |

- **The simple queue** is the largest gap. C, Rust and Go use one ring buffer, which needs
  an index and a comparison for each step. fwp uses two arrays, and checks for each change
  whether something else holds them.
- **The priority queue** takes 1.7–2.9 times as long as in C, and less time than in Go.
- In the peer program, the peak for the priority queue also holds the list of input pairs.

## Programs that use neither module

Against main `5489b18a`:

| Check | Result |
|---|---|
| [Running time](https://github.com/e6qu/fun-with-pipes/actions/runs/53232407026) of 22 workloads, 4 sessions | 0.99–1.01 where the copies agree, except the HTTP server in one AMD64 session: 1.025 with 64 connections |
| Code size of the three programs | the same |
| Importing `deque` or `priority-queue` | adds 5–8 ms to 214–241 ms |

The C code generated for the HTTP server is the same as before, except for the new runtime
function `array.truncate`, which it does not call. Its 2.5% are therefore noise, but they
are above the limit of 2%.

**Compile time** of four applications and 12 programs that grow in size, limit +2%:

| Source | HTTP server | All comparisons |
|---|---:|---|
| [`33e30feb`](https://github.com/e6qu/fun-with-pipes/actions/runs/53232410032) | **+10 to +12%** | the HTTP server fails in all 4 sessions |
| [`5573e5c1`](https://github.com/e6qu/fun-with-pipes/actions/runs/53238486067) | 0 to +2.0% | 58 of 64 pass; 6 on AMD64 are too noisy to decide |

The first version searched the whole program again for each type. The repair gives the same
C code for the queue programs, so their times above still apply.

[All medians, copies, processors and storage](summary.json).
