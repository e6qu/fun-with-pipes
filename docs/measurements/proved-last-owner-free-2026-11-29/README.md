# Last-owner final-free comparison: acceptance blocked

The subsequent [source repair and new comparison](../proved-last-owner-repaired-2026-11-29/README.md)
meet the frozen measurement limits. This report preserves the original failed
candidate, samples and acceptance outcome.

Use this record to assess the candidate that skips a second count lookup after
a generated destructor has already proved last ownership. The
[frozen contract](../proved-last-owner-free.md) limits this proof to whole bodies
without child destruction. Generic callers and wrapped recursion remain checked.

**The candidate does not meet the runtime acceptance contract.** One qualified
AMD64 comparison takes 3.16% more time, exceeding the 2% limit. Fourteen other
runtime comparisons fail identical-copy qualification. No input meets the
cross-host, two-session speedup rule. Keep the optimization unmerged until the
qualified regression is explained and repaired; do not rerun unchanged timings.

## Sources, hosts and measured work

Reference compiler/runtime: `b564657c2e1491dc7816099fd8b4e3f2203f09b8` (#283).
Candidate and collector: `5e6b78c7f9878ff453ffdba389e70ca8e2cb9fca`, frozen by
`roadmap/proved-free-measure-2026-11-29`. The proof and limits were frozen first
at `a81d969c`, tag `roadmap/proved-last-owner-free-2026-11-29`.
[Collection 46263464114](https://github.com/e6qu/fun-with-pipes/actions/runs/46263464114)
ran once on each native Ubuntu 24.04 host:

| Architecture | Hardware / kernel | Collection job |
|---|---|---|
| ARM64 | Four Neoverse-N2 CPUs; Linux 7.0.0-1020-azure | `141348100520` |
| AMD64 | Four AMD EPYC 9V74 CPUs; Linux 7.0.0-1020-azure | `141348100306` |

Both use GCC 13.3.0, Rust 1.99.1, GNU11, explicit `armv8-a` / `x86-64`,
`-fno-lto` and `-ffp-contract=off`. Ordinary native programs use O2; observed
count/storage builds use O1 and O2. Exact compilation commands, resource records
and ordinary disassembly are retained. These hosts differ from earlier census
hosts; compare reference and candidate within this experiment.

The service delivers, cancels, expires or rejects 64/4096 messages with
16-integer payloads. Both implementations run the same program, input and batch
count for each comparison. Reference-only pilots select the batch count before
timing. Service timing covers its reported complete service work, with the
process pinned to one available CPU. HTTP runs the same API server with 64/256
validated requests over a persistent local connection; timing covers the request
loop, separately from startup/shutdown. Client/server scheduling remains shared.

Each comparison rotates reference, its identical copy, candidate and its
identical copy through two warmups and sixteen measured rounds, in two sessions
per host. Copy medians must differ by at most 2%, and measured durations must
reach 5 ms. Observer builds establish counts and storage, not ordinary timing.

## Runtime acceptance

| Host | Qualified and within 2% | Qualified regression | Unqualified |
|---|---:|---:|---:|
| ARM64 | 16 service | 0 | 4 HTTP |
| AMD64 | 9 service | 1 service | 6 service, 4 HTTP |

The failing case is **AMD64, session 1, 64 expired messages**, with 4,096 batches:
reference median 193.014297 ms; candidate 199.1055085 ms; ratio **1.031558**.
The reference-copy ratio is 1.006802 and candidate-copy ratio 1.009305, so both
controls qualify. This is a qualified regression, not a noisy result that can
be discarded. Session 2 selects 1,024 batches and fails reference-copy
qualification; it does not overturn session 1.

All sixteen ARM64 service comparisons qualify and take roughly 0.66–1.43% less
time. That alone does not satisfy the frozen speedup rule, which requires at
least 1% less time in both sessions on both hosts. All eight HTTP comparisons
are unqualified. [The reconstructed summary](summary.json) retains every ratio,
copy control, qualification decision and unresolved case.

## Counts, storage, compiler and code costs

All 80 observed cases and four deliberate fault/count controls reconstruct.
Service lookup reductions equal the selected original rechecks exactly at both
optimization levels on both hosts. For 4,096 messages, delivered/cancelled/
expired/error cases save 16,388 / 15,364 / 12,290 / 12,294 logical lookups,
respectively: 1.90% / 1.90% / 1.82% / 2.63% of original lookups. These are helper
entry counts, not fractions of machine instructions or elapsed time.

All other service ownership operations, allocation requests/bytes and managed
live/peak bytes are unchanged. For example, the 4,096-delivery case makes 73,750
requests totaling 2,425,128 bytes, peaks at 1,016,280 managed bytes, and returns
to its initial 320 live bytes in both implementations. HTTP saves 12,096 lookups
over the additional 192 requests: 63 per request. Its allocation slope remains
341 requests and 8,925 requested bytes per request. There is no additional
scheduling-dependent lookup delta in these observations; terminal live storage
returns to baseline. Ordinary process RSS remains diagnostic and does not
replace the four historical memory misses.

All sixteen compiler time/RSS comparisons qualify and meet the 5% limit. C
emission time ratios range from 0.9895 to 1.0041, and peak RSS ratios from
0.9995 to 1.0012. Compiler measurements use the same two-session, four-way
copy design with the frozen 5% copy bound. Native C compilation is recorded
separately, not included in these C-emission time ratios.

| Native text bytes | Reference | Candidate | Difference |
|---|---:|---:|---:|
| ARM64 service | 92,867 | 92,851 | −16 |
| AMD64 service | 99,852 | 99,820 | −32 |
| ARM64 HTTP | 1,375,194 | 1,379,058 | +3,864 (0.28%) |
| AMD64 HTTP | 1,486,923 | 1,486,643 | −280 |

Every text comparison stays within the larger of 1% or 256 bytes. Generated
destructor stack frames are unchanged, with no unmatched emitted frame names.
These costs and exact count savings do not excuse the runtime regression.

The saved AMD64 service disassembly confirms that the intended work disappears:
`List[I64]` destruction calls the entry lookup at `0x87af` in both binaries.
Its last-owner path calls the checked free at `0x87df` in the reference and
directly calls `fwp_mem_free` there in the candidate. The reference checked free
performs its second lookup at `0x6757`; the candidate bypasses it. Array
destruction likewise transfers directly to physical free. Function placement
also changes (the folded immediate-tuple destructor moves from `0x8db0` to
`0x9010`). These observations confirm removal of work but do not establish the
cause of the measured slowdown; attributing it to code placement would require
additional evidence.

## Reconstruction and failed infrastructure checks

The original collection completed on both hosts, then its audit failed because
it required a named checked-free symbol that GCC may inline or fold. The reader
now checks target disassembly and generated destructor symbols, while preserving
binary hashes, exact generated-source checks and all frozen numerical limits.

Export `46287404903` reconstructed ARM64 native evidence but exceeded the fixed
96 MiB text limit. The repaired exporter stores identical emitted C once by
hash, preserving every original path/hash mapping; repeated HTTP responses are
also retained losslessly. No limit or measurement was changed.

[Export 46288113799](https://github.com/e6qu/fun-with-pipes/actions/runs/46288113799),
job `141425290109`, passes at `f8cc8d108e2f832b08c75db0a11c9ad22ee07824`.
It verifies original artifact size/SHA-256/CRC, native ELF identity, exact source,
outputs, counts, timing and compiler records on GitHub, then reconstructs both
filtered views. Retained text totals 91,552,337 bytes on ARM64 and 99,661,537 on
AMD64, each below 100,663,296 bytes. The export preserves the qualified failure;
its success means reconstruction succeeded, not that acceptance passed.

Artifact `15321590441` is 21,024,381 bytes, SHA-256
`0668c49ee3670abf4abc720f9908e3e697d0264180411e7aef41140b05b8f28c`.
A serial local guard check verified its size/hash/outer CRC before retaining
these files. Full reconstruction runs on GitHub:

```sh
python3 scripts/read-proved-last-owner-free.py \
  --input docs/measurements/proved-last-owner-free-2026-11-29 \
  --source 5e6b78c7f9878ff453ffdba389e70ca8e2cb9fca
```

The retained reader checks the original source hashes and outputs from packed
text. Native binary identity is explicitly an export-runner receipt; omitted
executables are not reconstructed locally. The next investigation must explain
the qualified AMD64 expiration regression using the saved samples and ordinary
code before selecting a measured source repair. CI correctness and delivery
gates remain separate from this failed performance acceptance.
