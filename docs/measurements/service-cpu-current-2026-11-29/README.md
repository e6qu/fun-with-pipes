# Current service CPU costs after the ownership improvements

**Reference-count operations remain the largest identified category. Locating
the count is the largest named leaf: 16.5–18.6% on ARM64 and 23.7–25.4% on
AMD64.** All 64 correctness cases and 32 profiles reconstruct. These samples
select the [next count-lookup investigation](../reference-count-lookups.md);
they do not establish a speedup or authorize removing ownership checks.

The [frozen protocol](../current-service-cpu-costs.md) measures the implementation
after #276 and #279. Each service call constructs 4,096 messages with 16-integer
payloads, dispatches or cancels them, observes receiver expiration or a handled
error, checks received values and releases its owned data. The smaller
64-message cases are correctness controls. C, Rust and Swift perform the same
checked service outcomes with their own representations, allocation and
synchronization. Each peer/case chooses its own batch length; these samples
cannot produce peer elapsed-time ratios.

## Where fwp executes

An ownership sample names a recognized count or weak-reference operation in its
stack. A leaf sample identifies the innermost decoded frame. `fwp_rc_slot` finds
an allocation's count in heap metadata; it does not itself increment or decrement
that count. Cleanup push/pop links and unlinks callbacks that release live values
on failure. The leaf columns and ancestor-based ownership category use different
rules and must not be added into promised savings.

| Outcome | ARM64 ownership | AMD64 ownership | ARM64 count-lookup leaf | AMD64 count-lookup leaf | ARM64 cleanup leaf | AMD64 cleanup leaf |
|---|---:|---:|---:|---:|---:|---:|
| Delivered | 48.10% | 53.08% | 18.01% | 25.38% | 17.71% | 9.92% |
| Cancelled | 43.94% | 51.02% | 16.53% | 24.93% | 16.91% | 11.66% |
| Expired | 51.23% | 55.74% | 18.63% | 24.20% | 15.20% | 8.78% |
| Handled error | 46.17% | 50.03% | 16.54% | 23.67% | 17.01% | 10.69% |

The exact generated C is identical between hosts and retained in the archive.
Its typed destructors first call `fwp_rc_release_last`, then call
`fwp_rc_free_obj` or `fwp_rc_free_arr` after child cleanup. Those free helpers call
`fwp_rc_last`, which locates the count again. This is a concrete source-level
lead, not proof that all lookup samples come from repeated work. Necessary
sharing, weak references, fresh allocations and reuse tests also locate counts.
Inlining can remove or combine some source operations. Count executed paths and
inspect native code before choosing an optimization.

## Unknown work and all peers

The following table includes all four outcomes. “Unknown leaf” includes samples
without a decoded frame. A recognized ancestor can still classify an operation
when its leaf is unnamed; allocation/release and unknown-leaf percentages are
therefore not disjoint. The complete operation, phase and leaf distributions
are in the [ARM64](aarch64-summary.json) and [AMD64](x86_64-summary.json) summaries.

| Peer / outcome | ARM64 samples | AMD64 samples | ARM64 unknown leaf | AMD64 unknown leaf |
|---|---:|---:|---:|---:|
| fwp / delivered | 1,316 | 1,462 | 0.15% | 0.41% |
| fwp / cancelled | 1,295 | 1,372 | 0.23% | 0.44% |
| fwp / expired | 3,855 | 1,037 | 0.13% | 0.39% |
| fwp / handled error | 2,939 | 3,282 | 0.61% | 0.55% |
| C / delivered | 880 | 935 | 47.50% | 49.95% |
| C / cancelled | 804 | 854 | 46.02% | 49.30% |
| C / expired | 594 | 623 | 65.15% | 70.14% |
| C / handled error | 2,933 | 739 | 53.32% | 55.07% |
| Rust / delivered | 921 | 1,068 | 47.12% | 50.19% |
| Rust / cancelled | 942 | 967 | 42.36% | 46.43% |
| Rust / expired | 587 | 591 | 61.67% | 61.76% |
| Rust / handled error | 2,956 | 778 | 45.03% | 47.81% |
| Swift / delivered | 1,097 | 935 | 11.76% | 14.01% |
| Swift / cancelled | 1,073 | 874 | 12.30% | 13.39% |
| Swift / expired | 3,022 | 713 | 16.78% | 20.06% |
| Swift / handled error | 3,393 | 2,720 | 12.61% | 16.91% |

