# Repeated count lookups in the service and HTTP

Use this record to assess the repeated last-owner checks identified by the
[current CPU profiles](../service-cpu-current-2026-11-29/README.md). A typed
destructor releases a value and tests whether it is the last owner before
destroying its contents. Its final free helper checks the count again. This
census measures those repeated checks and preserves ordinary optimized code
to distinguish logical observer events from machine instructions.

Both native hosts pass 30 cases and four fault/count controls. Ordinary assembly
confirms surviving repeated lookup in representative service destructors and
HTTP string destruction. The observed typed rechecks account for 6.67–8.33% of
large-service lookup entries and 5.54% of HTTP entries. **This is an untimed
operation census, not a measured speedup or a new memory acceptance.** No
compiler, runtime or application optimization is included.

## Frozen programs and hosts

The [protocol](../reference-count-lookups.md) freezes corrected source
`edafeef4d1f9b02105cc3b1f4fc87e16a9f1ac6a` with
`roadmap/count-lookups-plain-2026-11-29` before
[collection `46215883560`](https://github.com/e6qu/fun-with-pipes/actions/runs/46215883560).
Compiler/runtime/library sources and both programs match the CPU-profile
source `ee34aa55`. The generated service C is byte-identical to that retained
profile input. The AMD64 census runner differs from the earlier profile runner;
do not compare their elapsed times.

| Native host | Hardware / kernel | Job |
|---|---|---|
| ARM64 Ubuntu 24.04 | Four Neoverse-N2 CPUs; Linux 7.0.0-1020-azure | `141199794860` |
| AMD64 Ubuntu 24.04 | Four Intel Xeon 6975P-C CPUs; Linux 7.0.0-1018-aws | `141199795122` |

Both use GCC 13.3.0, GNU11, no LTO, disabled floating-point contraction and
explicit `armv8-a` / `x86-64` targets. Debug locations support disassembly review.
The unchanged fwp compiler is built with Rust 1.99.1 at O1 with debug assertions
and overflow checks. Ordinary programs use O2; observed programs use O1 and O2.
The service's ordinary caller uses plain mode; observed callers additionally
check released physical storage. Exact compiler/link commands are retained and
independently verified.

The service delivers, cancels, expires or rejects 64/4096 messages with
16-integer payloads, one batch per case. Every result is checked. HTTP uses
`examples/server/api.fwp`, 64/256 requests over one persistent local connection,
checks every complete response, then shuts down gracefully. The 30 cases per
host comprise ten ordinary cases and twenty observed cases. Existing ownership
counters check released live storage and balanced cleanup; these diagnostic
builds do not establish ordinary RSS or timing.

## Executed counts

The following O2 counts are identical on both hosts and at O1. A *logical lookup*
is one entry into the observed metadata helper, including checks of unmanaged
values. A *typed recheck* is a selected typed destructor's final free helper
executing its second last-owner predicate, which must succeed. “No child calls”
selects whole destructor bodies without calls to another typed destructor; it
does not classify individual branches of mixed bodies.

| Program / input | Logical lookups | Typed rechecks | Share | Rechecks in bodies without child calls |
|---|---:|---:|---:|---:|
| Service, 64 delivered | 13,517 | 968 | 7.16% | 260 |
| Service, 64 cancelled | 12,733 | 904 | 7.10% | 244 |
| Service, 64 expired | 10,620 | 709 | 6.68% | 194 |
| Service, 64 error | 7,530 | 625 | 8.30% | 198 |
| Service, 4096 delivered | 860,237 | 61,448 | 7.14% | 16,388 |
| Service, 4096 cancelled | 810,061 | 57,352 | 7.08% | 15,364 |
| Service, 4096 expired | 675,900 | 45,061 | 6.67% | 12,290 |
| Service, 4096 error | 467,178 | 38,929 | 8.33% | 12,294 |
| HTTP, 64 requests | 283,960 | 15,724 | 5.54% | 4,047 |
| HTTP, 256 requests | 1,132,984 | 62,764 | 5.54% | 16,143 |

Counter insertion can constrain optimization. These fractions are neither
fractions of elapsed time nor predicted reductions in metadata loads. The
original profile's ownership and lookup shares cannot be multiplied by these
counts to claim a speedup. Counts in bodies without child calls cover only
1.82–2.63% of service lookup entries and about 1.42% of HTTP entries.

The service's simple subset includes `List[I64]`, `Array[I64]` and immediate
integer tuples. Most remaining rechecks belong to lists of pending callbacks,
state/step records and channel/payload wrappers. In HTTP, the most frequent
typed bodies include lists of strings, strings, header pairs, responses and
connection state. Full per-function counts and body flags are in each summary.

## What survives ordinary optimization

Inspect `service-ordinary.asm.txt` and `http-ordinary.asm.txt` inside each
architecture's retained report. These come from ordinary O2 binaries, with no
observer counters. GCC merges equivalent functions, so the displayed symbol
can differ from the inline source location: for example, service `fwp_drop11`
contains locations for the equivalent immediate-tuple `fwp_drop6`.

On AMD64, service `fwp_drop1` calls `fwp_rc_slot` at `0x87af`, then calls the
checked free helper at `0x87df` on its last-owner path. `fwp_drop5` similarly
looks up the count at `0x887f` and reaches that helper at `0x88b6` or `0x88c7`.
The immediate-tuple body looks up the count at `0x8dbb` and tail-calls the helper
at `0x8de7`. The helper, displayed as `fwp_rc_free_arr`, calls `fwp_rc_slot`
again at `0x6757`. ARM64 preserves the same guard-to-checked-free structure.

HTTP string destruction (`fwp_drop1`) inlines the first metadata lookup.
AMD64 compares the count with one at `0x27dbc`, then branches to the checked
free helper at `0x27de0`; that helper recomputes the metadata address and compares
the count again at `0x23105`. ARM64 compares at `0x26d24`, branches to the helper
at `0x26d40`, and the helper reloads/compares the count at `0x21c68`/`0x21c6c`.
This demonstrates surviving repeated work in both native applications. It does
not prove every selected destructor has the same code shape or that its check
can safely be removed across child destruction.

## Controls, retention and limits

Each host passes four native controls: an actual extra metadata lookup adds
exactly one event; a known allocate/retain/release/free sequence produces six
lookups and one successful last-owner predicate; a missing observer event exits
81; an omitted output release exits 79. All cases check output; observed cases
also check ownership and counter consistency. Unexpected service diagnostics
are rejected.

The initial dispatch `46214080123` was cancelled while both jobs were queued:
its ordinary service build incorrectly selected diagnostic mode. The original
tag remains immutable. The corrected census above is the only executed
observation; the repair did not repeat programs to obtain preferred counts.

The first export, `46219836343`, verified AMD64 native/source evidence but
stopped because duplicated disassembly made its text exceed 64 MiB. Its partial
artifact is not complete evidence. The successful
[export `46220974205`](https://github.com/e6qu/fun-with-pipes/actions/runs/46220974205)
checks every original file hash and native ELF identity, reconstructs exact
generated sources, and retains one disassembly copy. Its compact command log
reconstructs the original bytes and original SHA-256; this is lossless
deduplication. The retained text is 47,693,138 bytes on ARM64 and 51,968,409 on
AMD64, below the unchanged per-host limit. Both filtered views reconstruct on
the runner. [Export receipts](export.json) identify both attempts and artifacts.

Run `python3 docs/measurements/reference-count-lookups-2026-11-29/read.py` on a
GitHub runner to verify the retained archive, metadata, exact C sources,
compiler flags, outputs, original command hashes, counts and controls. The
documentation workflow runs this check with a fixed 128 MiB aggregate text
bound. Native identity is explicitly a retained runner receipt; native images
are not in this repository view. The original native artifacts remain attached
to the collection run, and both collection logs and export logs are retained.

Next, prove which generated last-owner paths can use an unchecked final free,
keeping generic callers checked, and freeze a bounded comparison before any
implementation. Begin with the no-child-call subset and explicitly handle
views, recursive loops, wide counts, WebAssembly metadata and foreign callback
lifetimes. Require ordinary code evidence, exact count deltas, output/trap
equivalence, unchanged allocations/live storage, and native timing/compiler
cost comparisons. The four original RSS misses remain open; this census does
not resolve them or justify another observer-calibration attempt.
