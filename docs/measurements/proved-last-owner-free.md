# Proved last-owner final free

This contract is frozen before changing production code. Reference compiler and
runtime: `b564657c2e1491dc7816099fd8b4e3f2203f09b8` (merged #283). The
[native census](reference-count-lookups-2026-11-29/README.md) establishes repeated
lookup in ordinary service and HTTP binaries, including bodies without child
calls. This proposal removes only that redundant final check; it changes no
layout, allocation policy, surface syntax or primitive ownership contract.

## Proof and selection

`fwp_rc_release_last(v)` succeeds only for managed storage with exactly one
owner. Success leaves that count at one. In a generated destructor with no
intervening child destruction, allocation, foreign callback or suspension, the
same value remains last-owned until physical release. A dedicated internal
`fwp_rc_free_last` may therefore release it without querying the count again.

Select leaf String/Bytes/I128/U128/F128 values, containers with no element
destruction, and records/ADTs whose entire emitted body has no child drop calls.
A direct self-tail field may be read into `next`; free the current cell before
assigning `v = next`, then repeat the original entry guard. Exclude wrapped
recursive paths and every body with another counted field. For an array view,
read its owner, free the view, and repeat the guard for the owner. Do not transfer
the proof across the assignment. Shared, uncounted, stack and unmanaged values
still return through the existing entry guard. Wide counts still use the existing
decrement/demotion path; only count one can reach the new helper.

Native release uses the existing physical allocator, including slot clearing and
address reuse. WebAssembly removes its count-table entry before freeing storage,
including the existing metadata behavior when `FWP_RESOURCE_NO_FREE` is defined.
Native disabled resource-free behavior remains unchanged. Keep the generic
checked free helpers for all other callers and preserve child/failure/disposal
order. Resource wrappers, closures, tasks and foreign-owned objects are excluded.

## Correctness and exact work

Use existing native test targets so shard coverage stays intact. Compare raw
interpreter and ordinary native results at O1/O2. Add real shared/wide-owner,
unmanaged/uncounted, recursive-list, array-view and reused-address probes, plus
missing-guard and missing-free controls that must fail. Exercise real WASI count
metadata and physical-free controls, not only native emulation. Full existing
failure/cancellation, library/foreign-boundary, reuse and golden tests remain
required on all production hosts.

On native Ubuntu 24.04 ARM64/AMD64, GCC 13.3, Rust 1.99.1, explicit armv8-a/x86-64,
no LTO and no floating-point contraction: compare original and candidate service
(64/4096 messages, four outcomes, 16-integer payloads) and HTTP (64/256 validated
persistent requests). Use separate observed O1/O2 builds. Count actual metadata
entries and proved frees; the lookup reduction must equal the eligible original
recheck count exactly for service. HTTP must preserve per-request deltas and
report scheduler-dependent differences separately. All other ownership counts,
allocation requests/bytes, peak managed bytes and terminal live bytes must match
for the service. HTTP must reclaim to its initial live bytes, with no increased
per-request allocation slope. Check exact source transformation and ordinary
assembly separately; observer counts are not machine-call or timing claims.

## Ordinary time, memory and compiler cost

Measure reference, identical reference copy, candidate and identical candidate
copy in rotating four-way order, two warmups then sixteen rounds, in two sessions
per host. Select service batches from 16/64/256/1024/4096/16384 using only the
reference, stopping at the first service duration at least 50 ms. Require at least
5 ms measured duration and copy medians within 2% to qualify a timing comparison.
Use the same HTTP request counts (64/256), measure the validated request loop
separately from startup/shutdown, and apply the same rounds/copy qualification.
No observers in ordinary timed binaries. Pin only the service to one available
CPU; HTTP client/server share the runner and their scheduling remains explicit.

Runtime non-regression limit: candidate/reference median at most 1.02 in every
qualified service and HTTP case. Report unqualified cases as unresolved, never
as passes. A speedup claim additionally requires at least 1% less median time in
both sessions on both architectures for that input, with all copy controls
qualified. Count/code reductions alone do not satisfy that claim. Any qualified
regression beyond the limit blocks delivering the optimization until explained
and repaired; do not rerun unchanged workloads to seek qualification.

Record ordinary process peak RSS as diagnostic only: existing evidence does not
qualify it as a fine memory gate. The strict memory gate is unchanged allocation
and managed-live/peak counts above. Preserve the four historical RSS misses;
do not substitute this experiment for them or retune the charged-memory observer.

Measure compiler C emission for service and HTTP, with the same four-way order,
two warmups and sixteen rounds. Require identical-copy medians within 5%, minimum
5 ms, and at most 5% more qualified compile time or process peak RSS. Report C
compilation separately with compiler/flags, code bytes and stack-usage reports;
allow at most 1% or 256 bytes (whichever is larger) extra native text, and no
increased generated destructor stack frame. Preserve all raw commands, outputs,
hashes, failures and independent reconstruction. Timing/compiler qualification
gaps remain open even if correctness and exact work gates pass.

Freeze collector source before running either candidate host. Run full builds,
measurements and evidence reconstruction on GitHub. Local focused checks stay
serial under the fixed guard. Delivery requires nine exact-head production jobs,
documentation and complete-log audit; a merged change is not a claim that all
performance milestones or historical memory acceptance are complete.