Almost every fwp stack has an unnamed ancestor, despite its low unknown-leaf
share. The reader reports unknown ancestors separately from unknown leaves and
missing stacks. No fwp sample lacks a frame. Missing stacks remain in C's ARM64
delivery (two) and expiration (one), Rust's ARM64 handled error (two), and
Swift's AMD64 handled error (two). Inlining erased fwp's construction/dispatch/
drain boundaries: 99.73–100% remains classified as remaining service work.
The limited allocation symbol list cannot establish that allocation is cheap.

The [earlier ordinary comparison](../resource-value-costs-2026-11-27/README.md#contemporary-peer-comparison)
reports 13.26–15.73 times C's time and 4.00–4.78 times Swift's for full delivery.
It includes work differences and timing controls. This experiment does not
update those ratios, compare old/new CPU percentages as elapsed-time gains, or
measure allocation counts or live memory. Historical RSS misses stay open.

## Hosts, source and verification

Recording source `ee34aa55306e6a095538375a5c70ca1842223e9d`, immutable tag
`roadmap/service-cpu-current-2026-11-29`,
[native run 46210847850](https://github.com/e6qu/fun-with-pipes/actions/runs/46210847850).
ARM64 is Neoverse-N2; AMD64 is EPYC 9V74. Both use Linux 7.0.0-1020-azure,
GCC 13.3.0, Rust 1.99.1, Swift 6.4.2 and the repaired, pinned perf 6.8 reader.
The retained commands specify O2-equivalent settings, explicit architectures,
no LTO, CPU 0 affinity without exclusivity, and 997 Hz user CPU-clock sampling
with 32 KiB stacks and a 256 KiB ring. Every pilot, ordinary and sampled output,
tool version, enabled unwind feature and binary identity is retained.

| Host | Native job | Original artifact | Result |
|---|---|---|---|
| ARM64 | `141183993640` | `15289524443` | 32 cases / 16 profiles pass |
| AMD64 | `141183993749` | `15289948177` | 32 cases / 16 profiles pass |

The first export, run `46211622687`, verified AMD64 but stopped before ARM64
extraction because the original expanded archive exceeded 1 GiB. Its partial
artifact is not complete evidence. [The failure log](failed-export-job.log.gz)
and [identities](export.json) remain. The repaired exporter streams every
original member through SHA-256 and ZIP CRC checks and verifies ELF headers;
it writes only text. No measurement was repeated and no resource bound raised.
Input archives stay below 256 MiB, each streamed member below 1 GiB, retained
text below 256 MiB per host and the compressed export below 20 MiB.

[Corrected export 46212434200](https://github.com/e6qu/fun-with-pipes/actions/runs/46212434200),
job `141188907925`, passes original-byte verification and independent text
reconstruction. Artifact `15290740440` is 3,720,430 bytes, SHA-256
`9cd2fdb5c01fe55d3a4384eb564ba9f3e678d120e1bba7c89f91a45db1580368`.
The downloaded export's size, SHA-256 and every ZIP CRC pass a guarded local
check. Full native collection and export logs have no compiler/profiler
diagnostics; package notices concern optional manual pages.

[The retained archive](reports.zip) contains 116,703,278 ARM64 and 64,028,641
AMD64 text bytes: outputs, raw/decoded stacks, function maps, generated C,
attributions and original manifests. Run/artifact/job metadata and complete
logs accompany it. [The reader](read.py) verifies every retained file and
reconstructs results, pilot choices, sampler settings, sample periods and all
attribution rows on a GitHub runner. Native-byte checks are explicitly a runner
receipt; filtered text does not independently verify omitted native bytes.
