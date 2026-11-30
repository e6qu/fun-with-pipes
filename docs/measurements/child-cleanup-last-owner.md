# Preserve last ownership through ordinary child cleanup

Measure which final count checks remain after [#284](../development-receipts-2026-11-30.md),
then extend the compiler proof only where the measured work justifies it.
The starting compiler/runtime is merged commit
`5d29fd7b78df4dbe4d3783a823ea5d17f555968a`. The previous census predates that
change; its callback lists, state records and payload wrappers are investigation
leads, not current counts or predicted speedups.

## Frozen observation before production changes

Tag `roadmap/count-lookups-child-cleanup-2026-11-30` will retain the collector
before dispatch. Reuse the verified lookup observer, exact-count, added-lookup,
missing-event and physical-release controls. Native Linux ARM64/AMD64 each run
eight service population/outcome cases and HTTP with 64/256 validated requests,
ordinary O2 and observed O1/O2: thirty cases and four controls per host. Preserve
the original per-process 180-second and per-job 30-minute limits.

Require compiler/runtime/library/application equality with the merged starting
commit. Rust 1.99.1 builds the compiler at O1 with debug and overflow assertions;
native GCC 13.3 uses explicit `armv8-a`/`x86-64`, no LTO and no floating-point
contraction. Ordinary builds carry no counters or diagnostic storage checks.
Record exact generated C, executable identities, disassembly, host, flags,
commands, output, all ownership/storage counts and any failure. Observed counts
must agree between service O1/O2 builds; independently scheduled HTTP runs need
not have identical scheduler-dependent totals.

Attribute remaining checked frees by generated destructor. A **closed cleanup
graph** means every child-destructor call, transitively, names another ordinary
generated destructor. Recursive edges are permitted; calls to closure/resource
wrappers, unknown destructors or other opaque cleanup exclude the whole reachable
component. This is an inspection aid, not the compiler's ownership proof. It
does not infer that every runtime call is harmless merely from its name.

Report closed-graph rechecks as a fraction of all logical lookup entries, and
retain the excluded functions and counts. Existing `free_last` sites are not
counted as remaining rechecks. Reconstruct classifications from exact saved C
and raw counters; mutation controls must reject a newly introduced opaque edge
through recursion. Inspect the ordinary native assembly before proposing a
removal; inserted counters can prevent optimizations and do not count machine
instructions or predict elapsed time.

## Selection and delivery boundary

Select at most one common structural extension, based on current executed work
in both service and HTTP. Before implementation, freeze the specific type and
lifetime proof, exact-count and storage invariants, ordinary timing controls and
benefit/nonregression limits, compiler cost, code size and stack limits. If the
closed subset is too small, retain that result and investigate an explicitly
bounded alternative instead of broadening the proof without evidence.

Child cleanup must not acquire an alias to the parent, free/reuse its storage,
invoke user code or suspend. Preserve child order, physical-free order, shared
children, direct/wrapped recursive guards, array views, wide counts, unmanaged
and stack values, and WASI count-table removal. Resource/closure wrappers and
generic runtime callers keep checked frees unless a separate proof is frozen.
Compare interpreter/native results and add missing-guard/free, alias, repeated
reuse, cancellation/error and nested-cleanup controls before delivery.

Require all nine exact-head production gates, documentation and complete-log
audit before squash merge. Original timing misses and RSS/fine-memory failures
stay recorded; this experiment does not repeat unchanged timing to qualify them.
Full builds, native collection and saved-evidence reconstruction run on GitHub.
