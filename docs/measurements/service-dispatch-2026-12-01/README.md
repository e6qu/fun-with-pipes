# Complete service dispatch measurements

Direct stopping traversal cuts complete large-service time by **53–78%** against
merged #287. Every 4,096-message comparison passes the frozen 25% benefit target
in both sessions on both native Linux architectures. Five smaller/HTTP timing
comparisons remain inconclusive, so **combined performance acceptance is open**.
The original failed gates remain failed; no unchanged timing run is repeated.

The reference is `f1e050e84844c8ae344c039a977178ad06e7cce1`; the measured
candidate is `83e03db33b328c74cd76062f6d975268ce2e20c9`, tagged
`roadmap/service-dispatch-candidate2-2026-12-01`. The [protocol](../service-dispatch.md)
was committed before production changes. Native measurement run
[46573575071](https://github.com/e6qu/fun-with-pipes/actions/runs/46573575071)
records all original observations, including unmet acceptance.

Native GitHub hosts are ARM Neoverse N2 and Intel Xeon 6975P-C, each exposing
four CPUs. Service comparisons pin execution to CPU 0. Both sources use Rust
1.99.1 release builds; generated C uses GCC 13.3.0, GNU11, O2, explicit
`armv8-a`/`x86-64`, no LTO and no floating contraction. Peers use Rust 1.99.1
and Swift 6.4.2. Exact commands, tool versions, affinity, C compilation resources,
assembly and stack reports accompany each original artifact. Diagnostic counts
use separate O1/O2 programs and are excluded from ordinary timings.

## Complete service time

Each call constructs messages with 16-integer payloads, dispatches them, drains
remaining work and releases storage. Timing excludes process launch and result
printing. The unchanged programs exercise delivery, cancellation, expired
receivers and handled errors. Numbers below are less time than the previous fwp
implementation, covering both sessions; they are not comparisons with C.

| 4,096-message mode | ARM64: less time | AMD64: less time |
|---|---:|---:|
| Delivery | 57.7% | 63.0% |
| Cancellation | 60.1% | 64.7–65.5% |
| Expiration | 75.6% | 77.3–77.5% |
| Handled error | 53.1–53.3% | 58.6–58.7% |

All sixteen large-service time comparisons qualify and pass. Fifteen of sixteen
64-message comparisons qualify and pass; AMD64 session 2 cancellation has 3.15%
variation between identical candidate copies, above the 2% limit. Its observed
reduction is not an accepted comparison.

All forty service/HTTP process-RSS comparisons stay within the separate 5%
limit. Instrumented O1/O2 cases return to the reference live-storage baseline
without increasing the managed peak. All 64 compiler comparisons (sixteen inputs,
two sessions, two architectures) pass the 5% time/RSS limits and copy controls.
The initial tag-rejected attempt's separate compiler miss remains historical.

For one 4,096-message delivery, both native hosts observe the same changes:

| Operation/storage | Previous fwp | Direct traversal |
|---|---:|---:|
| Allocation requests | 73,750 | 45,074 |
| Requested allocation bytes | 2,425,128 | 1,638,608 |
| Cleanup registrations | 507,952 | 249,881 |
| Successful retains | 249,863 | 81,926 |
| Successful decrements | 249,863 | 81,926 |
| Peak managed bytes | 1,016,280 | 1,016,280 |
| Managed bytes before / after the call | 320 / 320 | 320 / 320 |

This removes 38.9% of allocation requests and 50.8% of cleanup registrations.
The input messages still determine the managed peak. Ordinary process-RSS
ratios range from 0.957–0.999 on ARM64 and 0.893–1.015 on AMD64 across service
cases; these observations are separate from managed storage. Peer allocation
and live-storage counts are not measured by this fwp-specific observer.

## Compiler and native-code costs

The 64 accepted compiler comparisons time fwp's C emission separately from GCC.
The following are single recorded GCC compile/link observations, not qualified
speedup claims. Each cell shows previous → candidate.

| Host / application | GCC compile + link | Peak GCC RSS (KiB) | Native text bytes | Largest reported function frame (bytes) |
|---|---:|---:|---:|---:|
| ARM64 service | 2.088 → 2.105 s | 119,452 → 115,344 | 92,851 → 85,979 | 2,784 → 960 |
| AMD64 service | 1.692 → 1.698 s | 111,412 → 108,832 | 99,836 → 89,228 | 3,328 → 1,104 |
| ARM64 HTTP | 30.750 → 31.080 s | 478,980 → 477,844 | 1,379,058 → 1,379,058 | 66,768 → 66,768 |
| AMD64 HTTP | 22.839 → 22.755 s | 470,076 → 471,568 | 1,486,643 → 1,486,643 | 66,816 → 66,816 |

Function frames come from GCC's stack-usage files; they are not total call-stack
high-water measurements. Generated source, ordinary assembly and all raw resource
records are saved. HTTP's unchanged text size does not override its noisy timings.

## C, Rust and Swift

Fresh full-delivery comparisons use the same 4,096 messages and include
construction, delivery and release. A ratio of 1.64× means 64% extra time.
Both sessions qualify for every peer in this table.

| Native Linux host | fwp / C | fwp / Rust | fwp / Swift |
|---|---:|---:|---:|
| ARM64, Neoverse N2 | 6.46–6.47× | 5.55–5.57× | 1.64–1.67× |
| AMD64, Xeon 6975P-C | 5.82–5.94× | 5.19–5.25× | 1.37–1.38× |

These are complete implementations of the same service behavior, with different
queue layouts and synchronization: ordinary C owners, Rust `Rc`/`Weak`, Swift
weak references and fwp channels. They do not isolate reference-counting cost or
establish parity. The small AMD64 session-1 delivery comparison against C fails
its copy qualification; all original peer observations remain saved.

## HTTP and correctness

The four AMD64 HTTP timing comparisons qualify and stay within the 2% limit.
All four ARM64 HTTP comparisons fail copy qualification (2.24–3.47% variation).
Their observed ratios do not establish HTTP non-regression or an HTTP speedup.
The frozen combined performance decision therefore remains false on both hosts.

Focused native semantic and partial-argument cleanup tests pass on both
architectures in [46573039609](https://github.com/e6qu/fun-with-pipes/actions/runs/46573039609).
They compare the original library with raw/optimized interpretation and native
O1/O2, including shared payloads, aliases, effects, early stopping, eager traps,
weak seed lifetime, suspension and cancellation. Deliberately broken cleanup
must be detected. Initial WASI/browser ordinary programs pass; its instrumented
20,000-item case exceeds the test observer's fixed 16,384 slots. The revised
4,096-item probe passes in both WASI and browser execution, with JSPI and
Asyncify, at O1/O2 on both native runner architectures in
[46576052492](https://github.com/e6qu/fun-with-pipes/actions/runs/46576052492).
Native 20,000-item coverage is preserved. Both complete WASI ownership suites
pass (32 tests per host); this establishes the tested Node-based execution,
not untested browser engines. Merged PR #288 delivers this work;
[all final production-platform gates pass](../../development-receipts-2026-12-01.md#pr-288-delivery).

## Saved observations

[Export 46577597063](https://github.com/e6qu/fun-with-pipes/actions/runs/46577597063)
verifies seven original runs and fourteen artifacts, including unsuccessful
attempts, and reconstructs every saved decision. `export.json` records its
source, complete log and original artifact digest. The initial export also
reconstructed all measurements but exceeded the single-file repository limit;
its log and receipt remain saved. Splitting the archive changes no observation.

`runs.json` identifies every executed correctness, measurement and WebAssembly
run selected for preservation, including unsuccessful attempts. The exporter
verifies GitHub's original artifact sizes and hashes, saves complete job logs,
and stores original file bytes once when several files are identical. Its
reader restores the original paths and verifies every byte before recomputing
the decisions. Saved executable files are never executed by the reader.

Native correctness and measurement artifacts are saved in full. For the broad
WASI/browser suite, the selected files concern the new stopping-fold cases;
complete logs and original artifact metadata cover the wider suite. This
selection is not a substitute for the final native production matrix.

Large export and reconstruction run on GitHub runners. The complete ZIP is split into hash-checked 64 MiB parts to keep individual
repository files below GitHub's size limit. An unsuccessful comparison stays
unsuccessful; an unchanged run is not repeated to seek a passing result.
