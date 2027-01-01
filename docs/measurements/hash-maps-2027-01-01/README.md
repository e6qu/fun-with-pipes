# Hash maps against sorted maps and four languages

**A hash map counts 100,000 keys in 0.01–0.45 times the time of `map`, except in one
session, where one limit is missed:** with 1,000 different integer keys on an AMD EPYC
9V74 it takes 0.69 times as long, and the limit is 0.60. All other limits are met.

Source `53d8ed16`, [run 53164031619](https://github.com/e6qu/fun-with-pipes/actions/runs/53164031619),
under the [frozen contract](../hash-maps.md): Linux, two sessions on each architecture,
20 rounds. Two identical copies of each program differ by at most 1.2%, so every
comparison with `map` qualifies.

## Against `map`

Time of the hash map divided by the time of `map`, for 100,000 updates. AMD64 session 1
ran on AMD EPYC 9V74, session 2 on Intel Xeon 6975P-C; both ARM64 sessions on Neoverse-N2.

| Keys | Different | Limit | AMD64, 1 | AMD64, 2 | ARM64, 1 and 2 | Limit met |
|---|---:|---:|---:|---:|---:|---|
| I64 | 1,000 | 0.60 | **0.69** | 0.24 | 0.36, 0.36 | **no, in one session** |
| | 20,000 | 0.30 | 0.11 | 0.09 | 0.09, 0.09 | yes |
| | 100,000 | 0.05 | 0.014 | 0.011 | 0.009, 0.009 | yes |
| Text | 1,000 | 0.60 | 0.45 | 0.23 | 0.32, 0.32 | yes |
| | 20,000 | 0.30 | 0.13 | 0.10 | 0.12, 0.12 | yes |
| | 100,000 | 0.05 | 0.016 | 0.012 | 0.010, 0.011 | yes |

The hash map itself takes the same time on both AMD64 processors, 25 and 26 ns for each
update. `map` takes 37 ns on the first and 108 ns on the second.

| Other limits | Limit | Measured |
|---|---:|---:|
| Time for each update, 1,000,000 against 10,000 different keys | 8 | 2.4 on AMD64, 4.1–4.3 on ARM64 |
| Collecting values under one key, 100,000 against 10,000 | 2 | 1.01–1.03 |
| Peak heap with 100,000 keys, against `map` | 3 | 0.88 |

The peak includes the list of input keys, 7.2 MB in both programs. Without it, the hash
map needs 3.6 MB and `map` 5.0 MB.

## Against C, Rust, Swift and Go

Time of fwp divided by the time of the other language's usual hash table, over the four
sessions. The C program has its own table with open addressing. There is no limit.

| Workload | Size | C | Rust | Swift | Go |
|---|---:|---:|---:|---:|---:|
| Count I64 keys | 1,000 | 3.1–3.4 | 1.8–2.4 | 2.1–2.3 | 2.3–3.0 |
| | 20,000 | 0.7–0.9 | 1.7–2.1 | 1.5–1.7 | 1.8–2.0 |
| | 100,000 | 0.4–0.6 | 1.4–1.9 | 0.9–1.1 | 1.4–1.5 |
| Count text keys | 1,000 | 5.0–6.2 | 2.8–3.2 | 1.7–2.2 | 3.2–4.2 |
| | 20,000 | 1.1–1.4 | 1.8–2.1 | 1.2–1.5 | 2.1–2.3 |
| | 100,000 | 0.5–0.7 | 1.0–1.3 | 0.5–0.7 | 1.0–1.1 |
| Add different I64 keys | 10,000 | 0.4–0.6 | 1.4–1.8 | 1.4–1.5 | 1.5–1.6 |
| | 1,000,000 | 1.0–1.3 | 1.3–1.9 | 1.4–1.5 | 1.4–1.7 |
| Collect values under one key | 10,000 | 25–30 | 7.9–9.5 | 3.6–4.8 | 6.2–7.3 |
| | 100,000 | 24–28 | 8.1–9.4 | 3.2–4.2 | 5.2–6.2 |

Only comparisons whose copies differ by at most 2% are in the ranges.

- **C** uses 1.7 times as much memory as fwp with 100,000 different I64 keys, which
  probably explains why it is slower there.
- **Collecting is the largest gap:** 60–84 ns for each value, against 2–3 ns in C. Each
  step finds the key and passes the array through a function.
- **Loops still count** arrays that they only read up and down once. Borrowing them would
  save about 15% of an update, estimated by editing the generated C.

## Programs that do not use the module

The contract asks for the same generated C. **That is not met as written**, because this
work also repairs four causes of slow code in the compiler, and those change other
programs. The module itself adds no code to programs that do not import it.

| Check against main `4411a298` | Result |
|---|---|
| [Running time](https://github.com/e6qu/fun-with-pipes/actions/runs/53164039591) of 22 workloads, 4 sessions | 0.95–1.02 where the copies agree; the callback service takes 1–5% less time |
| Size of the HTTP server's code | 1.8–1.9% smaller; the other two programs change by less than 1% |
| [Compile time](https://github.com/e6qu/fun-with-pipes/actions/runs/53164043368) of four applications | -1.5% to +1.2%, limit +2% |
| Compile time of 12 programs that grow in size | 45 of 48 comparisons pass; 3 on AMD64 are too noisy, with 1–4% less time |
| Importing `hash-map` | adds 10–12 ms to 215–237 ms |

Starting a process is again too noisy to decide (0.99–1.04, limit 1.02).

[All medians, copies, processors and storage](summary.json).
