# Investigate repeated count lookup during typed destruction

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
