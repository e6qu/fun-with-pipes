# Investigate repeated count lookup during typed destruction

The [completed census](reference-count-lookups-2026-11-29/README.md) retains
60 native cases, eight controls and ordinary assembly on both architectures.
This document preserves the preparation contract; its collection work is done.

The [current service profiles](service-cpu-current-2026-11-29/README.md) put
16.5–18.6% of ARM64 and 23.7–25.4% of AMD64 sampled work in `fwp_rc_slot`, which
locates an allocation's reference count. Investigate redundant lookups before
changing allocation layout or selecting another resource-frame proof.
These are sampling shares, not counts or removable-time estimates.

## Concrete mechanism and scope

[`CGen::drop_body`](../../src/cgen.rs) emits a last-owner decision before
destroying an ordinary typed value. The final `fwp_rc_free_obj` or
`fwp_rc_free_arr` then repeats the last-owner test. Both tests use
[`fwp_rc_slot`](../../runtime/fwp_rt_heap.c) on native targets. Pointer-free
values have no intervening child destruction. Containers and recursive records
can call child destructors between the tests, requiring a separate lifetime
argument before any check is removed.

The maintained [HTTP application](../../examples/server/api.fwp) also destroys
strings, byte arrays and request/response records through these generated
helpers. Source inspection establishes that it uses the mechanism; its current
executed share and removable work are not yet measured. Generic free helpers
also serve callers without a preceding last-owner decision. Their checks must
remain unless those callers have their own proof. Resource wrappers, weak
expiration, task cancellation, unmanaged/stack values, array views, widened
counts and WebAssembly's side table are explicit boundaries to review.

## Next observation, before implementation

Freeze the observer source before running a native ARM64/AMD64 census of the
unchanged service and maintained HTTP endpoint. Reuse the existing service's
eight population/outcome cases and HTTP's validated persistent-connection
request driver. Keep observed builds separate from ordinary timing builds.

Count total executed count lookups and attribute the second last-owner checks
in generated typed destructors, separating pointer-free, child-bearing and
recursive paths. Retain exact generated C, selected sites, compiler flags,
native identities and commands. Verify observers with known exact-count cases,
a real extra lookup and a missing event; require output, ownership and physical
release controls. Inspect optimized native code to determine which source
lookups survive compilation. A source call count alone is insufficient.

Reject a proposal whose measured removable work is too small to justify its
complexity. If the census identifies a worthwhile common path, freeze its
specific correctness, exact-count, whole-service timing, working-memory and
compiler-cost limits before production changes. Require interpreted/native
semantic agreement, preserved disposal/trap order, alias and reuse controls,
and the full nine production jobs plus documentation and complete-log audit.
The proposal must distinguish necessary sharing from redundant metadata work.

No optimization is selected yet. No new memory observer is needed for this
census. Preserve the four original RSS misses; a later candidate must use
explicit managed-storage and resident-snapshot contracts, and use charged
peaks only within the [qualified coarse resolution](charged-memory-2026-11-28/README.md).
Do not repeat old timings, change layouts or add ownership syntax on the strength
of these profiles alone.

## Frozen census execution

The observer is prepared on `count-lookup-census`, based on PR #282's exact head
`6ba20fe3478e4c5ca94b0017a83ed512dfcf866d`. Tag
`roadmap/count-lookups-plain-2026-11-29` retains the corrected source before collection.
This is a count investigation, not an optimization or timing experiment.

Run native Ubuntu 24.04 ARM64/AMD64 with GCC 13.3, Rust 1.99.1, explicit
`armv8-a`/`x86-64`, no LTO and floating-point contraction disabled. Build the
unchanged compiler at Rust O1 with debug/overflow checks. Require source equality
with the CPU recording for compiler/runtime/library/application inputs and exact
equality of the emitted service C. Retain actual tool versions, host and commands.

Per host, ordinary O2 and observed O1/O2 each check eight service cases and HTTP
connections of 64 and 256 sequential validated requests: 30 case executions.
Each service call has one batch. HTTP checks every response and graceful shutdown.
Observed builds retain existing exact service/HTTP ownership and physical-live
storage checks. Ordinary O2 binaries retain debug locations and disassembly;
observer executions provide no ordinary speed or allocation-layout acceptance.

Instrument the native lookup entry, last-owner predicate, and final frees in
generated typed destructors whose initial last-owner guard matches exactly.
Record each destructor's emitted type, free sites, child calls, recursion and
array-view handling. At every selected final free, require the existing predicate
to succeed exactly once, without adding another lookup to test that condition.
Service counts must agree between O1 and O2. Do not infer dynamic HTTP equality
across separately scheduled server processes.

Counts are per destructor. Child-call, recursion and view flags describe its
whole emitted body, not which internal branch executed. A body with no child
calls can establish a conservative simpler subset; do not assign a mixed body's
executions to a particular variant or view branch without further evidence.
They count logical helper entries in observed builds, including unmanaged-value
checks. Counter insertion can constrain optimization; these totals are not the
number of machine calls or metadata loads in the plain binary. Ordinary native
inspection must establish which rechecks survive before a saving is proposed.

Four dedicated service controls at O2 check one actual extra lookup, a known
sequence of six lookups with one successful last-owner check and released
storage, a missing observer event rejected by that sequence, and an omitted
physical release rejected by the existing live-storage check. Preserve raw
stdout/stderr, commands and all failures. Full reconstruction verifies every
manifest member, native architecture/identity, exact outputs, all counters and
control deltas. Child processes have 180-second deadlines; each workflow job has
a 30-minute limit. Failures require a recorded repair, not changed expectations.

The first dispatch, `46214080123` at `a3ee3be0` and tag
`roadmap/count-lookups-2026-11-29`, was cancelled while both jobs were queued
with no steps started. Review found that its intended ordinary service binary
used diagnostic mode, adding a live-storage check. The corrected source uses
plain mode for ordinary code inspection and diagnostic mode only for observed
builds and controls. The reader checks actual compile/link flags and rejects a
diagnostic image labelled ordinary. No program observation was repeated.
The export reader also rebuilds each observer and fault-control source from the
retained original program and compares the exact C text. Altered counters,
removed result releases and omitted reports fail this check even if someone
updates the artifact's file hashes or supplies plausible count totals.

The text export keeps one copy of each ordinary disassembly. A compact command
log references those copies; the reader reconstructs the original command log
byte-for-byte and checks its original SHA-256. This removes duplicated output
without discarding commands or changing the 64 MiB per-host export budget.
