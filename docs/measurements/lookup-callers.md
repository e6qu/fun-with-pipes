# Attribute reference-count lookups to their callers

Find which ownership operations account for the remaining logical metadata
lookups before selecting another optimization. The baseline is merged #286,
`061a61ef93b0d29368f0c86b8c97711d8f98d780`. Its weak-metadata census ruled out
the proposed final-free extension. This census changes observation code only;
counts are neither CPU-time attribution nor evidence of an elapsed-time gain.

## Frozen observation protocol

Freeze this document before implementation, then tag the collector with
`roadmap/count-lookups-callers-*` before native collection. Keep compiler,
runtime, library and measured application sources identical to the baseline.
Use the existing native Linux ARM64/AMD64 workflow: Rust 1.99.1, GCC 13.3,
explicit `armv8-a`/`x86-64`, no LTO, no floating-point contraction, 180-second
process limits and a 30-minute job limit. Builds and collection run on GitHub.

Inventory every direct `fwp_rc_slot` call in ordinary emitted C, excluding its
native and inactive WASI definitions. Preserve caller name, source line and
expression. Fail on unassigned references or changed inventories. The service
contains twelve callers: fresh, dup, drop, release_last, share, unique,
unique_mut and last; owned application and borrowed-span application; owned
channel send and receive. HTTP additionally contains stream-reader release and
six generated `fwp_own_tree` helpers. Report inactive or unexecuted sites as zero.

Replace each diagnostic call with a wrapper that performs the original lookup
once and returns the identical slot. Before the caller changes it, classify
the result as no slot, zero count, unique (one), inline shared (2–254), or wide
(255, whose full count is stored separately). The existing global observer
independently counts actual native slot entries. Require a delta of exactly one
per wrapper and reconcile the sum of all caller/outcome counts with the global
total. Do not silently bucket unknown callers or mutate ownership counts.

Retain the same thirty cases per host: service populations 64/4,096 across
delivery, cancellation, expiration and error; HTTP 64/256 validated requests;
ordinary O2 and observed O1/O2 for each. Require service observations to agree
at O1/O2; HTTP scheduling totals may differ. Keep ordinary C and assembly,
native binary identities, commands, compiler/host settings, application output,
allocation requests and managed live/peak storage. Ordinary programs contain
no caller counters or checks.

Retain the four existing global-observer controls independently, without the
caller layer. Add five caller controls: a successful known-state exercise and
four faults (an extra actual lookup, an omitted event, a misclassified event,
and an omitted physical release). Exercise null/unmanaged values and actual
small/big allocations through zero, unique, inline shared and wide states,
then back to unique ownership and reuse, with repeated allocation/release.
Check each expected outcome, restore managed live storage and reset every
observer before the application. Synthetic probes have a separate control-only
category, required to be zero in application reports. Broken controls must fail
before application execution. The successful control must reproduce the
unmodified application's observed counts and ownership totals.

Reconstruct exact generated sources, complete inventories, raw counts, sums,
build commands and expected control failures from retained evidence. Verify
native images before exporting text; retain original artifact identities and
an independently reproducible reader. Deliver sixty cases and eighteen controls
in total, fifteen builds per host, with explicit zeros and no observer timing.

## Decision boundary

Rank executed callers and show their outcome distributions and shares of all
logical lookups. Inspect the ordinary assembly of the leading callers, including
inlined debug scopes; absent standalone symbols are not absent work. Zero-count
initialization, uniqueness checks and uncounted-boundary validation may be
necessary. A high count alone does not establish a safe removal.

Select at most one later change only if the attribution and source inspection
identify substantial avoidable work. Freeze its lifetime proof and acceptance
criteria before changing production code. Preserve the original timing/RSS
misses and rejected extensions. Require all nine final production gates,
documentation and complete-log/native-artifact audit before delivery.
