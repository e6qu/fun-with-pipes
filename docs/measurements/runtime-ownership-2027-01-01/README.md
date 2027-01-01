# Cheaper reference counts, and six workloads against four languages

**Programs that allocate and share values take 3–31% less time, except that one limit is
missed:** a parser with 1,000,000 numbers takes 0.90–0.91 times as long on AMD64, and the
limit is 0.87. Every other limit is met or could not be decided because of noise.

Source `0365f370` is compared with main `881b359a` in
[run 53113471022](https://github.com/e6qu/fun-with-pipes/actions/runs/53113471022), under
the [frozen contract](../runtime-ownership.md).

## What changed

- **Counts:** one table holds a byte for every 16 bytes of heap. The address of a count is
  calculated, without reading the record of its chunk.
- **JSON reader:** a smaller temporary tree, in fewer blocks.
- **Allocator:** one copy with GCC, instead of a copy at many calls.

## Time, after divided by before

| Program | Size | Limit | AMD64 | ARM64 | Limit met |
|---|---:|---:|---:|---:|---|
| Tree | 1,000 | 0.87 | 0.76–0.83 | 0.74 | yes |
| | 100,000 | 0.87 | 0.76–0.86 | 0.82 * | yes |
| | 1,000,000 | 1.02 | 0.82–0.86 | 0.77–0.78 | yes |
| Parser | 1,000 | 0.87 | 0.83–0.85 | 0.76 | yes |
| | 1,000,000 | 0.87 | **0.90–0.91** | 0.83 | **no, on AMD64** |
| JSON | 1,000 | 0.95 | 0.72–0.73 | 0.69–0.70 | yes |
| | 100,000 | 0.95 | 0.70–0.71 | 0.69 | yes |
| Word counting | 1,000 | 0.96 | 0.92–0.96 | 0.91 | yes |
| | 1,000,000 | 1.02 | 0.95–0.97 | 0.93 | yes |
| Text | 1,000 | 1.02 | 0.86–0.92 | 0.93 | yes |
| | 1,000,000 | 1.02 | 0.90–0.93 | 0.94–0.95 | yes |
| Callback service, four outcomes | 64 | 1.02 | 0.73–0.77 | 0.78–0.85 | yes |
| | 4,096 | 0.92 | 0.76–0.79 | 0.80–0.86 | yes |
| HTTP, requests | 64 | 1.02 | not qualified | 0.99 * | open on AMD64 |
| | 256 | 1.02 | 0.98 * | 0.95–0.98 | yes |
| Starting a process | 1 | 1.02 | not qualified | not qualified | open |

A range covers two sessions. \* One session only. A comparison qualifies if two identical
copies of each version differ by at most 2%; 76 of 88 do. None was measured again. The
sessions that do not qualify give 0.95–0.96 for HTTP with 64 requests on AMD64, and
1.01–1.04 for starting a process: that limit may be missed.

## Which change saves the time

Time relative to before, with each change alone
([run 53113466701](https://github.com/e6qu/fun-with-pipes/actions/runs/53113466701)):

| Program | Machine | JSON reader only | Counts and allocator only | All |
|---|---|---:|---:|---:|
| JSON, 1,000 | AMD64 | 0.79 | **1.44** | 0.71 |
| | ARM64 | 0.78 | **1.49** | 0.69 |
| JSON, 100,000 | AMD64 | 0.75 | **1.08** | 0.70 |
| | ARM64 | 0.74 | **1.08** | 0.68 |
| Parser, 1,000 | AMD64 | 1.02 | 0.82 | 0.82 |
| | ARM64 | 1.00 | 0.78 | 0.76 |
| Tree, 1,000 | AMD64 | 0.99 | 0.77 | 0.77 |
| | ARM64 | 1.00 | 0.73 | 0.74 |

**The counts alone made JSON slower.** The JSON reader built its tree in blocks of 4 KiB
and freed them together. Each chunk's counts used to be a separate allocation above those
blocks, which kept the C library from giving them back to the system. Without it, 300
documents caused 78,601 `madvise` calls instead of one, and each document had to get the
same pages again. The new reader causes one call.

## Memory and code

| Quantity | Result |
|---|---|
| Largest number of live heap bytes | The same in every workload |
| Peak resident memory, JSON with 100,000 values | 126 instead of 220 MB |
| Peak resident memory, other large workloads | 1.01–1.03 times before; the limit is 1.05 |
| Small programs, below 9 MB | At most 0.3 MB more; the limit is 1 MiB |
| Code, `runtime` program | 0.991 times before on AMD64, 1.008 on ARM64 |
| Code, HTTP | 0.998 and 1.007 |
| Code, service | 0.929 and 0.947 |
| Compiler time and memory | [Unchanged](../runtime-compile-cost-2027-01-01/README.md) |

## Against C, Rust, Swift and Go

fwp's time divided by the peer's; above 1 fwp is slower. Source `0365f370`,
[run 53113485231](https://github.com/e6qu/fun-with-pipes/actions/runs/53113485231).

| Workload | Size | Machine | C | Rust | Swift | Go |
|---|---:|---|---:|---:|---:|---:|
| Tree | 1,000 | AMD64 | 7.59–9.25 | 6.66–8.00 | 0.97–1.16 | 5.16–5.71 |
| | | ARM64 | 9.18 | 7.73 | 1.08–1.10 | 6.70–6.76 |
| | 100,000 | AMD64 | 7.92–8.29 | not qualified | 1.48–1.55 | 7.38–12.40 |
| | | ARM64 | 5.94–9.43 | not qualified | 1.32 * | 9.66–14.91 |
| | 1,000,000 | AMD64 | 4.02 * | 3.85 * | 1.04 * | 4.99 * |
| | | ARM64 | 3.53 * | not qualified | 1.03–1.07 | 4.61–6.01 |
| Text | 1,000 | AMD64 | 2.18–2.56 | 5.52–6.21 | 1.61–1.72 | 5.63–7.49 |
| | | ARM64 | 2.69–2.72 | 7.45–7.46 | 1.76 | 7.35–7.44 |
| | 1,000,000 | AMD64 | 2.46–2.66 | 6.14–6.24 | 1.73–1.74 | 3.31 * |
| | | ARM64 | 2.77–2.80 | 7.07–7.11 | 1.65–1.67 | 5.68–5.91 |
| JSON | 1,000 | AMD64 | 2.09–2.37 | 3.00–3.34 | 0.95–1.00 | 1.42–1.74 |
| | | ARM64 | 2.21 | 2.83 | 0.91–0.92 | 1.18 |
| | 100,000 | AMD64 | 1.50–1.74 | 1.63–1.91 | 1.10–1.11 | 1.12–1.29 |
| | | ARM64 | 1.67–1.74 | 1.64–1.76 | 0.95–0.96 | 1.19–1.20 |
| Parser | 1,000 | AMD64 | 2.63–2.92 | 2.08–2.27 | 0.21–0.24 | 1.57–1.73 |
| | | ARM64 | 2.24 | 2.00 | 0.21 | 1.26–1.28 |
| | 1,000,000 | AMD64 | 1.89–2.07 | 1.68 | 0.26 | 1.10–1.32 |
| | | ARM64 | 2.04–2.06 | 1.81–1.82 | 0.24–0.25 | 1.30–1.33 |
| Word counting | 1,000 | AMD64 | 2.36–2.40 | 2.46 * | 0.36 | 1.57–1.62 |
| | | ARM64 | 2.72 | 1.88 | 0.28 | 1.36 |
| | 1,000,000 | AMD64 | 4.40–4.49 | 3.39 * | 0.30–0.31 | 2.30–2.31 |
| | | ARM64 | 4.92–4.99 | 2.52–2.53 | 0.23 | 1.80 |
| Starting a process | 1 | AMD64 | not qualified | 1.11 * | 0.33 * | 0.65 * |
| | | ARM64 | 1.42 * | not qualified | 0.34 * | 0.67 * |

Sizes are keys, lines, records, numbers and words. Reasons for the largest differences:

- **Trees:** fwp's trees are immutable, and the peers change one tree in place. For 1,000
  keys fwp requests 396 KB in total and C 24 KB. A key takes 96 bytes instead of 24.
- **Text:** each line is formatted into its own string before lines are joined. The peers
  write into one buffer.
- **Word counting:** fwp's map is sorted and compares strings; the peers use hash tables.
  Milestone 13 adds hash maps.

### The seven programs of `bench/`

Whole processes, [run 53113488865](https://github.com/e6qu/fun-with-pipes/actions/runs/53113488865):

| Program | Machine | C | Rust | Swift | Go |
|---|---|---:|---:|---:|---:|
| `fib` | AMD64 | 0.24 * | 0.26 * | 0.24 * | 0.24 * |
| | ARM64 | 0.17–0.21 | 0.23–0.25 | 0.19–0.22 | 0.16–0.17 |
| `loop` | AMD64 | 0.98–1.11 | 1.36–1.41 | 1.13–1.19 | 0.72–0.78 |
| | ARM64 | 0.74–0.98 | 1.15–1.22 | 0.95–1.36 | 0.60–0.75 |
| `map` | AMD64 | 0.92–0.94 | 1.01–1.02 | 0.96 | 0.89–0.91 |
| | ARM64 | 0.92–1.06 | 1.00–1.18 | 0.90–1.62 | 0.87–1.01 |
| `pipeline` | AMD64 | 0.57 * | not qualified | 0.06–0.10 | 0.31 * |
| | ARM64 | 0.48–0.53 | 0.56–0.62 | 0.08–0.11 | 0.33 |
| `range-set` | AMD64 | 1.22–1.25 | 1.20–1.23 | 1.00–1.03 | 1.08 |
| | ARM64 | 1.04–1.05 | 1.03–1.04 | 0.84–0.88 | 0.94–0.96 |
| `strings` | AMD64 | not qualified | not qualified | not qualified | not qualified |
| | ARM64 | 0.02–0.03 | 0.03 | 0.02 * | 0.07–0.09 |
| `text-length` | AMD64 | 1.41 * | 0.74 * | 0.62 * | 0.43 * |
| | ARM64 | 0.96–1.20 | 0.66–0.68 | 0.47–0.53 | 0.23–0.25 |

Low ratios do not mean that fwp runs the same work faster: its programs for `pipeline` and
`strings` request no heap storage at all, and compilers transform the calls of `fib` differently.

## Correctness

- The corpus of example programs runs with a check that every lookup of a count uses the
  address where a value starts. A control shows that the check finds wrong addresses.
- Versions with a missing release or a count that is not cleared are detected.
- 4,522 generated JSON documents, many of them damaged, give the same results and error
  messages in both versions and in the interpreter, and leave no live bytes.

## Method

GitHub runners with Ubuntu 24.04, GCC 13.3.0 with `-O2 -ffp-contract=off`, two warmups,
16 balanced rounds (20 against other languages) and two identical copies of each program.
Peak memory is the median of three separate runs. [All medians, copies, processors and
storage](summary.json), also of the first version and of the comparison before the change;
`scripts/compare-runtime-versions.py` and `scripts/measure-science-peers.py` repeat them.
