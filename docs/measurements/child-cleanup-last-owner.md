# Preserve last ownership through ordinary child cleanup

Measure which final count checks remain after [#284](../development-receipts-2026-11-30.md),
then extend the compiler proof only where the measured work justifies it.
The starting compiler/runtime is merged commit
`5d29fd7b78df4dbe4d3783a823ea5d17f555968a`. The previous census predates that
change; its callback lists, state records and payload wrappers are investigation
leads, not current counts or predicted speedups.

**Outcome: [the first structural extension is rejected](child-cleanup-rejected-2026-11-30/README.md).** Source `98f062f5`
passes focused native/WASI correctness but fails the frozen ARM64 frame limit
and the cross-host benefit rule in run `46394627170`. The shipping compiler
returns to #284's accepted proof. The protocol below remains the original
contract; no unchanged timing run or relaxed threshold qualifies the candidate.
Expanded cleanup regression tests, the census and the failed comparison remain.

Ordinary ARM64 assembly confirms that HTTP `fwp_drop65`
(`List[Option[Option[(String, String)]]]`) grows from 48 to 64 bytes and
`fwp_drop37` (`Json`) from 32 to 48 bytes. Both retain the same child-call
structure; the changed physical-free call path adds register saves: `x23` at
stack offset 48 in the list and `x21` at offset 32 in JSON. These are ordinary
register-allocation costs. Fewer logical lookups do not guarantee smaller
frames or enough elapsed-time benefit. This evidence does not justify a
type-specific exception, new inlining policy or broader ownership proof.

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

## Selected extension and frozen acceptance

The [current native census](child-cleanup-census-2026-11-30/README.md) establishes
20,481/19,457/16,384/14,340 removable parent rechecks for 4,096-message
delivery/cancellation/expiration/error, and 120 per additional HTTP request.
Freeze this selection at tag `roadmap/child-cleanup-proof-2026-11-30`, before
production changes. Pure structural cleanup alone is a smaller service subset;
the selected proof also admits the exact weak-metadata leaf described below.

Classify actual monomorphic field types, never the printed C or an arrow's
argument/result types. Allowed cleanup consists of immediate values; string,
bytes and boxed wide-number leaves; arrays/maps/sets of allowed values; ordinary
records and variants whose counted fields are all allowed; and weak-channel
metadata. A weak handle owns no target or payload, so its payload type does not
enter the traversal. Its existing guarded runtime helper remains unchanged.
Reject closures, unknown/opaque counted types, strong channels, tasks, files,
sockets and gRPC resources. A recursive component succeeds only if every
reachable edge is allowed; reaching a cycle is not enough to cache a success.

The entry guard owns the last parent reference. Children cannot own a strong
path back to that parent in an accepted immutable owning graph. The allowed
destructors only decrement/release owned children, clear metadata and return
storage; they do not invoke user code, suspend, acquire a parent alias or create
new managed storage. Weak metadata cleanup neither follows nor upgrades its
target. Thus the parent's count remains one until its existing final release.
No cached slot pointer survives child cleanup; WASI metadata removal can move
table links without invalidating the value-based final free.

Change only selected generated final frees from checked helpers to
`fwp_rc_free_last`, plus accurate comments about that helper's precondition.
Keep field and physical-release order, direct-tail and wrapped-path guards,
array-view owner guards, allocation representation, generic checked helpers and
resource destruction unchanged. The same type proof applies to whole container
and recursive bodies; reject a body with any unproved constructor. Cache only
completed proofs within one C generation, with an explicit visited set for
recursive graphs. Check mutually recursive types with an opaque edge in unit
controls so a partial traversal cannot poison the cache.

Require raw-interpreter/native agreement at O1/O2, exact slot-lookup savings,
shared-parent and shared-child aliases, wide counts, parent/child physical-free
order, repeated address reuse, uncounted/unmanaged values, arrays and views,
maps/sets, wrapped recursive data, and live/expired weak metadata. Mutating the
guard, a child drop, the parent free or release order must fail a native probe.
Run actual WASI count-table/storage controls and weak/task cancellation/error
coverage, plus the complete production ownership/reuse corpus.

Use merged #284 as the compiler reference. Independently reconstruct candidate
C from reference C using the selected destructor graph and exact weak-helper
body; changes outside the frozen final frees/comments fail the audit. Observed
O1/O2 service cases must save exactly one slot lookup and last-owner predicate
per selected final free, with unchanged retain/decrement, allocation request,
requested bytes, final/peak managed storage and output counts. Existing proved
frees occur in both variants and must be counted separately from the extension's
selected sites. HTTP request slopes must save exactly 120 rechecks per request,
with unchanged allocation slopes and no unexplained ownership/storage changes.

Reuse the [four-way timing protocol](proved-last-owner-free.md#ordinary-time-memory-and-compiler-cost):
reference/copy/candidate/copy, two warmups and sixteen rotated rounds, two
sessions per native host; reference-only 50 ms batch pilot from the fixed batch
list; minimum 5 ms and at most 2% copy-median spread. Service timing includes
construction, dispatch and cleanup; HTTP times its validated request loop
separately from startup/shutdown. No observers in ordinary timed programs.
Every qualified runtime ratio must be at most 1.02. To accept this optimization,
at least one service or HTTP input must take at least 1% less median time in
both sessions on both hosts, with all four comparisons qualified. Retain noisy
results as unresolved and every failure; do not repeat unchanged measurements
to obtain qualification or broaden the proof in response to a noisy result.

The strict memory gate is unchanged exact allocations and managed live/peak
storage. Process peak RSS remains diagnostic, not a new fine-memory acceptance.
Compiler C emission uses the same four-way/two-session protocol, 5% copy and
regression limits for elapsed time and process peak RSS. Record C compilation,
flags, text and stack usage. Native text may grow by at most 1% or 256 bytes,
whichever is larger; generated destructor frames may not grow. Require binary
alias inspection if optimization changes which frame symbols remain emitted.
Preserve the earlier RSS misses and noisy comparisons. Freeze collector source
before candidate measurement; all final delivery gates remain required.
