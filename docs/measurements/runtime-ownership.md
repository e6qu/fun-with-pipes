# Runtime ownership cost: frozen contract

Milestone 12 makes programs that allocate, share and release values faster. This
contract was written on 2027-01-01, before any change to the compiler or runtime. A
limit that is missed stays recorded as missed; it is not relaxed after seeing results.

## Words used here

- A **count** is the number of owners of a stored value. The last owner releases it.
- A **chunk** is 64 KiB of fwp's heap, divided into slots of one size.
- A **chunk record** describes a chunk: its slot size, kind and, today, the address of
  its counts.

## Wider comparison with other languages

| Set | Programs | Time compared |
|---|---|---|
| `programs` | The seven programs of [`bench/`](../../bench), now also in Go | Whole process |
| `runtime` | Six workloads in [`runtime_peer.fwp`](../../tests/fixtures/runtime_peer.fwp) and the same in C, Rust, Swift and Go | The work itself, or the whole process for `start` |

| Workload | One repeat |
|---|---|
| `tree` | Insert scattered keys into a search tree, add 1 to every key, read them in order, release the tree |
| `text` | Join numbered lines into one text |
| `json` | Read a document into a tree, count its values, write the tree as text |
| `parse` | Read a formula into a tree, evaluate it, release it |
| `words` | Count words without regard to case, sort by frequency, take five |
| `start` | Nothing: starting and ending a process |

All five languages must print the same checksum. Each uses its usual data structures:
the peers change trees in place and count words in hash tables, while fwp's values are
immutable and its maps are sorted. The JSON peers accept only strings without escapes;
fwp's library accepts all JSON. `scripts/measure-science-peers.py` runs both sets with
two identical copies of each program, 20 rounds and two sessions on each architecture.

## The change: counts at a fixed place

Today, finding a count reads the chunk's record, checks its kind, multiplies by a stored
reciprocal to get the slot's number, and reads the address of the chunk's counts.

```text
today      value → chunk record → kind, reciprocal, address of counts → count
proposed   value → (value − heap start) / 16 → count
```

One table holds one byte for every 16 bytes of heap. Slots start at multiples of 16
bytes, so every slot has its own byte. No chunk record is read. The size class of a small
request, up to 256 bytes, is calculated instead of read from a table.

| Rejected candidate | Reason |
|---|---|
| Omitting count work for values proved uncounted | Needs new proofs for each pattern. The [caller census](lookup-callers-2026-11-30/README.md) finds most work in release and duplication of values that do have counts. |
| Cheaper cleanup registration | 9–18% of samples in the service, but few in trees, JSON and word counting |
| Derivative-carrying numbers without boxes | Helps numerical programs only; it stays a candidate for later |
| Integer instead of floating-point totals of allocated bytes | At most 1% in a trial |

**Evidence.** Finding counts takes 16.5–18.6% of the service's samples on ARM64 and
23.7–25.4% on AMD64 ([profiles](service-cpu-current-2026-11-29/README.md)). A trial
edited the C that the compiler generated for the `runtime` programs, on one Apple ARM64
computer, with the best of seven runs: `tree` took 18–25% less time, `parse` 22–24%,
`json` 9–10%, `words` 8% and `text` 10%. The limits below were set after seeing that
trial, and are lower because other processors can differ.

## Limits

"Before" is main at `881b359a`. Both versions compile the same programs with the same
GCC and flags, and run alternately with identical copies. A comparison qualifies if the
copies of each version differ by at most 2%.

| Program | Limit on time, against before |
|---|---|
| `tree` with 1,000 and 100,000 keys | At most 0.87 |
| `parse` with 1,000 and 1,000,000 numbers | At most 0.87 |
| `json`, both sizes | At most 0.95 |
| `words` with 1,000 words | At most 0.96 |
| Callback service, 4,096 messages, each of its four outcomes | At most 0.92 |
| Every other workload of `runtime`; the service with 64 messages; HTTP with 64 and 256 requests | At most 1.02 |

| Other quantity | Limit |
|---|---|
| Largest number of live heap bytes | Unchanged |
| Peak resident memory | At most 1.05 times before, or 1 MiB more |
| Code size of each program | At most 1.01 times before |
| Time and memory of the compiler | At most 1.02 times before for the four applications |

The table adds at most 1/16 of the used heap. The counts it replaces take between 1/16
and 1/16,384.

## Correctness

- A lookup must never use an address inside a value. A test build checks that every
  address passed to a lookup is the start of a slot or of a large value, and runs the
  complete corpus of example programs.
- A reused slot starts with no count. Counts above 254 keep their separate exact storage.
- Values owned by the runtime, unique storage and addresses outside the heap have none.
- Library shutdown returns the table to the system. Failed reservations and commits stop
  the program with the same message as today.
- Programs with fixed memory (`--heap`) reserve the table with their other memory.
- Deliberately wrong versions, with a missing release or a count that is not cleared,
  must be detected.
- WebAssembly keeps its own counts and must not change.
- All nine production jobs and the documentation audit pass for the final commit.
