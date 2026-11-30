# Count weak-metadata cleanup checks

Determine how much remaining reference-count work occurs inside the weak-channel
metadata destructor. Start from merged #285, `cf9863c4710057011672f448417a7406c5112614`.
The previous census counts generated parent destructors; those counts cannot
establish how often runtime helpers execute. No production optimization is part
of this census, and operation counts do not predict elapsed-time improvements.

**Outcome: [the native census](runtime-helper-census-2026-11-30/README.md) rules out
this final-free optimization for the measured workloads.** Both hosts observe
one final metadata recheck per service case and no helper calls in HTTP. The
protocol below remains the original observation contract; no runtime change or
timing run is justified by this result.

## Frozen observation protocol

Preserve compiler, runtime, library and application source exactly against that
baseline. Freeze this protocol before implementing the observer, and retain the
collector with a `roadmap/count-lookups-runtime-helper-*` tag before dispatch.
Use the existing native Linux ARM64/AMD64 census, Rust 1.99.1, GCC 13.3, explicit
`armv8-a`/`x86-64`, no LTO and no floating-point contraction. Keep its 180-second
process limit and 30-minute job limit. Full builds and collection run on GitHub.

Each host runs the same eight service population/outcome cases (64/4,096 items;
delivery, cancellation, expiration and error), plus HTTP with 64/256 validated
requests. Retain ordinary O2 and observed O1/O2: thirty cases per host. Require
service counts to agree between optimization levels; HTTP scheduling totals can
differ. Preserve ordinary generated C, native identities, assembly, build flags,
commands, output, allocation requests and managed live/peak storage.

Instrument only the exact `fwp_weak_channel_drop` helper and existing observer
boundaries. Count calls, final releases, live/expired targets at final release,
logical lookups in the entry guard and final checked free, and confirmed physical
releases. The observer must neither upgrade nor retain a target. The existing
global lookup counter supplies independent before/after deltas: one lookup per
guard and one per final checked free. Verify that final release reduces managed
live storage. Keep these events separate from generated-parent rechecks.
Counter storage and verification are absent from ordinary executables.

Retain the four existing exact-count, extra-lookup, missing-event and missing-
release controls. Add four helper controls: exact counts using actual live and
expired channels, shared/wide metadata counts, null input and repeated reuse;
an extra real lookup; a missing observer event; and an omitted physical release.
The three broken helper variants must fail before the application runs. Known
controls must restore live storage, reset counters and reproduce ordinary
application observations. Reconstruct exact instrumented source, outputs,
counter relationships and fault outcomes independently from retained bytes.

## Decision boundary

Report helper final rechecks as a fraction of all logical lookups for every
service/HTTP case, with zero observations reported explicitly. Inspect ordinary
assembly to determine whether the compiler already combines source-level work.
Do not count observer instructions as production instructions. Keep original
timing/RSS misses and the rejected structural extension unchanged.

Select at most one later optimization only if these results justify it; freeze
its lifetime proof and performance/storage/code/frame acceptance before changing
production code. Otherwise deliver the bounded negative result and state what
the measurements rule out. Require all nine final production gates,
documentation and the complete-log/native-artifact audit for delivery.
