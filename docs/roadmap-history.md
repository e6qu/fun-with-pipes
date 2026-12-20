# Delivery history

A compact index of merged changes. [PLAN.md](../PLAN.md) lists unfinished tasks;
[the handoff](development-state.md) records current work. A merge, focused check
and complete platform validation are different events. Measurements retain their
original source and settings; old numbers are not measurements of current main.
The linked PRs, runs and data records supply the detailed evidence.
Commit/tree checks, archive hashes and individual gate IDs belong in those
records. This index explains what changed and which claims remain unproved.

Historical milestone codes refer to their original contracts, not current tasks.
[The current milestones](../PLAN.md#milestones) supersede those old queues.

## Direct stopping folds for service dispatch (PR #288)

[PR #288](https://github.com/e6qu/fun-with-pipes/pull/288) compiles early-stopping
list traversal directly instead of rebuilding general loop state and partial
callbacks at every step. Internal `list._fold-until` borrows the original
callback, seed and list for the whole call and gives the current state its own
owner, protected through failure and cancellation. Public types and pipe usage
are unchanged; unknown callbacks keep the same lifetime contract.

Against merged #287, every 4,096-message service comparison passes the frozen
25% target with [53–78% less total time](measurements/service-dispatch-2026-12-01/README.md).
One delivery makes 38.9% fewer allocation requests and 50.8% fewer cleanup
registrations with an unchanged managed peak. All RSS, managed-storage and
compiler comparisons pass. One small AMD64 and four ARM64 HTTP comparisons fail
copy qualification, so combined performance acceptance remains open and no HTTP
gain is claimed. Full delivery still takes 5.82–6.47× C time and 1.37–1.67×
Swift time; the peers use different queue layouts and synchronization.

All nine production jobs, documentation and the complete-log/native-artifact
audit pass before squash merge, and both post-merge runs on main pass.
[The delivery receipt](development-receipts-2026-12-01.md#pr-288-delivery)
records equal tested/merged trees and every run identity. The PR also delivers
the retained caller evidence from #287.

## Direct-caller lookup attribution (PR #287)

[PR #287](https://github.com/e6qu/fun-with-pipes/pull/287) attributes every
executed reference-count lookup to its direct caller. Sixty native service/HTTP
cases and eighteen controls pass, and all caller totals reconcile with the
global observer. Release and duplicate calls dominate; their no-slot outcomes
are 5.41–7.41% of large-service lookups and 24.55% in the 256-request HTTP case.
[The census](measurements/lookup-callers-2026-11-30/README.md) selects no
optimization, and its counts establish no elapsed-time gain.

All nine production jobs, documentation and the complete-log/native-artifact
audit pass; the tested and merged trees are equal.
[The preserved handoff](development-receipts-2026-12-01.md#merged-collector-and-remaining-acceptance)
records the run identities and the volatile-access correction to the collector.
Publication of the retained evidence followed in #288.

## Weak-metadata helper census (PR #286)

[PR #286](https://github.com/e6qu/fun-with-pipes/pull/286) separates helper-internal
checks from generated-parent destruction counts. Sixty native service/HTTP cases
and sixteen controls pass: weak metadata is finally freed once per service case,
and its helper is never called by the measured HTTP workload. This does not
justify a final-free optimization. Ordinary C/assembly, raw observations,
native audit receipts and complete logs remain reproducible through the
[permanent reader](measurements/runtime-helper-census-2026-11-30/README.md).

All nine production jobs, documentation and complete-log/native-artifact audit
pass before squash merge. [The delivery receipt](development-receipts-2026-11-30.md#pr-286-delivery)
records equal tested/merged trees and the successful retries of two interrupted
macOS jobs. The runtime and earlier performance/memory goals remain unchanged.

## Child-cleanup evidence and release controls (PR #285)

[PR #285](https://github.com/e6qu/fun-with-pipes/pull/285) extends native cleanup
regression coverage and supplies the Asyncify dependency for real WASI weak/task
checks. Its [structural optimization experiment](measurements/child-cleanup-rejected-2026-11-30/README.md)
passes focused correctness but fails ARM64 destructor-frame limits and the
cross-host benefit rule. The optimization is removed; production code retains
#284's accepted behavior. The current census, failed comparison, original setup
failures and noisy results remain reproducible.

All nine exact-head production jobs and documentation pass. The user merged
the PR; the subsequent complete-log/native-artifact audit passes all ten reports.
[Delivery receipts](development-receipts-2026-11-30.md#pr-285-delivery) verify equal
tested/merged trees and preserve the exact checks. Earlier memory and timing
goals remain open.

## Proved final release and exact allocator indexing (PR #284)

[PR #284](https://github.com/e6qu/fun-with-pipes/pull/284) omits repeated last-owner
checks in generated destructors without child calls, and uses the allocator's
existing exact reciprocal for small-object release. The [repaired comparison](measurements/proved-last-owner-repaired-2026-11-29/README.md)
passes all 32 qualified service timings and six HTTP timings; two HTTP cases
remain unqualified. The original regression and noisy comparisons are retained.
All nine final production jobs, documentation and complete-log audit pass before
squash merge; [receipts](development-receipts-2026-11-30.md) verify equal trees.

## Executed metadata lookup census (PR #283)

[PR #283](https://github.com/e6qu/fun-with-pipes/pull/283) retains the
[native census](measurements/reference-count-lookups-2026-11-29/README.md):
60 service/HTTP cases, eight controls and ordinary assembly reconstruct.
Logical lookup counts identify candidate costs without predicting a speedup.
The user merged the census as `b564657c2e1491dc7816099fd8b4e3f2203f09b8`.

## Current service CPU attribution (PR #282)

[PR #282](https://github.com/e6qu/fun-with-pipes/pull/282) records current
four-peer service costs after both lifetime-ownership improvements. All
[64 correctness cases and 32 profiles](measurements/service-cpu-current-2026-11-29/README.md)
reconstruct on native ARM64/AMD64. Count lookup accounts for 16.5–18.6% and
23.7–25.4% of leaf samples respectively; unknown work and erased phase boundaries
remain explicit. The export streams original-byte verification and retains the
initial extraction-limit failure without repeating measurements. All nine
production jobs, documentation and complete-log audit pass before squash merge.
This is current attribution and evidence validation, with no new speedup or
memory-acceptance claim.

## Charged-memory resolution (PR #281)

[PR #281](https://github.com/e6qu/fun-with-pipes/pull/281) adds bounded cgroup
observations and native failure controls. [All 416 corrected executions](measurements/charged-memory-2026-11-28/README.md)
reconstruct: both hosts qualify coarse calibration but fail fine calibration,
and none of the sixteen service host/cases qualifies for a fine-memory gate.
The initial 175 executions preserve both release-counter failures. All final
production, documentation and complete-log gates pass. The four original RSS
misses remain open; this is measurement qualification, not a runtime improvement.

## Executable RSS accounting (PR #280)

[PR #280](https://github.com/e6qu/fun-with-pipes/pull/280) follows the same
process through fork/exec/exit and compares its recorded high-water mark with
actual terminal page residency. [The 512-execution diagnostic](measurements/executable-rss-2026-11-28/README.md)
finds GNU time below terminal residency in 254/256 traced executions; ordinary
identical copies differ by over 5% in 42/128 pairs. All final gates pass. These
later observations do not explain or replace the original memory misses.

## Constructed-value lifetime protection and toolchain repairs (PR #278–279)

[PR #278](https://github.com/e6qu/fun-with-pipes/pull/278) completes checkout
recovery and ignore rules, fixes a Rust lint and selects the matching native
Windows AMD64 compiler/header pair. [PR #279](https://github.com/e6qu/fun-with-pipes/pull/279)
preserves enclosing resource protection through constructed values and known
partial captures. [Measurements](measurements/resource-value-costs-2026-11-27/README.md)
pass all 32 service timing comparisons, taking 5–16% less large-case time, and
all 64 repaired compiler-cost comparisons. Four process-RSS limits remain open.
Both PRs pass all final production, documentation and complete-log gates.
[Historical receipts](development-receipts-2026-11-28.md) preserve exact IDs,
initial failures and repairs, including the cached type-classification repair.

## Remaining resource-lifetime costs (PR #277)

[PR #277](https://github.com/e6qu/fun-with-pipes/pull/277) delivers diagnostic
compilers and retained native static/executed censuses without changing production
ownership. Plain fields account for only 1.35–1.70% of successful retains in the
large service cases. HTTP executed counts and callable-field/whole-frame work
remain to be attributed before selecting a worthwhile optimization.

[All nine production jobs](https://github.com/e6qu/fun-with-pipes/actions/runs/42837106816)
and [documentation](https://github.com/e6qu/fun-with-pipes/actions/runs/42837106970)
pass at `58038846d5e822d0b9f15a549a97bed12337dcc5`.
The [complete-log audit](https://github.com/e6qu/fun-with-pipes/actions/runs/46020511395)
completed after merge on November 27; all ten reports have no issues.
The [static census](measurements/resource-field-census-2026-11-10/README.md) and
[executed counts](measurements/resource-field-holds-2026-11-10/README.md) retain
their source and measurement limits; this delivery makes no speedup claim.

## Nested resource-owner borrowing (PR #276)

[PR #276](https://github.com/e6qu/fun-with-pipes/pull/276) removes duplicate lifetime
holds when an enclosing owner already protects an inner argument. Files still
close and weak references still expire at their original point. Qualified service
cases take 16–21% less time, with fewer cleanup registrations and actual count
updates; managed heap use is unchanged. The PR also fixes profiler decoding and
the memory diagnostic's environment/accounting scope.

[All final gates pass](measurements/nested-resource-final-gates-2026-11-10/README.md).
[Original measurements](measurements/nested-resource-time-2026-11-10/README.md)
retain one noisy runtime comparison, one noisy compiler comparison and four ARM64
RSS misses. Separate page snapshots do not explain those misses. All 34 sustained
HTTP trials pass with no request failures; this is not an HTTP speedup comparison.

## Borrowed compiler types (PR #275)

[PR #275](https://github.com/e6qu/fun-with-pipes/pull/275) removes repeated type-tree
copies while finding unresolved variables and applying substitutions. Inference,
diagnostics and generated C stay identical. Complete word-count compilation takes
11–14% less time and callback compilation 8–10% less, with essentially unchanged
peak process memory. [All final gates pass](measurements/compiler-borrowed-final-gates-2026-11-10/README.md).
[Four noisy AMD64 growth comparisons](measurements/compiler-type-time-2026-11-10/README.md)
leave full milestone 6 timing acceptance open.

## Application workflows and compiler costs (PR #274)

[PR #274](https://github.com/e6qu/fun-with-pipes/pull/274) adds opt-in compiler
phase reports and fixes independent generic uses hitting the recursion limit.
Complete numerical, word-counting and callback programs pass the documented tools;
sustained HTTP trials cover load, slow clients, cancellation and cleanup. A
Windows test now creates verified backpressure instead of assuming a large write
must block. [All final gates pass](measurements/application-final-gates-2026-11-10/README.md).

[The measurements](measurements/application-compiler-load-2026-11-10/README.md)
retain 48 qualifying compiler comparisons and 34 successful HTTP trials. Later
checking boundaries expose repeated library work; their reporter overhead is
unmeasured. Milestone 5 is delivered; earlier missed/noisy timing goals remain open.

## Ownership comparisons and parser input cleanup (PR #273)

[PR #273](https://github.com/e6qu/fun-with-pipes/pull/273) fixes an owning parser
entry releasing an input already consumed by its worker. Alias, error and
allocation-failure checks accompany the repair. It completes buffer, returned
function, weak-registration and parser comparisons with C/Rust/Swift.
[All final delivery gates and the complete-log audit pass](measurements/ownership-peer-final-gates-2026-11-09/README.md).

The [measurements](measurements/ownership-peers.md) separate actual allocation
events, allocator slots, process memory and phase timings. They expose a large
remaining callback-service gap: 18.65–20.23 times C's time and 5.12–6.70 times
Swift's for the 4,096-message case. Different representations and queues matter;
these are not isolated ARC costs. Original noisy or missed timing results remain
open.

## Known array callbacks and structured gradients (PR #272)

[PR #272](https://github.com/e6qu/fun-with-pipes/pull/272) removes temporary
numeric inputs from known array callbacks using bounded specialization.
[All delivery gates pass](measurements/structured-callback-delivery-2026-11-09/README.md).
The three objective shapes retain general gradients, nested AD and F128 coverage;
no new public structured-gradient wrapper was needed. Large ARM64 cases use
85–91% less computation, with fewer allocations and unchanged peak managed bytes.
[AMD64 timing acceptance stays open](measurements/structured-array-callbacks-2026-11-08/README.md).

## Runtime scalar captures and empty array owners (PR #271)

[PR #271](https://github.com/e6qu/fun-with-pipes/pull/271) reuses dead input arrays
through known map callbacks with runtime scalar captures. Captures evaluate once;
shared nonempty inputs and views preserve their values. Empty ordinary arrays
transfer unchanged, including shared empty arrays.
[All delivery gates pass](measurements/captured-map-delivery-2026-11-08/README.md).
The two largest applications take 84–94% less computation and request 199 fewer
arrays per 199 updates. Noise leaves combined timing acceptance open; remaining
loop boxes and retains are explicit in [the results](measurements/captured-map-repaired-2026-11-08/README.md).

## Fresh F64 stores and roadmap refresh (PR #270)

[PR #270](https://github.com/e6qu/fun-with-pipes/pull/270) removes redundant checks
from newly allocated F64 output stores and refreshes the roadmap, documentation
and 24 tutorials. [All delivery gates pass](measurements/fresh-array-delivery-2026-11-08/README.md).
Large-array computation takes 26–31% less time on ARM64; allocations and peak
managed storage are unchanged. [AMD64 timing acceptance remains open](measurements/fresh-array-costs-2026-11-08/README.md).
The merge does not complete milestone 1.

## Computed numeric inputs (PR #269)

[PR #269](https://github.com/e6qu/fun-with-pipes/pull/269) passes computed numeric
record fields directly to proved internal calls, preserving evaluation and trap
order. [All delivery gates pass](measurements/computed-numeric-delivery-2026-11-08/README.md).
The largest local-derivative process removes 407,552 temporary allocations.
Qualified long solves take 48–65% less time than ordinary reverse AD, but the
largest remains 4.2–5.7 times handwritten C. One runtime and two compiler timing
controls remain inconclusive. [Measurements](measurements/computed-numeric-time-2026-11-07/README.md).

## Tape operation records and measurements (PRs #267–268)

[PR #267](https://github.com/e6qu/fun-with-pipes/pull/267) stores each numeric
derivative operation in one 24-byte record, replacing separate parent/weight
buffers. It reduces growth requests without changing the derivative calculation.
[PR #268](https://github.com/e6qu/fun-with-pipes/pull/268) completes the comparisons:
all 32 long-case targets miss the required 5% gain. ARM64 improves 0.7–3.6%;
AMD64 ranges from 2.9% faster to 1.4% slower. Compiler-cost limits pass.
[Results](measurements/tape-record-results.md) retain every original outcome.
Both [#267](measurements/tape-record-delivery-2026-11-07/README.md) and
[#268](measurements/tape-record-delivery-2026-11-07/followup-268/README.md) pass
all nine production jobs, documentation and complete audits.

## Shared tape access and approved hosts (PRs #265–266)

[PR #265](https://github.com/e6qu/fun-with-pipes/pull/265) shares validated tape
access across selected numeric calls, maps and folds. Allocation and live storage
are unchanged. [PR #266](https://github.com/e6qu/fun-with-pipes/pull/266) records
the approved AMD EPYC models and completes the previously unstarted sessions.
Thirty of 32 long-case speed targets remain unmet; two small cases regress and
one copy comparison is inconclusive. [Measurements](measurements/recording-context-time-2026-11-06/README.md)
keep different CPUs separate. [Both deliveries pass their production gates](measurements/recording-context-delivery-2026-11-06/README.md).

## Checked capacity calls (PR #264)

[PR #264](https://github.com/e6qu/fun-with-pipes/pull/264) keeps tape capacity
checks at the caller and shares the unchanged growth body. All nine production
jobs, documentation and complete audits pass. [Delivery records](measurements/recording-capacity-delivery-2026-11-06/README.md)
verify merge `d992a573` against the tested tree and its one-line squash message.

Long solves improve 1.86–14.02%; 17/32 meet 5%. Fifteen speed targets and one
AMD64 copy control remain open. Allocation, validation, live storage and maximum
reported frames are unchanged; all 14 compiler comparisons pass. The group also
repairs exact reference-patch validation when Git and difflib align repeated
braces differently, with all 116 measurement-tool controls passing.

## Checked scalar append inlining (PR #263)

[PR #263](https://github.com/e6qu/fun-with-pipes/pull/263) places the existing
checked derivative append body at its call sites. Allocation, validation and
cleanup stay unchanged. All nine production jobs, documentation and complete
artifact/log audits pass. [Delivery records](measurements/recording-inline-delivery-2026-11-06/README.md)
verify merge `53bd2d78` against the tested tree and one-line squash message.

Long measured solves use 2.26–8.12% less elapsed time; 13/32 meet the 5% target.
The other 19 targets and one inconclusive compiler-time copy control remain open.
Small-case/copy limits pass. Allocation and live-storage counts are unchanged;
maximum reported frame growth is 16 bytes on ARM64 and zero on AMD64.

## Validated tape lookup reuse (PR #262)

[PR #262](https://github.com/e6qu/fun-with-pipes/pull/262) reuses a validated tape
pointer inside proved numeric workers. Lookup counts fall eight to three per
pair/update; parent/capacity checks, allocation and live storage stay unchanged.
All nine production jobs, docs and full artifact audits pass.
[Delivery records](measurements/recording-lookup-delivery-2026-11-06/README.md)
verify merge `9a9dc49c` against the tested tree and one-line squash message.

All 32 long-case speed targets remain unmet, and one compiler-time copy control
is inconclusive. AMD64 current-result cases slow by 1.13–3.90%; this is a verified
work reduction, not a general speed improvement. Original samples remain intact.

## Exact scalar constants (PR #261)

[PR #261](https://github.com/e6qu/fun-with-pipes/pull/261) replaces proved immediate
constants and aliases with exact bits instead of lazy-cache reads. Effects, traps,
owned values and unproved bodies retain their behavior. All final platform jobs,
docs and artifact audits pass; [delivery records](measurements/scalar-constant-delivery-2026-11-05/README.md)
verify merge `2e6e09f5` and its identical tested tree.

Long derivative solves improve by 1.7–6.3%, with unchanged measured allocation,
work and stack costs. Compiler-cost limits pass. The [runtime report](measurements/scalar-constant-time-2026-11-05/README.md)
retains 27 missed 5% targets; no unchanged timing was rerun for a pass.

## Private pair-buffer reuse (PR #260)

[PR #260](https://github.com/e6qu/fun-with-pipes/pull/260) passes all nine production jobs, documentation
and complete log audits. [Delivery records](measurements/packed-pair-delivery-2026-11-05/README.md)
retain the exact tested and merged sources.

A private neighboring-pair buffer now reuses its consumed input allocation and
keeps one cleanup owner. Shared/public inputs remain immutable. For a fresh solve
with 129 coordinates and 199 updates, requests fall from 727 to 528; peak managed
storage falls from 9,248 to 7,200 bytes. Final managed/raw storage is zero.
The cleanup repair removes the observed extra stack cost. Compiler-cost limits
pass; [runtime evidence](measurements/packed-pair-cleanup-time-2026-11-05/README.md)
retains 34 timing misses. Allocation reductions do not prove faster execution,
lower process RAM or parity with the manual-gradient C/Rust programs.

## Gradient-call storage (PR #259)

[PR #259](https://github.com/e6qu/fun-with-pipes/pull/259) passes all nine production jobs, documentation
and complete log audits. [Delivery records](measurements/gradient-call-delivery-2026-11-05.json)
retain the exact tested and merged sources.

Scoped gradient calls borrow read-only inputs; numeric folds pass fields directly;
backward propagation accepts one explicit root seed; exclusive derivative arrays
supply coordinate scratch. Fresh 129/199 solves use 727 requests instead of 2,121,
with 230,864 fewer requested bytes and 398 fewer retains. Final managed/raw storage
is zero. [Runtime evidence](measurements/gradient-call-time-2026-11-05/README.md)
retains 17 missed limits: 16 larger cases miss 5%, and one AMD64 zero-update case
slows 2.1822%. Three-coordinate long solves improve 14.3–25.2%; RSS is mixed.
These results do not settle earlier timing goals or establish C/Rust parity.

## Consumed numeric storage (PR #258)

[PR #258](https://github.com/e6qu/fun-with-pipes/pull/258) passes all nine production jobs, documentation
and complete log audits. [Delivery records](measurements/owned-numeric-checks-2026-11-05/platforms/final-gates.json)
retain the exact tested and merged sources.

Private numeric maps now reuse exclusive arrays. Coordinate updates reuse the
exclusive list prefix after callbacks finish; shared suffixes and views preserve
aliases. [The repaired identity-array test](measurements/owned-numeric-ci-repair-2026-11-05/README.md)
checks this independent ownership path instead of requiring a needless allocation.
All six old failed jobs had that same assertion; full/target audits found no other
failure. Expanded focused checks pass on both GCC architectures and Clang ARM64.

The [census](measurements/owned-numeric-census-2026-11-05/README.md) confirms 25,741
fewer requests and 819,968 fewer requested bytes per 129-coordinate/199-update
solve. Retain counts and raw tape storage are unchanged. [Compiler-cost limits](measurements/owned-numeric-analysis-2026-11-05/README.md)
pass. [Long solves](measurements/owned-numeric-time-2026-11-05/README.md) take
3.36–10.50% less time; four AMD64 5% targets remain missed. Process RAM does not
consistently fall. C/Rust manual gradients do different work; their ratios do not
isolate language overhead. No unchanged timing was repeated.

## Packed derivative inputs (PR #257)

[PR #257](https://github.com/e6qu/fun-with-pipes/pull/257) passes all nine production jobs, documentation
and complete log audits. [Delivery records](measurements/packed-input-checks-2026-11-04/platforms/final-gates.json)
retain the exact tested and merged sources.

Known objectives can now use one private buffer for input records and their
numeric tape IDs. Overlapping neighboring reads borrow that buffer; public lists
stay immutable. Construction, mapping and folding remain ordered eager stages.
[Native checks](measurements/packed-input-checks-2026-11-04/README.md) cover aliases,
failure/cancellation, floating-point bits and broken cleanup/count controls.

[Compiler costs](measurements/packed-input-analysis-2026-11-04/README.md) pass both
architectures. [Runtime comparisons](measurements/packed-input-time-2026-11-04/README.md)
save 51,541 allocation requests and 597 retains per 129-coordinate/199-update
solve; peak managed storage falls from 19,360 to 15,232 bytes. Qualified longer
solves take 14.5–23.1% less time. Three AMD64 timing limits remain open; process
RAM does not consistently fall. Faster than the same-source reference does not
establish parity with manual-gradient C/Rust.

The measurement source keeps immutable tag `roadmap/packed-input-measurement-2026-11-04`.
No completed timing was repeated.

## Matched optional results (PR #256)

[PR #256](https://github.com/e6qu/fun-with-pipes/pull/256) passes all nine production jobs, documentation
and complete log audits. [Delivery records](measurements/matched-option-fields-2026-11-04/platforms/final-gates.json)
retain the exact tested and merged sources.

For this expression, the selected native match receives the tag and `20` directly:

```fwp
[10, 20, 30] | nth 1 | match
    Some value -> value + 1
    None -> 0
```

It avoids allocating
`Some 20`. The result is `21`. List `last` and internal final-iteration results
use the same rule; whole-value results keep their storage. Borrowed reads acquire
the selected owner, while iteration moves its owner. macOS log publication gets
one explicit upload retry; tests are not retried or ignored.

[Three-host cleanup controls](measurements/matched-option-fields-2026-11-04/README.md),
[compiler costs](measurements/matched-option-analysis-2026-11-04/README.md) and
[four runtime sessions](measurements/matched-option-time-2026-11-04/README.md)
pass their frozen limits. Each history solve saves one request, 16 requested bytes
and one retain; peak storage is unchanged. Some larger timings are up to 1.95%
slower, within the 2% limit; maximum frame growth is 16 bytes. No general speedup
is claimed. Rejected hosts and the first fixture failure remain recorded.

Original preparation history remains at immutable
`roadmap/matched-option-pre-delivery-2026-11-04`; measurement source `82963531`
keeps its original tag. No completed timing was repeated.

## Final iteration values without histories (PR #255)

[PR #255](https://github.com/e6qu/fun-with-pipes/pull/255) passes all nine production jobs, documentation
and complete log audits. [Delivery records](measurements/final-iteration-storage-2026-11-03/platforms/final-gates.json)
retain the exact tested and merged sources.

Ordinary `last` walks directly to the final list node. Eligible numeric
`iterate … | last` keeps only the current value. Shared histories and resource
states retain their ordinary behavior. The largest measured history solve uses
97.7% less peak managed storage and runs 5.1–5.9% faster; each 199-update solve
saves 400 allocations and 399 retains. Six runtime misses and one noisy compiler
comparison remain open. [Native checks](measurements/final-iteration-storage-2026-11-03/README.md),
[runtime results](measurements/final-iteration-time-2026-11-04/README.md) and
[compiler costs](measurements/final-iteration-analysis-2026-11-04/README.md)
retain their separate references and outcomes.

Intel macOS's original upload failed with a DNS error after all tests passed.
Only that job was retried; its 131 target logs and full log pass audit. Both
attempts remain recorded. Duplicate same-tree main runs `41821619651` and
`41821619512` were cancelled after verifying no failed steps.

## Float bits and identity array maps (PR #254)

[PR #254](https://github.com/e6qu/fun-with-pipes/pull/254) passes all nine production jobs, documentation
and complete log audits. [Delivery records](measurements/scalar-array-identities-2026-11-03/platforms/final-gates.json)
retain the exact tested and merged sources.

Same-type conversion preserves all bits in five float formats. Exact F64 identity
maps transfer their array owner, avoiding one allocation per selected update.
Returning a slice can keep its larger backing buffer alive. The largest gradient
solve requests 206,960 fewer bytes; ARC and peak storage are unchanged. All 32
required speed gains remain missed. [Correctness and storage](measurements/scalar-array-identities-2026-11-03/README.md),
[compiler costs](measurements/scalar-array-identity-analysis-2026-11-03/README.md)
and [complete timings](measurements/scalar-array-identity-time-2026-11-03/README.md).

Windows probe stream setup was repaired without weakening byte checks. Intel
macOS's upload-only DNS failure passed on retry; both attempts remain recorded.
Duplicate same-tree main jobs were cancelled while queued, with no failed steps.

## Direct scalar array calls (PR #253)

[PR #253](https://github.com/e6qu/fun-with-pipes/pull/253) passes all nine production jobs, documentation
and complete log audits. [Delivery records](measurements/direct-array-callbacks-2026-11-03/platforms/final-gates.json)
retain the exact tested and merged sources.

Selected numeric `array.map` calls invoke their known scalar callback directly,
removing generic dispatch while keeping an independent result array. Native
checks preserve aliases, effects, traps and partial-result cleanup. Allocation
and ARC profiles are unchanged. Larger cases improve by 4.8–5.2% on ARM64 and
5.5–8.1% on AMD64, but sixteen speed targets and one noisy comparison remain open.
AMD64 current-only RSS observations rise 6–14%.
[Correctness and repairs](measurements/direct-array-callbacks-2026-11-03/README.md),
[compiler costs](measurements/direct-array-analysis-2026-11-03/README.md) and
[all original runtime sessions](measurements/direct-array-time-2026-11-03/README.md)
retain those limits. No completed timing was repeated.

## Private gradient arrays (PR #252)

[PR #252](https://github.com/e6qu/fun-with-pipes/pull/252) passes all nine production jobs, documentation
and complete log audits. [Delivery records](measurements/gradient-array-storage-2026-11-03/platforms/final-gates.json)
retain the exact tested and merged sources.

Private derivatives remain arrays through map/zip; public gradient APIs still
return lists. The largest solve saves 25,472 allocation requests and 409,144
requested bytes. Retains, peak managed storage and final zero storage are
unchanged. All 32 required 5% timing gains remain open; AMD64 current-only
whole-process RSS rises about 9%. [Counts and cleanup](measurements/gradient-array-storage-2026-11-03/README.md),
[compiler costs](measurements/gradient-array-analysis-2026-11-03/README.md) and
[every timing result](measurements/gradient-array-time-2026-11-03/README.md)
keep reductions separate from unresolved speed goals.

## Direct private range indices (PR #251)

[PR #251](https://github.com/e6qu/fun-with-pipes/pull/251) passes all nine production jobs, documentation
and complete log audits. [Delivery records](measurements/range-zip-storage-2026-11-03/platforms/final-gates.json)
retain the exact tested and merged sources.

A private integer range supplies indices directly to zip instead of allocating
a list. The largest solve saves 25,870 requests and 823,064 requested bytes;
peak managed storage falls from 17,824 to 14,976 bytes. Four runtime sessions
show 7.1–10.0% less time for larger cases; small-case speed goals remain open.
[Storage and cleanup](measurements/range-zip-storage-2026-11-03/README.md),
[compiler costs](measurements/range-zip-analysis-2026-11-03/README.md) and
[timings with every missed limit](measurements/range-zip-time-2026-11-03/README.md)
retain the comparison boundaries and failed first attempt.

## Temporary scalar map buffers (PR #250)

[PR #250](https://github.com/e6qu/fun-with-pipes/pull/250) merged November 3 as
`a8a5568d5c1ee791f872de382c6d7e850cec09df`. Its tree equals focused-tested
`da510f18b089c3db5527466b349fec0f2f3ee9ef` (`ec6935165379492d07cb236d0f8f05a75f8b6fd9`).
The user merged before runtime/compiler measurements and the full platform matrix.
The squash message is one line, without body or trailers.

The private adjustment list becomes one numeric buffer, consumed directly by
zip-with after all map callbacks finish. Both native Linux hosts pass 11 unit
and 33 GCC/Clang integration test executions, 48 allocation observations and
all observer controls. Largest-solve savings are 25,870 allocations and 823,064
requested bytes; retains and peak managed storage do not change. These savings
establish no elapsed-speed claim. [Evidence and original failure](measurements/temporary-list-storage-2026-11-03/README.md).

A unit-test helper name and four workflow steps that hid test failures behind
`tee` were repaired. Both attempts' logs remain available. Production run
`41591834975` now passes all nine jobs, and documentation passes; every full
and target log is audited. [Exact-source gate records](measurements/temporary-list-storage-2026-11-03/platforms/final-gates.json). [Compiler costs](measurements/scalar-map-zip-analysis-2026-11-03/README.md)
pass. [Four completed runtime sessions](measurements/scalar-map-zip-time-2026-11-03/README.md)
show about 7–8.5% less time on larger cases, while small-case speed goals and
ARM64 zero-update regression limits remain open. All raw audits are complete.

## Numeric callback owner transfers (PR #249)

[PR #249](https://github.com/e6qu/fun-with-pipes/pull/249) passes all nine production jobs, documentation
and complete log audits. [Delivery records](measurements/callback-owners-2026-11-03/final-gates.json)
retain the exact tested and merged sources.

Complete-field moves and numeric callback inputs remove unnecessary owners.
The largest saved solve drops from 77,411 to 995 retains, with unchanged allocation
traffic and peak managed storage. Complete solves take 5.2–6.4% less time in the
largest cases; smaller-case speed/noise goals stay open. The numeric-input pass's
compiler-cost comparison passes its time/RSS limits.
[Results, comparison boundaries and failures](measurements/derivative-owner-transfers.md).

The original matrix's only failures were a unit-test box-allocation lint. The
repair reuses the box and includes library tests in the early all-target lint.
Both attempts' complete logs are retained. Duplicate same-tree main runs
`41569903194` and `41569903295` were cancelled after squash verification.

## Packed temporary numeric records (PR #248)

[PR #248](https://github.com/e6qu/fun-with-pipes/pull/248) passes all nine production jobs, documentation
and complete log audits. [Delivery records](measurements/derivative-temporary-storage-2026-11-02/final-gates.json)
retain the exact tested and merged sources.

A sole-use mapped numeric-record list now uses one temporary word buffer, keeping
map/seed/fold order and callback owners. The largest measured solve uses 51,143
fewer managed allocations and 4,064 fewer peak managed bytes. All 96 counts,
GCC/Clang failure/cancellation controls and deliberately broken cleanup controls
pass. [Four timing sessions](measurements/derivative-temporary-storage-2026-11-02/timing.md)
show 5.1–14.2% less time for cases with at least 199 updates. One AMD64 zero-update
history case remains 2.024% slower against a 2% limit; that goal and D2 stay open.

An obsolete reference test was repaired by pinning its historical sources and
checking unrelated current changes separately. Documentation's first repaired-head
attempt completed all checks but timed out during runner finalization; its
same-head retry passed. Both records remain in the verification report.

## Benchmark driver comparison (PR #247)

[PR #247](https://github.com/e6qu/fun-with-pipes/pull/247) merged November 2 as
`389337b9495f8fc2c4343339765707c4503b9984`. All nine
[production jobs](https://github.com/e6qu/fun-with-pipes/actions/runs/41497408964)
and [documentation](https://github.com/e6qu/fun-with-pipes/actions/runs/41497408857)
pass at `bb2e5b29fa6f53b3f187c3fba3fd15d38ff4085b`; every job and target log was
audited. The last ARM64 ownership job passed all 126 targets and 85 corpus
programs after two attempts received no hosted runner. Its only diagnostic was
an already-installed OpenSSL notice. The squash preserves tested tree
`67b81e49e36d5390d54c70425ff9f709569f0506` and an exact 50-character single-line
message without body/trailers. Duplicate same-tree main runs `41521347856` and
`41521347736` were cancelled.

The [three-driver comparison](measurements/array-observations-2026-11-02/README.md)
separates extra observations from the complete preparation-capable driver. It
retains all 96 measured combinations, thirteen small-AMD64 copy failures and
four rejected hosts. The zero-preparation driver improves large-AMD64 consumption
by 3.3–4.4% while increasing total work by 7.7–9.8%; this does not justify a runtime
change. The diagnostic is complete; original timing goals remain open.

## Array preparation diagnostic (PR #246)

[PR #246](https://github.com/e6qu/fun-with-pipes/pull/246) merged November 2 as
`7e48e438d3b78ea357017a0cd1adae26a85fb0a0`. All nine
[production jobs](https://github.com/e6qu/fun-with-pipes/actions/runs/41478753238)
and [documentation](https://github.com/e6qu/fun-with-pipes/actions/runs/41478745298)
pass at `44626348b71bf3af1aa16030aae1e7976cb26c37`; full job and target logs were
audited. The squash preserves tested tree `dd953092b6d9c0945ef1fc687220efa2a2939326`
and a verified 61-character message with no body/trailers. Duplicate same-tree
main runs `41495751007` and `41495750634` were cancelled.

[Four audited sessions](measurements/array-consumption-2026-11-02/README.md)
compare explicit zero/1,024 preparation reductions. Preparation moves page-fault
work outside timing and narrows some copy differences; it does not resolve the
original AMD64 consumption regression. All failed limits, seven rejected hosts
and the repaired pre-timing counter expectation remain recorded. The subsequent
[three-driver comparison](measurements/array-observations-2026-11-02/README.md)
separates observations from preparation-driver changes. No production runtime
change or new timing acceptance follows from either diagnostic.

## Direct numeric array callbacks (PR #245)

[PR #245](https://github.com/e6qu/fun-with-pipes/pull/245) merged November 2 as
`c43f05c22ed36277b491490b7d9e222dfd0af025`. All nine
[production jobs](https://github.com/e6qu/fun-with-pipes/actions/runs/41454128868)
and [documentation](https://github.com/e6qu/fun-with-pipes/actions/runs/41453962382)
pass on `d53fb07a639214739d7648fcd1dd2a022d9b8e10`; every completed job and target
log was audited. The squash preserves tested tree
`8afd90bbf1d2ef120262428b8c23257653df988b` and a verified one-line message with
no body/trailers. Duplicate main runs `41471361931` and `41471361814` were cancelled.

Known numeric captures now use the existing direct array-callback path. Capture
evaluation, checked failures, reuse and partial-array cleanup remain covered.
[Paired measurements](measurements/scalar-array-captures-2026-11-02/README.md)
show 84.5–84.9% less construction time and 81.2–81.6% less total time on ARM64,
with unchanged managed storage. AMD64 retains four consumption and four copy
failures. The accepted delivery keeps verified reductions and ARM64 gains while
leaving those original goals open. [Sample analysis](measurements/array-sample-positions.md)
and the [preparation diagnostic](measurements/array-consumption-setup.md) address
that next question; they do not retroactively change acceptance.

## Paired matrix columns (PR #244)

[PR #244](https://github.com/e6qu/fun-with-pipes/pull/244) merged November 2 as
`e70f0e2d30112df0c7ee0912a77bac251092a539`. All nine
[production jobs](https://github.com/e6qu/fun-with-pipes/actions/runs/41425537461)
and [documentation](https://github.com/e6qu/fun-with-pipes/actions/runs/41425537447)
pass on `555c4981695f4819586ef0a57114a36c2c9476ef`; every completed job and target
log was audited. The merge preserves the tested tree
`286c84de162f156d12f0a3a1c06feb27c3d0f9be` and a single-line message with no body
or trailers. Identical-tree main runs `41439408420` and `41439408188` were cancelled.

The [paired-column loop](measurements/matrix-calculation-costs.md) preserves
arithmetic order, aliasing, shapes and cancellation cleanup. Qualified cases take
about 33% less calculation time on ARM64 and 31% less for large AMD64. Managed
storage is unchanged; the worker uses 48 extra stack bytes and 128/320 extra code
bytes on ARM64/AMD64. Six small-AMD64 copy limits remain unmet. Source/diagnostic,
safety and timing evidence—including rejected hosts—remain linked in the report.

## Current numerical costs (PR #243)

[PR #243](https://github.com/e6qu/fun-with-pipes/pull/243) merged November 2 as
`ea9938debef5cc75d53edb8ca427b49f2513bea3`. All nine
[production jobs](https://github.com/e6qu/fun-with-pipes/actions/runs/41412228669)
and [documentation](https://github.com/e6qu/fun-with-pipes/actions/runs/41411731331)
pass on `ea976b7e19c26c5be0ad9e748e284cc97a269379`; all job/target diagnostics
were audited. The merge has the same tree, `d2c202d8cca7a9e4fc880a443ee0cf7cc9e6135a`,
and a verified single-line message with no body or trailers. Duplicate same-tree
main runs `41425026087` and `41425026016` were cancelled.

The [comparison](measurements/current-kernel-costs.md) measures current fwp,
a same-source representation reference, C and Rust. It separates calculation
from C-driver construction and cleanup. It identifies matrix calculation and
array construction costs; failed timing controls remain visible. This PR changes
measurement tools, evidence and plans, without a production runtime change.

## Numeric callbacks and inline cleanup (PR #242)

[PR #242](https://github.com/e6qu/fun-with-pipes/pull/242) merged November 2 as
`10b9bbff10afd97cb6ce653b1bf9c4aaea5f2531`. All nine
[production jobs](https://github.com/e6qu/fun-with-pipes/actions/runs/41399968432)
and [documentation](https://github.com/e6qu/fun-with-pipes/actions/runs/41399968400)
pass on `f411df1f402c0f51f3fab8276edd43661f738299`. Every completed target log and
compiler diagnostic was audited. The merge has the tested tree
`b78915ffcebb708a25dbd04f563cb29b36ed31bd` and a verified 58-character single-line
message without body or trailers.

[Numeric record bindings](measurements/numeric-callback-bindings.md) expose known
callbacks to direct-call/fold optimization while preserving binding and failure
order. The same PR repairs inline collection/array/state callback cleanup: caller
owners are protected before work can fail. Captured-data leak controls now return
to zero. C probe roots, deadline-test startup and historical reference audits were
also repaired; earlier failures remain documented. No new elapsed-time claim.

The duplicate merge-tree production/documentation runs `41411454983` and
`41411455244` were cancelled while queued after verifying tree equality.
This restores a fully verified delivery after #240/#241's early merges.

## Numeric fold verification and handler specialization (PR #241)

[PR #241](https://github.com/e6qu/fun-with-pipes/pull/241) merged November 2 as
`81aed372`, retaining the reported improvements with unmet limits open. Its tree
matches head `45af930e`; the squash message is one line with no body/trailers.
Known callbacks inside `attempt` specialize without moving captures inside the
handler. Repaired cleanup probes and all 39 focused tests pass on each of three
native GCC/Clang hosts. Documentation `41375291046` passes.

The [measurements](measurements/derivative-record-folds.md) verify 25,273 fewer
allocations and 25,472 fewer effective retains in the largest single solve,
unchanged peak managed storage, and 5.8–7.8% faster larger solves. Sixteen speed
limits, one timing-noise limit and 15 ARM64 code-growth limits remain unmet.
No completed noisy timing was repeated. D2 and prior limits remain open.

Full production run `41385349559` subsequently exposed missing C-harness roots
and a callback-unwind leak: inline work ran before caller cleanup was installed.
[PR #242's repair](measurements/numeric-callback-bindings.md#cleanup-repair-found-by-full-ci)
keeps the original failures and adds collection/array/state regression coverage.
Duplicate merge-tree run `41385360274` was cancelled while queued after checking
tree equality. #241 is not a fully verified platform delivery.

## Numeric record fold implementation (PR #240)

[PR #240](https://github.com/e6qu/fun-with-pipes/pull/240) merged November 2 as
`5fbd6bea`, before full validation. It keeps eligible left-fold accumulators in
local numeric fields and supplies exact-reference measurement tools. Initial
GCC ARM64/AMD64 and Clang ARM64 runs pass allocation/release controls, but the
semantic fixture did not exercise the selected worker shape. The follow-up
repairs that coverage and completes unwind, performance and production checks.
This is an implementation record, not a verified performance result; see the
[requirements](measurements/derivative-record-folds.md) and [#242 repair](#numeric-callbacks-and-inline-cleanup-pr-242).

## Numeric record zip/map fusion (PR #239)

[PR #239](https://github.com/e6qu/fun-with-pipes/pull/239) removes temporary zipped
pairs of flat numeric records, including derivative values. For 129 coordinates
and 199 updates it saves 51,143 allocation requests and 76,416 retains; peak
managed storage falls from 25,952 to 21,888 bytes. Larger cases use 5.4–15.6%
less elapsed time. The user approved retaining these reductions with all ten
failed timing limits open, including both AMD64 zero-update regressions.
[The report](measurements/derivative-forward-costs.md) retains the frozen limits,
four audited sessions and GCC investigation; D2 remains open.

All nine [production jobs](https://github.com/e6qu/fun-with-pipes/actions/runs/41342124001)
and [documentation](https://github.com/e6qu/fun-with-pipes/actions/runs/41342116834)
pass on `9e326ce8db9ba5d0b404c1d9b77641c9e51fd484`; all completed logs were audited.
Squash merge `1f35824928abc2d468a469c03622f095ce2a4742` has the identical tree
`bfb2698617f71c9c64a6426de72e944634cefa6c` and a verified one-line message without
body or trailers. All six packaged compilers/programs execute on native hosts
outside the checkout. This verifies delivery, not the unmet timing requirements.
Redundant post-merge matrix `41351222101` was cancelled after the identical-tree
check, with no failed steps.

## Direct derivative recording (PR #238)

[PR #238](https://github.com/e6qu/fun-with-pipes/pull/238) passes recording arguments
directly and moves typed weight owners into the tape. It also preserves checked
tuple types through destructuring/inlining. [The report](measurements/derivative-recording-moves.md)
retains the count and cleanup proofs, a rejected arithmetic-helper allocation
regression, its repair, and the AMD64 O2 static-frame increase. No speedup is claimed.

All nine [production jobs](https://github.com/e6qu/fun-with-pipes/actions/runs/41308228518)
and [documentation](https://github.com/e6qu/fun-with-pipes/actions/runs/41308192400)
pass on `c5e29fe92df9250dd81ebb033f7511d5a26732e5`; every completed log was audited.
Squash merge `c124d0c8f13373b0ee11c58d685d850b1b9a5a08` has the identical tree
`04b9d0704938621f56c7d122ca83fdfed15317df` and a verified one-line message without
body or trailers. Redundant post-merge production run `41317561459` was cancelled
with no failed steps after the tree check. D2/N1/N2 timing acceptance remains open.

## Typed derivative owners and documentation (PR #237)

Typed F128/nested recording borrows temporary outer records. Adjoint slots borrow
the tape-owned zero; owned input results move into list cells with failure cleanup.
The [focused report](measurements/typed-derivative-owners.md) preserves counted
savings, alias/failure controls, native images and frame reports. No timing gain
is claimed. All 24 tutorials gained worked traces, all 28 library introductions
were revised, and the guides explain local bindings, tapes and measurements.

All nine [production jobs](https://github.com/e6qu/fun-with-pipes/actions/runs/41292025233)
and [documentation](https://github.com/e6qu/fun-with-pipes/actions/runs/41292025256)
pass on `7590f36b770690cc9df730246b4ef614077e2edd`; completed logs were audited.
Merge `94abb83cb33cb52bdcafb19c67c855cf9007059f` has the same tree
`7d86145d9038ccea1b07e7ab719cf8490abf6da8`. Its verified squash message is one
line without body or trailers. Original numerical timing requirements remain open.

## Local names and allocation optimizations (PR #236)

[PR #236](https://github.com/e6qu/fun-with-pipes/pull/236) delivered immutable `let`,
`fn`, named match patterns, destructuring and field shorthand across inference,
macros, formatting, editor/debugger support, REPL and notebooks. Selected named
calls, owner loops, direct records and collection pipelines avoid temporary
storage/count operations. Numeric array traversal also removes an intermediate
gradient list. Tutorials and compiler guides explain the semantics and limits.

All nine [production jobs](https://github.com/e6qu/fun-with-pipes/actions/runs/41272009971)
and [documentation](https://github.com/e6qu/fun-with-pipes/actions/runs/41271982217)
pass on `f89ef8a597d9ba64b0b0de165e7c21cc9f787494`, with complete log audits.
Merge `658123c7c09aa8991ca69cbb82643e68244edc95` has the same tree
`3ea5adc038b819c9a6e5b722d0dd41ca4437485f`. The squash message is one 68-character
line with no body/trailers. This closes the batch's ten integration steps.

CI repairs preserve staged public calls and saved REPL functions, restore eligible
iterator/vector specialization, target the actual fold leak-control accumulator,
and explicitly test WASI fixed captures with stack promotion both off and on.
Both Linux hosts pass all 257 integration targets, including 21 WASI tests;
macOS and Windows execute natively on both architectures.

[Array traversal measurements](measurements/array-list-traversal.md) retain proven
allocation savings and the failed 2% identical-copy timing control. Original
D2/N1/N2 speed goals and Xeon closure regressions remain open. [Swift allocation
profiles](measurements/swift-allocations.md) preserve their accounting limits.
No universal zero-cost or C/Rust-parity claim follows from these selected results.

## Closures and peer measurements (PR #235)

[PR #235](https://github.com/e6qu/fun-with-pipes/pull/235) measures construction,
invocation and release against Swift, C and Rust. It retains the original three
AMD64 construction regressions, passing RAM limits and later inconclusive timing
controls. A different CPU or a faster noisy sample does not settle those failures.
[The phase report](measurements/callable-phases.md) contains the sources, raw
archives, work counts and limits. Later [allocation profiles](measurements/swift-allocations.md)
measure allocator traffic; individual Swift ARC counts remain unmeasured.

All nine [production jobs](https://github.com/e6qu/fun-with-pipes/actions/runs/41229416050)
and [documentation](https://github.com/e6qu/fun-with-pipes/actions/runs/41229416071)
pass with complete log audits. Merge `781ebabb0463efc2f03f0d3aa44b7d2c4766959d`
and tested head `adeb9794544cd12deae3f7050fef79cf874a3f55` share tree
`9eda0ac6113d18741d9b0f85c1dcadbba409b2ac`. The user merged it. No speculative
runtime patch was justified by the constructor investigation.

## Borrowed calls and Swift comparisons (PR #234)

Borrowed calls remove selected ownership operations. The
[callable report](measurements/returned-callables.md) preserves the original ARM
O1 code-size rejection; the [Swift comparison](measurements/swift-peers.md)
retains four native sessions, noisy results and different AMD64 CPUs. These
count reductions do not settle the later construction-time regressions.

Merge `219e3a0130c18d60750fd55ec9c0a684c1dcefd4` passes all nine
[production jobs](https://github.com/e6qu/fun-with-pipes/actions/runs/41218527464)
and [documentation](https://github.com/e6qu/fun-with-pipes/actions/runs/41218527417).
Validation finished after the user merged; the merge alone was not acceptance.

## State range elimination (PR #233)

A known, single-use integer range consumed by State `each` iterates over bounds
without constructing a list. At 32/128 elements it uses two allocations, 152
requested bytes and no retains. The [report](measurements/state-range-folds.md)
retains code/stack costs and the restricted proof; this is not a speed claim.
The service comparison was repaired to reuse the same input list on both sides,
and Linux WASI builds now select Clang explicitly while native builds use GCC.

All nine [production jobs](https://github.com/e6qu/fun-with-pipes/actions/runs/41174213818)
and [docs](https://github.com/e6qu/fun-with-pipes/actions/runs/41174213793) pass at
`fd19b9e4d67c6c5f85ebbe6a12da14aaeedb0b1c`. Merge
`73a6b20d4d10a4f2dff50d78dc0b32ee2c17b4b5` has the same files.

## Generated-array elimination (PR #232)

Generation and reduction combine when a numeric array has one known, pure
consumer. Three scans of 4,096 elements remove three allocations and 98,328
requested bytes. Code grows within the frozen limit; frames stay unchanged.
The [report](measurements/generated-array-folds.md) retains all four sessions:
three fail the identical-copy noise limit, so timing acceptance remains open.
Integration also repaired file-failure probes and obsolete allocation expectations.

All nine [production jobs](https://github.com/e6qu/fun-with-pipes/actions/runs/41153845461)
and [docs](https://github.com/e6qu/fun-with-pipes/actions/runs/41153845377) pass at
`05d96484a77241c9782a420e76ea69094b965e11`. The Intel macOS job required a
same-source retry after a DNS upload failure; its original tests had passed.
Merge `c71ac217c5ea09d8bf1868f799fc0d8a574d2e2a` has the tested files.

## Direct scalar folds and process timing (PR #231)

Known scalar folds call numeric workers directly. Three 4,096-element scans
remove 12,288 ineffective duplicate calls and 12,288 release calls; arrays still
allocate. Code and reported frame sizes also fall. The
[report](measurements/unique-buffer-peers.md#scalar-folds-cost-reductions-retained-timing-acceptance-open)
preserves all timing observations, including AMD64's failed 2% copy control
(2.04% observed). The verified reductions were retained with timing acceptance open.
Process timing now uses blocking waits with deadlines, avoiding Python polling delay.

All nine [production jobs](https://github.com/e6qu/fun-with-pipes/actions/runs/41128213017)
and [docs](https://github.com/e6qu/fun-with-pipes/actions/runs/41128213024) pass at
`377cf9ce25c65afba595b6413e5bb1d50721ea7a`. Merge
`97b2c29ae15ebec84f2534c523b8f1260fd2fb67` has the tested files.

## File cleanup portability and measurement clocks (PR #230)

Native Windows checks cover file errors, borrowed streams and flushed output.
Seven invalid C recovery contexts and five unchecked measurement clocks were
repaired. Compiler/runtime/library/build inputs remain unchanged from #229.
The [file-boundary report](measurements/file-boundary-portability.md) retains
the contracts, Windows header repair and all focused observations.

All nine [production jobs](https://github.com/e6qu/fun-with-pipes/actions/runs/41075128588)
and [documentation/GCC controls](https://github.com/e6qu/fun-with-pipes/actions/runs/41071247882)
pass at `e2fad32c2b2fd05658a8229fe90708d5756f329b`. Earlier Linux jobs skipped
required checks after an unset compiler argument; explicit GCC/Clang selection
repaired the cause. Merge `3639f4fad3da318346340f92a89d8ba127f04e73` has the
tested files. The intermittent compiler abort and numerical timing failures remain open.

## String costs and application cleanup (PR #229)

Unique, non-growing string replacements reuse storage; other replacements and
repetitions construct their final result directly. Aliases retain their contents.
[Four sessions](measurements/direct-string-results.md) show 16.4–19.2% less
large-input word-counting time and 26,216 fewer requests, but unchanged retains
and peak charge. fwp still takes 2.08 times C on ARM64 and 2.42–2.44 on AMD64.
Rejected candidates remain recorded. [File-read checks](measurements/file-read-failures.md)
cover failed allocation, cleanup, retry and aliases; two observers were repaired
to recognize directly constructed strings.

All nine [production jobs](https://github.com/e6qu/fun-with-pipes/actions/runs/41051447921),
[docs](https://github.com/e6qu/fun-with-pipes/actions/runs/41051447945) and
[analysis hosts](https://github.com/e6qu/fun-with-pipes/actions/runs/41051466208)
pass at `8d908e0e0d5db3a2d836e2fc978c70fa99ad04a8`. Merge
`bae1a858126794845552c98108237002fb114f37` has the tested files. The
[executable-name study](measurements/timing-variation.md#executable-name-results)
does not resolve the numerical timing failures or the original compiler abort.

## Directory cleanup and current application costs (PR #228)

Directory-report checks cover allocation failures, retained aliases, retry and
deliberately missing cleanup on six native hosts. Terminal out-of-memory exits
remain distinct from recoverable errors. The [directory report](measurements/directory-failures.md)
retains 84 probes. The [word-frequency baseline](measurements/wordfreq-current.md)
retains four sessions and 37,080 observations: large-input fwp takes 2.49 times C
on ARM64 and 3.03–3.04 on AMD64. This establishes a baseline, not an improvement.

All nine [production jobs](https://github.com/e6qu/fun-with-pipes/actions/runs/41018509811),
[docs](https://github.com/e6qu/fun-with-pipes/actions/runs/41018509711) and
[analysis hosts](https://github.com/e6qu/fun-with-pipes/actions/runs/41018512169)
pass at `f3eb507280e5a71083190ec1e26bbbdbe555dae8`. Intel macOS required a
same-source retry after DNS upload failures. Merge
`667e71f0a0f6b0bbb8e0aa4f90c547bd16481fab` has the tested files.

## Eager captures and typed numerical loops (PR #227)

Known partial applications now bind computed arguments once, in their original
order. This lets specialization remove temporary closures without moving effects
or failures. A mixed record-return repair fixes the REST DELETE native failure.
F32/F64 loop fields use native C scalar types; bit-pattern and mixed-owner tests
preserve precision, cleanup and evaluation order. This representation change has
no accepted speed claim.

The [capture measurements](measurements/eager-captures.md) retain 13–72% faster
updated solves and one failed zero-update recheck: 2.28% slower against a 2% limit.
The [expanded kernel measurements](measurements/kernel-baselines.md) retain one
failed identical-code control at 3.08% against 2%. **D2 and N1 remain open**;
merging the implementation does not change those limits or establish a cause.
[Source and timing diagnostics](measurements/timing-variation.md) preserve every
result, including later inconclusive identical-copy observations.

Final head `8e29187617eaa84fd29a2f6a55d954d28d385266` passes all nine
[production jobs](https://github.com/e6qu/fun-with-pipes/actions/runs/40962967746),
[documentation](https://github.com/e6qu/fun-with-pipes/actions/runs/40962940196)
and [both analysis hosts](https://github.com/e6qu/fun-with-pipes/actions/runs/40962971405).
Full logs and focused scalar-bit/ownership checks pass on GCC ARM64/AMD64
and Clang ARM64.

The user merged [#227](https://github.com/e6qu/fun-with-pipes/pull/227) as
`0e114aa56866c33e0f4617c1887e4514316a7447`. Its tree is exactly the tested
`830e41b33a4ff62eb981fa324d44cfcb43765d87`.
Application failure coverage and word-frequency comparisons followed in #228–229.

## Derivative allocation and accuracy (PR #226)

Scalar recording copies its four input fields, so its temporary argument record
can live on the stack. This removes one allocation per recorded operation;
[the paired measurements](measurements/descent-costs.md#scalar-recording-results-allocation-reduction-retained-speed-goal-open)
do **not** meet the frozen speed rule. The allocation reduction is retained by
user decision, with D2's speed goal open. F64/F128 numerical and nested-depth
checks establish D3's stated finite domains. Named callback record inference and
its output expectations are repaired together. Analysis measurement now interleaves
fresh proofs, retaining the earlier failed noise controls and all original limits.

Final head `02e4ee2184a135df14f5e279c199134f7deb2816` passes all nine
[production jobs](https://github.com/e6qu/fun-with-pipes/actions/runs/40876750803),
[documentation](https://github.com/e6qu/fun-with-pipes/actions/runs/40876747233) and
[both analysis hosts](https://github.com/e6qu/fun-with-pipes/actions/runs/40876750730).
The analysis [record](measurements/ownership-analysis-final-226-2026-10-29.json) retains
all 13,824 individual proof durations and full logs.

The user merged [#226](https://github.com/e6qu/fun-with-pipes/pull/226) as
`cdf881067dd87610badad56ed15cc5ecfbf66e17`. Its tree matches tested tree
`873ded2873c1fdcaa059bda5acc034b9daf7dbfc`; full log audits found no further failures.

## Decimal counting and current derivative baselines (PR #225)

The [exact decimal-threshold tree](measurements/decimal-count.md) reduces the
measured character-counting time by 33.8–34.8% on ARM64 and 38.6–39.6% on AMD64
against previous fwp, while still taking 25.0–26.2% longer than C. The accepted
sessions retain code/stack costs, unchanged arithmetic and all rejected controls.
Startup checks now handle thread/signal-stack failures. Evidence upload verifies
its ZIP before publication; the Windows decimal oracle uses a newline-free marker.
[Derivative baselines](measurements/descent-costs.md) and
[output comparisons](measurements/descent-output-current.md) identify remaining
costs, differing work and unreliable short timings; they claim no AD speedup.

Final source `fbed316b9f31bf792702c0e6914fbb77c86ba643` passed all nine
[production jobs](https://github.com/e6qu/fun-with-pipes/actions/runs/40821277777)
and [documentation](https://github.com/e6qu/fun-with-pipes/actions/runs/40821277750).
The original artifact-stream error and older Intel compiler abort remain unexplained.

Squash `6735c4e3841ad4991f99c3c413daeb9d432c709c` matches tested tree
`f70bc35d25a9e8fb566ed085f8afab65fb2a9f48`. Only duplicate post-merge CI `40830143795` was cancelled.
D1–D3 subsequently continued in #226 and the eager-capture comparison.

## Scalar boundary checks and rejected CPU experiments (PR #224)

The [paired scalar experiment](measurements/proved-scalar-bounds.md) rejected
both proposed removal-of-checks optimizations under the unchanged CPU budgets.
The merged compiler/runtime remain identical to #223; retained tests cover
runtime integer boundaries and checked length overflow at O0/O1/O2/O3. All
observations, including noisy controls and rejected hardware, remain available.

Final head `b4e004d5788f2b2479b085a7dc6a48c435cce477` passed all nine
[production jobs](https://github.com/e6qu/fun-with-pipes/actions/runs/40790143419)
and [documentation](https://github.com/e6qu/fun-with-pipes/actions/runs/40790141513).
Full log audits include the expected Windows TLS rejection of a rogue client certificate.

Squash `52e8da582644a93d996816d344894fdf5435a92f` matches the tested tree
`baca4d6d34a96828c49c3200ba942ef3375754e2`. Numerical timing acceptance remains open: a rejected experiment is useful evidence,
not an accepted performance improvement.

## Fixed CPU baselines (PR #223)

[Six retained sessions](measurements/cpu-baselines.md) establish repeated
Neoverse-N2 and EPYC 7763 baselines for the checked loop and character-counting
programs, with equivalent C/Rust peers. The frozen limits reject incomplete
records, mismatched hosts and silent budget resets. No compiler speedup is claimed.

Final head `a4cceb8d5a219ab7d691127844bc3ddc23a24001` passes all nine
[production jobs](https://github.com/e6qu/fun-with-pipes/actions/runs/40771179934)
and [documentation](https://github.com/e6qu/fun-with-pipes/actions/runs/40771144344).
Full log audits and benchmark evidence controls pass.

Squash merge `330a08939ea68a7967aecdc60a2c77ac9b55a1bb` has the same tree,
`e3774208e2da356915f479688e5839d37d404b79`. These baselines cover the two named
programs; later derivative and kernel reports own their separate observations.

## Functional calls and recursion (PR #222)

[The call/recursion report](functional-costs.md) verifies eight known/boundary
pairs, weak-metadata frame reuse and restricted scalar mutual loops. Strong or
unknown captures retain cleanup boundaries. POSIX stack handling now stores a
numeric address instead of a pointer to an expired local. Callback guard controls
remain detectable under production C optimization. The historical Intel abort's
cause remains unknown; this repair does not close that defect.

Final head `b69f111e03802ab4041cf9f6d7fbfce94194c379` passes all nine production
jobs [40721714559](https://github.com/e6qu/fun-with-pipes/actions/runs/40721714559),
[docs](https://github.com/e6qu/fun-with-pipes/actions/runs/40721714558) and both
[G2 hosts](https://github.com/e6qu/fun-with-pipes/actions/runs/40721764744).
Every complete log is audited without compiler warnings or failed targets:
977 passing tests per Linux host, 617 per regular macOS host, 357 per ownership
macOS host and 797 per Windows host. Benchmark comparison and rejection controls
also pass. These counts include separate test invocations, not unique source tests.
[Raw G2 evidence](measurements/ownership-analysis-2026-10-28-final.json) preserves
unchanged limits, equal lifetime facts and both hosts' timing samples.

The longer [timing run](https://github.com/e6qu/fun-with-pipes/actions/runs/40721041382)
at `98a1d8eb` passes every original limit. Independent review verifies its samples,
outputs, actual binaries, flags, profiles and stack reports. The final head changes
only documentation from that source. The short noisy session remains recorded as
inconclusive; it was not relabelled or used to loosen acceptance.

The user merged as `17978b97373f3e9236468ac19c1b8e0d290816d7`, tree
`5a434a44f164e664b31c70a8d7b1db9e8dc8ab5d`, identical to the tested head. The
squash message is one line, at most 80 characters, with no body or trailers.
Postmerge production `40749834807` and docs `40749834937` also report success;
acceptance above relies on the audited final-head runs. F1–F3 are complete for
the stated cases. Later comparisons retain their own limits and results.

## Scoped parser storage and analysis work (PR #221)

A selected parser invocation owns aligned storage blocks; integer/link tree nodes
need no individual counts. [The report](measurements/parser-workspace.md) records
18–28% less parser time than previous fwp, alongside 4–14% more allocated bytes
and the remaining C/Rust gap. The [analysis repair](measurements/ownership-analysis.md)
rechecks changed dependencies and preserves every lifetime fact and budget.

The user merged #221 as `ef037415f401cdf9ed44c7deffe735edfa99e0cd` before final
production verification. Its tree `531fcffc2796aed8fb8b06b00145dddf2e7309d9`
matches focused-tested head `50dd674aa7f764d9e2a0ef75dbc736ace3e4f9c1`; its message
is one 49-character line with no body or trailers. Both G2 hosts `40685939711`
and docs `40685831377` passed. Earlier parser native/WASI checks and four timing
sessions are independently audited in the report. **A6 is verified:** all nine
production jobs `40691815018` and docs `40691814677` pass on the merged tree.
Every completed log is audited, including compiler warnings and test targets:

| Host/job | Passing test summaries | Tests passed |
|---|---:|---:|
| Linux ARM64, AMD64 (each) | 257 | 969 |
| Regular macOS ARM64, AMD64 (each) | 132 | 610 |
| Ownership macOS ARM64, AMD64 (each) | 127 | 356 |
| Windows ARM64, AMD64 (each) | 202 | 790 |

No compiler warnings/errors or unexpected failures remain in those logs.
The benchmark passes output and invalid-evidence controls. Its current-host
loop ratio is 1.392× Rust and text-length ratio 1.905× C; these are not paired
cross-revision regression measurements. The deliberate missing-cleanup leak is
an expected control. Raw logs are retained under `/private/tmp/fwp-221-ef037-*.log`.
The original intermittent Intel compiler abort remains unexplained; preserve
[its evidence](measurements/compiler-abort.md) and diagnose any recurrence from
source/input. Passing reruns do not establish its cause.

## Temporary record owners and sort keys (PR #220)

Scalar projections and known sort callbacks remove two temporary owners per
word-frequency key. Contiguous integer/string keys remove another owner and one
allocation. The [A3 report](measurements/sort-key-ownership.md) and
[A4 report](measurements/inline-sort-keys.md) retain exact counts, cleanup/binary
controls and repeated timing. Sorting and result cleanup took 49–56% of the
previous fwp path's time; input construction and whole-program execution are not
included. The initial noisy short timing control remains a rejected observation.

All nine production jobs `40516763516`, docs `40516754393`, both G2 hosts
`40516769076` and both timing hosts `40516778004` passed on final head
`06e3a92375bf2a3802853766998e5f0dcbe265ff`. The first longer timing run
`40514452443` also passed; both complete artifact sets were independently audited.
Completed production logs contained 256 passing target summaries per Linux host,
132 per regular macOS host, 126 per ownership macOS host and 201 per Windows host.

Squash `56d5aac63a9963ae6b16574f10d6dc3087a08d8a` has the identical tested tree
`1c824b804dddd30460bb11b2f5a9a40dd9fe16b4`. Its message is one 55-character line
with no body/trailers. Duplicate postmerge CI `40552108647` was cancelled after
that verification. Separate postmerge docs `40552108553` exposed a guard-test
fixture depending on 64 GiB of real runner free space. #221 isolated its test
readings and added refusal/boundary controls; production guard limits stayed unchanged.

## Unique local arrays without counts (PR #219)

Selected local `Array[I64]` values now have a compiler-proved single owner,
no count storage and direct cleanup. Other array shapes keep counted storage.
The [report](measurements/unique-array-storage.md) covers proof boundaries,
metadata allocation, code/stack costs, native/WASI probes and compiler cost.
It makes no execution-speed or general count-free-array claim.

All nine production jobs `40498383568`, documentation `40498379836` and both
analysis hosts `40498382182` passed at `aab8fe71f4f08ff4dcc8a13624dcfdacfd45e031`.
Completed logs were audited, including 256 passing target summaries per Linux
host, 126 per macOS ownership host and 201 per Windows host. Squash merge
`413a10ebe1b2b08375383bebae8272129043d94a` has the identical tested tree
`5653457a60d29370c82bad2367f17816860ddba0`. Its message is one 56-character line
with no body or trailers. Duplicate postmerge CI `40511055857` was cancelled
after that verification. A5 is complete for the declared local-array shape.

## Static array callbacks and remaining ARC costs (PR #218)

Creating N array elements through a known capture-free callback no longer makes
N no-op retain attempts and callback-release checks. Effective owner counts,
allocation requests and live bytes are unchanged. The
[cost report](measurements/arc-residual-costs.md) attributes remaining owners and
records smaller code but larger entry frames; no speedup is claimed.

Merged as `cd0b53e27ff71bb266658415886c7bfc117ce9cb`, with tree
`3f2051728853f89c28225d16824f47f2bdf314e7`, identical to tested
`4e504ee381d1d85f2172b508459d026300013ba5`. All nine production jobs `40480893046`,
docs `40480892776` and both analysis hosts `40480891997` passed; completed logs
were audited. The squash subject is one line, 69 characters, with no body or trailers.
Duplicate postmerge CI/docs runs were cancelled after verifying the identical tree.
This delivered A2 and the first A3 class; later entries record further ARC work.

## Tracing GC removal (PR #217)

The collector and `--gc` selection are deleted. Native programs use compiler
ownership, typed destruction and counts where sharing remains. Weak links and
rejection of unproved owning cycles preserve the agreed lifetime model. Native
and WASI tests retain physical-free, alias, cancellation, failure and reuse
controls; tools and reports use the same memory policy.

All nine [production jobs](https://github.com/e6qu/fun-with-pipes/actions/runs/40433794313),
[documentation](https://github.com/e6qu/fun-with-pipes/actions/runs/40433794300) and
both [analysis-budget hosts](https://github.com/e6qu/fun-with-pipes/actions/runs/40433851517)
passed on `2721bf14a389f685e3dd64f5bf3d6921f61a6212`. Every completed production
log was audited for failed targets. [PR #217](https://github.com/e6qu/fun-with-pipes/pull/217)
was squash-merged as `9dfa014596e1954e3e67c653123dad77a14f5241`; its tree matches
the tested tree, and its message is one 57-character line without trailers.

Repairs addressed missing cleanup in protocol fixtures, portable trap/failure
controls, Windows header ordering and a slow Ubuntu package mirror that prevented
the required WASI tool installation. Fully supplied ownership-analysis calls
now join existing captures directly instead of copying temporary sets. Both
analysis hosts pass the unchanged count/time budgets; see the
[analysis measurements](measurements/ownership-analysis.md). No timing budget
was raised or required test skipped. The older intermittent Intel compiler abort
remains unexplained; [its evidence](measurements/compiler-abort.md) is retained.

This delivery completed G1–G5. A2–A6 followed in the later entries above.
Historical benchmarks retain their actual measured source.

## Shared lifetime checks and clearer guides (PR #216)

Interpreter and native entries now enforce the same ownership rules before
executing effects. Separate callback creations no longer get merged into a false
cycle, and complete analysis caches keep the maintained REST examples within the
ten-second budget. Memory-server tests bound startup and drain logs while waiting.
Guides explain pipes, ownership, parser stages and measurement comparisons.

All nine [production jobs](https://github.com/e6qu/fun-with-pipes/actions/runs/40274667944),
[documentation](https://github.com/e6qu/fun-with-pipes/actions/runs/40273010537) and both
[analysis-budget jobs](https://github.com/e6qu/fun-with-pipes/actions/runs/40273030485)
passed on `1dd5fcaed7792b5505283b1037a9c22d788a3be5`.
[PR #216](https://github.com/e6qu/fun-with-pipes/pull/216) was squash-merged as
`f5621cb46828273f7ce8edf92be4062ccec0f17c`; the tree and one-line message were
verified. Shared lifetime checks were complete; #217 then removed the collector.

## Weak channels and retained callbacks (PR #215)

Weak channels observe a queue without keeping it alive. Retained C callbacks
own an explicit registration, preserve results and finish active calls before
releasing captures. Cleanup checks cover weak metadata, count overflow, files,
sockets, real library unload and WASI allocation tables. Independent fault
controls detect omitted or premature cleanup. [Memory diagnostics](ownership-diagnostics.md)
records the checks that let G5 delete tracing without losing safety coverage.

All nine [production jobs](https://github.com/e6qu/fun-with-pipes/actions/runs/40221722197)
and [documentation](https://github.com/e6qu/fun-with-pipes/actions/runs/40221722121)
passed at `bd77d65f58d8c5117ea678cb86cf15fbcf9231f7`. The user merged
[PR #215](https://github.com/e6qu/fun-with-pipes/pull/215) as
`4e7b74be8e11634fac9309e67cb4efccfb34d360`, with an identical tree.
Weak-channel and retained-callback support was complete; #217 then removed tracing.

## Ownership checks without retaining freed objects (PR #214)

A test-only address ledger checks live allocations without keeping freed storage
around. It catches invalid frees, operations on dead owners and unsafe reuse;
independent byte accounting catches a free that fails to return storage.

All nine [production jobs](https://github.com/e6qu/fun-with-pipes/actions/runs/40187394961)
and [documentation](https://github.com/e6qu/fun-with-pipes/actions/runs/40187394939)
passed at `1591ec72553a1168bc52d5745d1865059c15fede`. Squash merge
`6ee33396459986a0fa08464b182d23fd2fe6c136` has the same tree.
[PR #214](https://github.com/e6qu/fun-with-pipes/pull/214).

## Scoped subscriber lifetimes (PR #213)

[Lesson 24](tutorials/24-subscriptions/README.md) uses an independently owned task
and a data queue for a persistent subscriber. Native checks cover finish, failure,
active/unstarted cancellation, child-task cleanup and reentry. Eight and 64 rounds
restore their memory balance; omitted release/join controls fail. Task docs now
explain that cancellation does not erase a result already produced.

All nine [production jobs](https://github.com/e6qu/fun-with-pipes/actions/runs/40177475991)
and [documentation](https://github.com/e6qu/fun-with-pipes/actions/runs/40177475958)
passed at `0ac1f6f714a1a9a5f62d3d4b14a8db806358d140`. The guarded merge
produced `11a0f5ac3baea83609577c00d9a9dd7a67f627a3`, with an identical tree
and the verified single-line subject `Verify scoped subscription lifetimes and cleanup`.
[PR #213](https://github.com/e6qu/fun-with-pipes/pull/213).

## Array moves and the GC-removal checklist (PR #212)

List-to-array conversion moves an unshared prefix; array sorting reuses eligible
unique storage while preserving aliases and wide-number bits. The 4,096-word
conversion removes 4,096 retains. A separate sort control removes a 32,776-byte
copy request and 4,096 retains. Peak storage does not fall; code/stack costs are
reported without a timing claim in [the array report](measurements/array-sort-ownership.md).
The [entry checklist](ownership-admission.md) maps supported entries and precise
rejections to tests, including raw/optimized rejection controls.

The user merged `eff5146e8d6d373771d18cb2f206d40bc36c6e06`, with the same tree
as tested head `dc9cf3bfb846d5a6632fbd6424cc8509b5d560cb`. All nine
[production jobs](https://github.com/e6qu/fun-with-pipes/actions/runs/40159979066)
and [documentation](https://github.com/e6qu/fun-with-pipes/actions/runs/40159979067)
passed. Production inspectors passed; independent Linux benchmark binary review
also passed. A separate manual review of every final platform artifact was not
completed before merge. [PR #212](https://github.com/e6qu/fun-with-pipes/pull/212).

## Concrete roadmap and documentation overhaul (PR #211)

The plan separates GC removal from ARC minimization into concrete implementation
tasks and acceptance checks. Guides distinguish current behavior from proposals;
benchmark protocols and historical results have separate, linked explanations.
Tutorials correct stale platform and ownership claims. The link audit now ignores
headings inside code examples. Compiler and runtime behavior are unchanged.

The user merged `afebaac99f9b45235df369a6460f8e4c081ec5b3`, with the same tree
as tested head `9f36f2f5ae4a1a2361a2c9ed8cb8bcc27a7680b3`. All nine
[production jobs](https://github.com/e6qu/fun-with-pipes/actions/runs/40139343820)
and [documentation](https://github.com/e6qu/fun-with-pipes/actions/runs/40139343796)
passed. [PR #211](https://github.com/e6qu/fun-with-pipes/pull/211).

## Collection cleanup and interpreter shutdown (PR #210)

Interrupted list copies and sorting release partial values and scratch storage.
Redundant sort buffers are removed. Interpreter entries join child/background
tasks before borrowed program data or writers expire, including panic cleanup.
The benchmark peers now check signed arithmetic consistently. The original Intel
macOS allocator abort remains [unexplained](measurements/compiler-abort.md).

[PR #210](https://github.com/e6qu/fun-with-pipes/pull/210) was merged by the user as
`380fa8412327e52db420b96918d20e2528bbfc7c`, with the same tree as tested head
`36924807f0343c79c38ef42c4254a721afa60613`. All nine
[production jobs](https://github.com/e6qu/fun-with-pipes/actions/runs/40124698815)
and [documentation](https://github.com/e6qu/fun-with-pipes/actions/runs/40124698740)
passed. Independent final-head binary review was not completed before that merge.
Details: [list copying](measurements/list-copy-cleanup.md),
[sort storage](measurements/list-sort-storage.md), [checked peers](measurements/checked-peers.md).

## Map peak storage and explicit benchmarks (PR #209)

Map construction now releases sort scratch before allocating its final storage.
For the 500,000-entry map, peak managed storage falls from 24,000,008 to
16,000,008 bytes on both Linux hosts. Requests, retains and final balance stay
unchanged. Timing, RSS and managed counts use separate measurements with
explicit compiler/memory settings; no speedup is claimed. The
[comparison report](measurements/arc-comparison.md) preserves algorithms,
arithmetic differences, slower rows and rejected arithmetic experiments.

[PR #209](https://github.com/e6qu/fun-with-pipes/pull/209) · [production jobs](https://github.com/e6qu/fun-with-pipes/actions/runs/40082867710) · [documentation](https://github.com/e6qu/fun-with-pipes/actions/runs/40082867648) · [Acceptance records](measurements/arc-map-delivery-2026-10-24.json)

## API memory, stack guards and connection cleanup (PR #208)

The maintained JSON API now has bounded request/disconnect/shutdown checks.
Linux task stacks avoid huge-page backing, failed Unix guard setup releases its
mapping before exit, and Windows test clients keep one socket owner so unrelated
compiler children cannot inherit a duplicate connection. Memory budgets and
deadlines remain unchanged; deliberately missing frees and closes are detected.

[PR #208](https://github.com/e6qu/fun-with-pipes/pull/208) · [production jobs](https://github.com/e6qu/fun-with-pipes/actions/runs/40074183388) · [documentation](https://github.com/e6qu/fun-with-pipes/actions/runs/40074183289) · [acceptance record](measurements/http-memory-delivery-2026-10-24.json)

## File cleanup and HTTP example checks (PR #207)

Task-file tests repeat edits and errors at 128 and 4,096 UTF-8 items. Deliberately
missing frees and closes must fail; output and final file contents are checked.
HTTP example tests bound startup/shutdown, verify the slow handler entered before
shutdown and clean up children after failure. Measurement docs distinguish
allocator charge, process memory and binary section size from speed comparisons.

[PR #207](https://github.com/e6qu/fun-with-pipes/pull/207) · [production jobs](https://github.com/e6qu/fun-with-pipes/actions/runs/40064764447) · [documentation](https://github.com/e6qu/fun-with-pipes/actions/runs/40064764348) · [acceptance record](measurements/file-http-delivery-2026-10-24.json)

## Array output, storage and startup stack (PR #206)

Eligible array display/JSON operations no longer build temporary lists. Numeric
literal arrays use static storage; unchanged strings and iterator state avoid
copies. One reusable type descriptor per array removes the earlier roughly
15 KiB startup frame. [Examples](measurements/array-text.md) explain the eligible
patterns; [native results](measurements/array-native-results.md) retain allocation,
layout, code-size and stack costs. [C/Rust comparisons](measurements/array-output-results.md)
still show substantial complete-program gaps, especially with full output.

[PR #206](https://github.com/e6qu/fun-with-pipes/pull/206) · [production jobs](https://github.com/e6qu/fun-with-pipes/actions/runs/40055774892) · [documentation](https://github.com/e6qu/fun-with-pipes/actions/runs/40055774862) · [acceptance record](measurements/array-delivery-2026-10-24.json)

## Float printing and numerical cost measurements (PR #205)

Float printing searches fewer candidate decimal formats while preserving the
round-trip value and existing output. The [formatter report](measurements/float-text.md)
explains the algorithm and edge cases; the [timing report](measurements/float-text-results.md)
retains repeated controls, slower/noisy results, and stack/code costs. Whole
numerical programs still take substantially longer than the C/Rust comparisons.
Their output/checksum experiments separate output work from other costs without
calling the checksum program pure arithmetic. A local process-monitor race is
also repaired and covered by controls.

[PR #205](https://github.com/e6qu/fun-with-pipes/pull/205) · [production jobs](https://github.com/e6qu/fun-with-pipes/actions/runs/40037426686) · [documentation](https://github.com/e6qu/fun-with-pipes/actions/runs/40037426647) · [acceptance record](measurements/float-output-delivery-2026-10-24.json)

## Derivative storage, arrays and borrowed callbacks (PR #204)

Six groups extend cleanup checks to derivative buffers and scopes, borrowed
callbacks, array values, failed buffer growth and workspace caches. Repeated
computations must release their temporary values; deliberately omitted cleanup
must fail. The examples explain what owns each value. Compiler/runtime behavior
is unchanged; these are correctness checks, not a timing improvement.

[PR #204](https://github.com/e6qu/fun-with-pipes/pull/204) · [production jobs](https://github.com/e6qu/fun-with-pipes/actions/runs/40019873535) · [documentation](https://github.com/e6qu/fun-with-pipes/actions/runs/40019873426) · [inspection record](measurements/derivative-array-cleanup-2026-10-24.json)

## Tasks, state and runtime call cleanup (PR #203)

Seven groups check task callbacks, handles, state, deadlines, channel values and
runtime-selected calls with ARC and tracing. Repeated storage balances and
omitted-release controls detect retained values after completion, errors and
cancellation. Fixtures explicitly own their injected tasks, durations and strings.
The cleanup guide introduces notation and examples; compiler/runtime are unchanged.

[PR #203](https://github.com/e6qu/fun-with-pipes/pull/203) · [production jobs](https://github.com/e6qu/fun-with-pipes/actions/runs/40002922119) · [documentation](https://github.com/e6qu/fun-with-pipes/actions/runs/40002921896) · [inspection record](measurements/task-cleanup-2026-10-23.json)

## Cached values, aliases and failed calls (PR #202)

Ten groups now check cleanup with ARC and tracing: fields, matching, returned
aliases, reusable storage, partial calls, folds, loop cancellation, cached values,
escaping functions and temporary containers. Repeated byte balances and deliberate
missing releases detect retained storage. Windows gained five omitted test groups;
a runner control now checks production coverage. Compiler/runtime are unchanged.

[PR #202](https://github.com/e6qu/fun-with-pipes/pull/202) · [production jobs](https://github.com/e6qu/fun-with-pipes/actions/runs/39981747930) · [documentation](https://github.com/e6qu/fun-with-pipes/actions/runs/39981747884) · [inspection record](measurements/call-cleanup-2026-10-23.json) · [The guide](measurements/record-cleanup.md)

## Failed loops and collection cleanup (PR #201)

Loop, map, filter/take-while and zip probes now check repeated cleanup with ARC
and tracing, including allocation failures, failed callbacks and cancellation.
Deliberately omitted buffer cleanup and final releases must fail. Thirteen
related tests save generated C, binaries and results before asserting success,
so a failing run retains its evidence. Compiler behavior is unchanged.

[PR #201](https://github.com/e6qu/fun-with-pipes/pull/201) · [production jobs](https://github.com/e6qu/fun-with-pipes/actions/runs/39955074782) · [documentation](https://github.com/e6qu/fun-with-pipes/actions/runs/39955074824) · [inspection record](measurements/collection-cleanup-2026-10-23.json) · [The guide](measurements/collection-cleanup.md)

## Repeated constructor and call cleanup (PR #200)

Six tests now repeat constructor, call and variant failures with ARC and tracing.
ARC must return managed storage to its starting charge without collection;
deliberately omitted releases and cleanup steps must fail. A fixture selector
bug had run the variant case twice instead of checking the record case. Distinct
failure statuses now prevent that false pass. Windows gained the missing
constructor-allocation test and exact binary output handling.

[PR #200](https://github.com/e6qu/fun-with-pipes/pull/200) · [production jobs](https://github.com/e6qu/fun-with-pipes/actions/runs/39939679368) · [documentation](https://github.com/e6qu/fun-with-pipes/actions/runs/39937419223) · [inspection record](measurements/constructor-cleanup-2026-10-23.json) · [explained examples](measurements/record-cleanup.md)

## Checked native defaults and ARC metadata (PR #199)

Native commands, modules and compiler APIs switched to checked ARC by default.
Unproved ownership was rejected; explicit tracing still existed at this revision. ARC omits tracing mark storage,
age checks, collector stack discovery and late poisoned-storage diagnostics.
[Page metadata](measurements/arc-metadata.md) falls from 4,648 to 4,128 bytes,
with the 4,096 count bytes unchanged. This establishes layout, not a timing gain.

[PR #199](https://github.com/e6qu/fun-with-pipes/pull/199) · [record cleanup checks](measurements/record-cleanup.md) · [production jobs](https://github.com/e6qu/fun-with-pipes/actions/runs/39924646271) · [documentation](https://github.com/e6qu/fun-with-pipes/actions/runs/39924644039) · [inspection record](measurements/native-default-2026-10-23.json)

## Local callback captures and repeated numerical work (PR #198)

Known generators and folds keep captures in local values; direct calls no longer
retain unused generic adapters. Boundary tests preserve stored/reused callbacks,
effects, empty inputs and cleanup on failure/cancellation. Windows gained missing
callback coverage and corrected saved-executable paths.

[PR #198](https://github.com/e6qu/fun-with-pipes/pull/198) · [Callback measurements](measurements/callback-locals.md) · [Per-solve observers](measurements/descent-observers.md) · [Matched C/Rust formulas](measurements/coordinate-work.md) · [production jobs](https://github.com/e6qu/fun-with-pipes/actions/runs/39845348815) · [docs](https://github.com/e6qu/fun-with-pipes/actions/runs/39845348589)

## Borrowed array captures (PR #197)

Known numeric array-generation callbacks borrow caller-owned captures. Temporary
parameter records and last-read aliases no longer add owners; escaped values,
recursive callbacks and resource scopes keep their required ownership. Tests
preserve effect order, aliases, errors, cancellation and partial-array cleanup.

[PR #197](https://github.com/e6qu/fun-with-pipes/pull/197) · [ownership report](measurements/array-capture-borrows.md) · [numerical comparison](measurements/array-capture-descent.md) · [production jobs](https://github.com/e6qu/fun-with-pipes/actions/runs/39793823991) · [documentation](https://github.com/e6qu/fun-with-pipes/actions/runs/39793823875)

## Array-owner moves and copied callback strings (PR #196)

Synchronous C callbacks copy incoming strings into fwp-owned storage, including
partial conversion, invalid UTF-8 and error cleanup. A dying stack record can
transfer its sole numeric-array owner instead of retaining it again. Shared aliases
and observable failure/cancellation behavior are preserved. The C-interop tutorial
now includes its complete callback program and console sessions.

[PR #196](https://github.com/e6qu/fun-with-pipes/pull/196) · [Ownership checks](measurements/stack-array-ownership.md) · [copied-input checks](measurements/callback-inputs.md) · [C/Rust derivative comparison](measurements/descent-peers.md) · [packed arrays](measurements/packed-descent.md) · [array-owner measurements](measurements/array-owner-moves.md) · [production jobs](https://github.com/e6qu/fun-with-pipes/actions/runs/39775586712) · [documentation](https://github.com/e6qu/fun-with-pipes/actions/runs/39775586540)

## Native commands and test recovery (PR #195)

Native run/exec/test/serve/pipe commands accept explicit ARC or tracing selection.
Root test failures release error messages, state and pending task owners before
continuing to the next test. Child traps/exits remain process-fatal. Tracing was still the default at this
revision; #199 later switched native commands to checked ARC. Concurrent executable publication and Windows server/cache
cleanup are repaired. Missing C compilers fail explicitly.

[PR #195](https://github.com/e6qu/fun-with-pipes/pull/195) · [Command checks](https://github.com/e6qu/fun-with-pipes/actions/runs/39752987389) · [Derivative-storage measurements](measurements/ad-application.md) · [production jobs](https://github.com/e6qu/fun-with-pipes/actions/runs/39753716407) · [documentation](https://github.com/e6qu/fun-with-pipes/actions/runs/39753716342)

## String map ownership and native reuse checks (PR #194)

Known string-map callbacks now move unique input strings, and ASCII case changes
reuse private young storage. Shared aliases retain their original values. Large
allocation age checks are repaired; Windows reuse tests execute instead of
silently skipping when native compilation fails. WASI tests verify physical
cleanup as well as output.

[PR #194](https://github.com/e6qu/fun-with-pipes/pull/194) · [report](measurements/string-map-ownership.md) · [production jobs](https://github.com/e6qu/fun-with-pipes/actions/runs/39737931809) · [documentation](https://github.com/e6qu/fun-with-pipes/actions/runs/39737931776)

## Manual C pointers and foreign storage cleanup (PR #193)

Checked ARC accepts manually managed C pointers in scoped calls, synchronous
callbacks and exported libraries. Pointers do not own their pointees; callers
must keep addresses valid and release raw storage. Managed C-string callback
results still require a separate lifetime contract.

[PR #193](https://github.com/e6qu/fun-with-pipes/pull/193) · [report](measurements/manual-pointers.md) · [production jobs](https://github.com/e6qu/fun-with-pipes/actions/runs/39725180238) · [documentation](https://github.com/e6qu/fun-with-pipes/actions/runs/39725180233)

## String ownership and repeated file cleanup (PR #192)

Unchanged text transformations now transfer their existing string owner. Count,
index and byte-size guards reject or clamp large inputs before 32-bit narrowing.
The [word-frequency comparison](measurements/unchanged-text.md) records fewer
allocation requests and lower medians, while retaining the remaining C/Rust gaps
and differences in normalization work. It does not establish C/Rust parity.

[PR #192](https://github.com/e6qu/fun-with-pipes/pull/192) · [Repeated file programs](measurements/file-applications.md) · [autodiff application](measurements/ad-application.md) · [production jobs](https://github.com/e6qu/fun-with-pipes/actions/runs/39714665578) · [documentation](https://github.com/e6qu/fun-with-pipes/actions/runs/39714665552)

## Task results and explicit CPU execution (PR #191)

Immediate task-result fields avoid a temporary `Some` box. The measured fixture
uses 34 fewer allocation requests and 544 fewer requested bytes, with unchanged
retains and peak storage; [the report](measurements/task-await-fields.md) records
the native/WebAssembly controls and limits. State callback scopes, Jacobian tape
cleanup and C-interop buffer releases are also repaired.

[PR #191](https://github.com/e6qu/fun-with-pipes/pull/191) · [production jobs](https://github.com/e6qu/fun-with-pipes/actions/runs/39688998592) · [documentation](https://github.com/e6qu/fun-with-pipes/actions/runs/39688998567) · [focused GCC check](https://github.com/e6qu/fun-with-pipes/actions/runs/39688997806)

## Queued task owners and callback transfers (PR #190)

Queued callbacks and messages can retain proved task handles without tracing.
The compiler rejects unproved result cycles and unknown task producers. Task
creation transfers callback ownership directly: the five-task comparison uses
10 → 5 retains with unchanged allocations. [Task-message checks](measurements/task-channels.md)
and [callback measurements](measurements/queued-task-handles.md) record the limits,
all eight focused jobs, and independent native/WebAssembly binary inspection.

[PR #190](https://github.com/e6qu/fun-with-pipes/pull/190) · [production jobs](https://github.com/e6qu/fun-with-pipes/actions/runs/39673092514) · [documentation](https://github.com/e6qu/fun-with-pipes/actions/runs/39673088884)

## Compact task records and repaired native validation (PR #189)

ARC task records are 32 bytes smaller on each measured native host. Allocation
and retain counts stay unchanged; allocator size classes make peak savings vary.
[The report](measurements/task-records.md) preserves those limits, tracing-mode
results and actual binary inspection. Windows output assertions and dependency
fetching are repaired without dropping checks.

[PR #189](https://github.com/e6qu/fun-with-pipes/pull/189) · [production jobs](https://github.com/e6qu/fun-with-pipes/actions/runs/39641372026) · [documentation](https://github.com/e6qu/fun-with-pipes/actions/runs/39641321443)

## Cancellation buffers and Windows ARC fibers (PR #188)

[PR #188](https://github.com/e6qu/fun-with-pipes/pull/188) was merged by the user
before full validation finished. Merge `ffcf04763990356fb3cb3913d6414082e00aa178`
has the same tree as head `fc1386501955109b1f1271429a57b6ea42022aec`.
The [cancellation-only comparison](measurements/task-cancellation.md) has earlier
six-host evidence. The added Windows fiber probe passed its first execution but
its assertion expected LF instead of the C runtime's CRLF output on both Windows
architectures.

That stopped the remaining variants and left incomplete artifacts.
The completed [production run](https://github.com/e6qu/fun-with-pipes/actions/runs/39635039734)
has six passing jobs, these two Windows failures, and a macOS ARM64 GC-stress
failure resolving crates.io before compilation. Every full log was audited;
documentation passed. This merge is not full platform acceptance.

[PR #189](https://github.com/e6qu/fun-with-pipes/pull/189) repairs the assertion
and dependency fetching, and reruns every variant with the
[compact-record measurements](measurements/task-records.md). PR #189 has full production
acceptance as recorded above; this earlier merge alone does not.


## Smaller Linux task heap records (PR #187)

Saved CPU state moves from heap task records into existing child stacks and root
static storage. The [comparison](measurements/task-contexts.md) counts those bytes
separately and retains mixed timings, larger files and remaining ARC operations.
This is a storage improvement for the measured programs, not GC removal or
proof of C/Rust performance parity.

[PR #187](https://github.com/e6qu/fun-with-pipes/pull/187) · [production jobs](https://github.com/e6qu/fun-with-pipes/actions/runs/39613713414) · [documentation](https://github.com/e6qu/fun-with-pipes/actions/runs/39613713402)

## Queued service responses and bounded server startup (PR #186)

Queued callbacks can retain a response channel supplied by an actual gRPC service
entry. Unknown producers retain their existing restrictions. Repeated delivery,
failure and cancellation checks release request owners; the
[report](measurements/queued-grpc-responses.md) separates the still-live listener.
REST startup now kills and reaps a silent child, and tests reuse compiled fixtures
while starting fresh server processes.

[PR #186](https://github.com/e6qu/fun-with-pipes/pull/186) · [production jobs](https://github.com/e6qu/fun-with-pipes/actions/runs/39597478599) · [documentation](https://github.com/e6qu/fun-with-pipes/actions/runs/39597478465)

## Queued callbacks retaining data queues (PR #185)

Callbacks stored in channels can retain locally created data-only queues,
including through aliases and nested queues. The compiler tracks actual creators
and all values sent into nested queues; unknown producers cannot acquire a known
origin merely by sharing a type. The [report](measurements/queued-data-channels.md)
records native and WebAssembly cleanup and deliberate missing-release controls.
This extends checked ARC support without changing runtime layouts or syntax.

[PR #185](https://github.com/e6qu/fun-with-pipes/pull/185) · [production jobs](https://github.com/e6qu/fun-with-pipes/actions/runs/39584128319) · [documentation](https://github.com/e6qu/fun-with-pipes/actions/runs/39584128240)

## Queued socket callbacks and handler inference (PR #184)

Queued functions can retain UDP sockets, TCP listeners and connections under
checked ARC. Existing owners keep each socket alive and close it on final release.
Error/state handler inference also preserves handled effects through callbacks
and returned records, while keeping unrelated effects required. The
[focused report](measurements/queued-callbacks.md) records native cleanup,
actual-binary inspection and WASI handler checks; these are correctness results,
not timing or C/Rust parity claims.

[PR #184](https://github.com/e6qu/fun-with-pipes/pull/184) · [production jobs](https://github.com/e6qu/fun-with-pipes/actions/runs/39570320517) · [documentation](https://github.com/e6qu/fun-with-pipes/actions/runs/39570319685)

## Checked-product bounds (PR #183)

Signed I64/ISize multiplication keeps its overflow check, then exposes the safe
product expression to C optimization. The [report](measurements/checked-products.md)
records lower O2 counting-loop CPU time on EPYC 7763/N2, smaller instruction
sections and removal of AMD64's normal entry frame. Matched C remains faster;
AMD64 comparisons with Rust vary by CPU. O0/O1 emit an extra product. These
limits remain part of the result; those binaries still included tracing.

[PR #183](https://github.com/e6qu/fun-with-pipes/pull/183) · [production jobs](https://github.com/e6qu/fun-with-pipes/actions/runs/39543123372) · [documentation](https://github.com/e6qu/fun-with-pipes/actions/runs/39543123369)

## Grouped integer counting and U32 overflow (PR #182)

Integer display lengths now count decimal digits in groups. Ordinary inline
hints remove counting-helper calls in the measured loop. The [report](measurements/integer-counting.md)
records roughly 48% less child CPU time on Xeon 8573C/N2, remaining matched
C/Rust gaps, a larger instruction section and AMD64's fixed 40-byte entry frame.
Managed counting-workload allocations were zero; those binaries still included tracing.

[PR #182](https://github.com/e6qu/fun-with-pipes/pull/182) · [production jobs](https://github.com/e6qu/fun-with-pipes/actions/runs/39533108586) · [documentation](https://github.com/e6qu/fun-with-pipes/actions/runs/39532459370)

## Temporary channel borrows and failure cleanup (PR #181)

Temporary channel names can borrow an owner still needed after the operation,
including calculations inside record fields. The measured shared-text loop
reduces retains from three to two per message; closed sends reduce one to zero.
Allocations and peak accounted storage stay unchanged. Changed error and task-scope
fields also remain valid after C `longjmp`, preserving failure/cancellation cleanup.
[The report](measurements/channel-local-borrows.md) records counts, actual stack
frames and code sizes, plus C/Rust timing gaps that remain unexplained.

[PR #181](https://github.com/e6qu/fun-with-pipes/pull/181) · [production jobs](https://github.com/e6qu/fun-with-pipes/actions/runs/39488574062) · [documentation](https://github.com/e6qu/fun-with-pipes/actions/runs/39488538767)

## Function-channel borrows and integer text (PR #180)

Direct calls can borrow a channel carrying functions while its original owner
keeps the queue and callback data alive. In the measured fresh-function program,
this removes one retain/release pair per message, with unchanged allocation and
peak storage. Capture, cycle and resource-scope checks remain.

[PR #180](https://github.com/e6qu/fun-with-pipes/pull/180) · [integer-text report](measurements/integer-text.md) · [channel measurements](measurements/function-channel-borrows.md) · [production jobs](https://github.com/e6qu/fun-with-pipes/actions/runs/39457866569) · [documentation](https://github.com/e6qu/fun-with-pipes/actions/runs/39457866666)

## Matched payload moves and direct-call borrows (PR #179)

Matching a single-payload variant can transfer its owner into the arm. A direct
call can borrow input storage when every caller still needs that same storage
afterward. Last uses consume their inputs; generic entries retain their ordinary
ownership rules. Failure, cancellation and original resource scopes stay covered.

[PR #179](https://github.com/e6qu/fun-with-pipes/pull/179) · [The channel comparison](measurements/channel-direct-borrows.md) · [production jobs](https://github.com/e6qu/fun-with-pipes/actions/runs/39438167856) · [documentation](https://github.com/e6qu/fun-with-pipes/actions/runs/39438167895)

## Direct matches and callbacks (PR #178)

A match on a temporary tuple can test the relevant field directly, after
evaluating every field once in order. This exposes known callback calls and
receives whose tag and payload can stay in locals. Ignored constants still
evaluate and trap; whole-tuple uses and original resource scopes stay protected.

[PR #178](https://github.com/e6qu/fun-with-pipes/pull/178) · [The five-program comparison](measurements/channel-match-results.md) · [production jobs](https://github.com/e6qu/fun-with-pipes/actions/runs/39397311012) · [documentation](https://github.com/e6qu/fun-with-pipes/actions/runs/39397297724)

## Receive results without temporary wrappers (PR #177)

Immediately matched receives can keep the `Option` tag and message in local
fields, transferring the queued owner without allocating a `Some` wrapper.
Whole-value uses remain boxed. Both use the same receive loop and preserve
timeout, cancellation and cleanup. Boxed receives allocate before dequeue;
this also repairs retry after allocation failure in uncounted tracing mode.

[PR #177](https://github.com/e6qu/fun-with-pipes/pull/177) · [Counts and binary inspection](measurements/channel-receive-results.md) · [production jobs](https://github.com/e6qu/fun-with-pipes/actions/runs/39374128066) · [documentation](https://github.com/e6qu/fun-with-pipes/actions/runs/39374119890)

## Loop state and known function calls (PR #176)

Loops can now keep state fields in locals even when an action or branch precedes
`Again`. For example, printing a string before updating `(count, text)` no longer
forces a new state tuple on each iteration. Known capture-free function aliases
also expose direct calls; constants that can evaluate or trap stay in order.

[Examples and measurements](measurements/channel-loop-state.md) explain the
five channel programs, counts, generated C and actual machine-code comparisons.
Each saves one allocation per additional message from loop-state lowering.
The alias change saves no further allocations or retains; it removes generic
dispatch and reduces the fresh-text exchange frame by 48 bytes on both hosts.
These are fwp count/representation comparisons, not timing or C/Rust parity claims.

[PR #176](https://github.com/e6qu/fun-with-pipes/pull/176) · [Production](https://github.com/e6qu/fun-with-pipes/actions/runs/39371117507) · [documentation](https://github.com/e6qu/fun-with-pipes/actions/runs/39371117707)

## Function queues and cheaper sends (PR #175)

Checked ARC accepts queued functions whose immutable captures are proved safe.
For example, sending `add 3`, receiving it and applying it to `5` produces `8`.
Calls still need the correct state/derivative scope. Unknown functions and
resource-bearing captures remain rejected; no ownership syntax is added.
Sends move an existing owner into the queue, preserving aliases and cleanup on
failure/cancellation. A `tap` optimization also removes a temporary argument tuple.
ARC preprocessing excludes tracing routines even with GCC at O0.

[PR #175](https://github.com/e6qu/fun-with-pipes/pull/175) · [Measurements](measurements/channel-transfer-protocol.md) · [production jobs](https://github.com/e6qu/fun-with-pipes/actions/runs/39363423392) · [documentation](https://github.com/e6qu/fun-with-pipes/actions/runs/39363423384)

## Numeric hashing and integer output (PR #174)

[PR #174](https://github.com/e6qu/fun-with-pipes/pull/174) merged as
`3ec71969089a7ab95ff065f7b611c74534fbe326`, with identical files to tested head
`67f233467bc68fe9a690373af219253d45f4e3f8`. All nine
[production jobs](https://github.com/e6qu/fun-with-pipes/actions/runs/39342938663)
and [documentation](https://github.com/e6qu/fun-with-pipes/actions/runs/39342938600)
passed before squash merge. The verified message is one line, 73 characters,
with no body or trailers. Only redundant post-merge production `39351187907`
was cancelled after checking the identical tree.

[PR #174](https://github.com/e6qu/fun-with-pipes/pull/174) · [final C/Rust comparison](measurements/numeric-output-peers-2026-10-20.md)

## Direct integer range sets (PR #173)

[PR #173](https://github.com/e6qu/fun-with-pipes/pull/173) merged as
`eb03eb58fb642500234b9bbe647adbcf59765415`, with identical files to tested head
`3e4d0a372a79461d5482503b4d1b454ed7b7e347`. All nine
[production jobs](https://github.com/e6qu/fun-with-pipes/actions/runs/39312560218)
and [documentation](https://github.com/e6qu/fun-with-pipes/actions/runs/39312560173)
passed before squash merge. The one-line message and identical tree were checked;
only redundant post-merge production run `39328932163` was cancelled.

[PR #173](https://github.com/e6qu/fun-with-pipes/pull/173) · [binary audit](https://github.com/e6qu/fun-with-pipes/actions/runs/39311772543) · [million-key comparison](measurements/range-set-peers-2026-10-19.md)

## Compact set storage (PR #172)

[PR #172](https://github.com/e6qu/fun-with-pipes/pull/172) merged as
`c3f7f75591a0a073f443fed45855a1b084963729`, with identical files to tested head
`a6dd760904c5d72c09a5fcf720d8f255a19de1f1`. All nine
[production jobs](https://github.com/e6qu/fun-with-pipes/actions/runs/39297062257)
and [documentation](https://github.com/e6qu/fun-with-pipes/actions/runs/39297062240)
passed before the squash merge.

[PR #172](https://github.com/e6qu/fun-with-pipes/pull/172) · [binary audit](https://github.com/e6qu/fun-with-pipes/actions/runs/39301336981)

## Mixed tail recursion (PR #171)

[PR #171](https://github.com/e6qu/fun-with-pipes/pull/171) merged as
`f3f3bd811c6d3935cd84fca2f7e6e877dc13c3d0`, with identical files to tested head
`13210b757db74379c4f1d9893fd0049d2e774916`. All nine
[production jobs](https://github.com/e6qu/fun-with-pipes/actions/runs/39276733207)
and [documentation](https://github.com/e6qu/fun-with-pipes/actions/runs/39276733233)
passed.


## Acyclic nested channel ownership (PR #170)

[PR #170](https://github.com/e6qu/fun-with-pipes/pull/170) merged as
`903482e856e33f4206a04f1cd1ddf73123fc6c29`, with the same files as tested head
`142117d22e140049032dba4e2c61676210649373`. All nine
[production jobs](https://github.com/e6qu/fun-with-pipes/actions/runs/39259766176)
and [documentation](https://github.com/e6qu/fun-with-pipes/actions/runs/39259766267)
passed before the squash merge.


## Static constants and complete shutdown checks (PR #169)

[PR #169](https://github.com/e6qu/fun-with-pipes/pull/169) merged as
`bbb3d530e497549316d563671f1c74c51b772934`, with the same files as tested head
`2429292d6f82d0cde46519fe7cb23c7527887e8d`.
All nine [production jobs](https://github.com/e6qu/fun-with-pipes/actions/runs/39233047574),
[documentation](https://github.com/e6qu/fun-with-pipes/actions/runs/39232286485),
[language/tools](https://github.com/e6qu/fun-with-pipes/actions/runs/39232335383)
and [Linux/ARM Mac/Intel Mac shutdown checks](https://github.com/e6qu/fun-with-pipes/actions/runs/39232331253)
passed before the merge.


## Self-tail recursion and shutdown repairs (PR #168)

[PR #168](https://github.com/e6qu/fun-with-pipes/pull/168) was merged by the user
as `5258c6efd0418f19add23f5e2a763563178af823`, with the same tree as
`59845d042277a0ea04f990cb4751c6ba87aa0c1e`, before complete acceptance.
It adds eligible self-tail frame reuse in both engines, cycle-proof diagnostics,
lesson 23, scheduler disposal and network connection closure before task draining.

[PR #168](https://github.com/e6qu/fun-with-pipes/pull/168) · [Language/tools](https://github.com/e6qu/fun-with-pipes/actions/runs/39211377606) · [documentation](https://github.com/e6qu/fun-with-pipes/actions/runs/39211352992) · [Shutdown checks](https://github.com/e6qu/fun-with-pipes/actions/runs/39211372965)

## Earlier delivery table
Earlier deliveries established native macOS ([PR #74](https://github.com/e6qu/fun-with-pipes/pull/74)),
ownership and representation ([#124](https://github.com/e6qu/fun-with-pipes/pull/124),
[#125](https://github.com/e6qu/fun-with-pipes/pull/125),
[#126](https://github.com/e6qu/fun-with-pipes/pull/126)), numerical kernels
([#127](https://github.com/e6qu/fun-with-pipes/pull/127)), checked reference counting
([#128](https://github.com/e6qu/fun-with-pipes/pull/128)), documentation and tacit
examples ([#129](https://github.com/e6qu/fun-with-pipes/pull/129),
[#130](https://github.com/e6qu/fun-with-pipes/pull/130)), and direct iterator
consumers ([#131](https://github.com/e6qu/fun-with-pipes/pull/131)). Their original
source IDs and gate links remain in the
[immutable record](https://github.com/e6qu/fun-with-pipes/blob/41f30475c5e59951e784fe686aa6c69c7f2738e3/docs/roadmap-history.md#accepted-deliveries).

The following accepted merges have the same files as their tested heads. Before
PR #136 the production matrix had fewer jobs and did not establish complete
native Windows support. From #136 onward it requires all nine production jobs
plus documentation.

| PR | What changed | Merge / tested head | Passing production / docs |
|---|---|---|---|
| [#132](https://github.com/e6qu/fun-with-pipes/pull/132) | Linux ARM64, fewer iterator temporaries and more counted values | `c67800ec` / `7036eceb` | [Production](https://github.com/e6qu/fun-with-pipes/actions/runs/38381034611), [docs](https://github.com/e6qu/fun-with-pipes/actions/runs/38381034667) |
| [#133](https://github.com/e6qu/fun-with-pipes/pull/133) | Owned decoding results and direct wide-number functions | `d14ec10d` / `70de8497` | [Production](https://github.com/e6qu/fun-with-pipes/actions/runs/38423073356), [docs](https://github.com/e6qu/fun-with-pipes/actions/runs/38423073506) |
| [#134](https://github.com/e6qu/fun-with-pipes/pull/134) | More C/WASM ownership, numeric foundations and Windows groundwork | `5c0287c9` / `29b48c31` | [Production](https://github.com/e6qu/fun-with-pipes/actions/runs/38460359221), [docs](https://github.com/e6qu/fun-with-pipes/actions/runs/38458685467) |
| [#136](https://github.com/e6qu/fun-with-pipes/pull/136) | Complete Windows native support, float formats, nested derivatives and checkpointing | `2684241d` / `26f2c68a` | [Production](https://github.com/e6qu/fun-with-pipes/actions/runs/38583750060), [docs](https://github.com/e6qu/fun-with-pipes/actions/runs/38583749770) |
| [#137](https://github.com/e6qu/fun-with-pipes/pull/137) | Store/scan only the derivative prefix needed by requested outputs | `38da1401` / `37104959` | [Production](https://github.com/e6qu/fun-with-pipes/actions/runs/38604595248), [docs](https://github.com/e6qu/fun-with-pipes/actions/runs/38604594927) |
| [#138](https://github.com/e6qu/fun-with-pipes/pull/138) | Stop storing operation metadata for original derivative inputs | `d77b3fea` / `f251fbd1` | [Production](https://github.com/e6qu/fun-with-pipes/actions/runs/38666526202), [docs](https://github.com/e6qu/fun-with-pipes/actions/runs/38666481103) |
| [#139](https://github.com/e6qu/fun-with-pipes/pull/139) | Grow the active-tape table in chunks and preserve reusable buffers | `5d05cdd6` / `917d28a3` | [Production](https://github.com/e6qu/fun-with-pipes/actions/runs/38690176314), [docs](https://github.com/e6qu/fun-with-pipes/actions/runs/38690140952) |
| [#140](https://github.com/e6qu/fun-with-pipes/pull/140) | Skip tape-table slots already known to be unavailable | `09f1a029` / `cdb76905` | [Production](https://github.com/e6qu/fun-with-pipes/actions/runs/38710624989), [docs](https://github.com/e6qu/fun-with-pipes/actions/runs/38710579729) |
| [#141](https://github.com/e6qu/fun-with-pipes/pull/141) | Pair derivative metadata arrays to reduce allocation requests | `41f30475` / `f31f7b66` | [Production](https://github.com/e6qu/fun-with-pipes/actions/runs/38728631817), [docs](https://github.com/e6qu/fun-with-pipes/actions/runs/38728600304) |

PR #135 was merged before complete platform acceptance. PR #136 fixed the
remaining failures and supplied the full passing gate; #135's merge alone is
not support evidence. These deliveries completed the previous implementation
batch. The remaining memory and performance objectives are in [PLAN.md](../PLAN.md).

## Interactive tools and cached-map borrows (PR #167)

Cached numeric-map reads avoid repeated retains: 2,000,001 become one in the
500,000-entry/two-million-query workload. The matching Xeon 8573C comparison
reproduces PR #166's layout penalty and measures the combined change 2.67% faster
than the old separate-layout program. These are fwp-versus-fwp results, not C/Rust
parity; [the benchmark report](measurements/numeric-collections.md#rechecking-the-original-xeon-slowdown)
retains slower cases, repeated samples and binary evidence.

[PR #167](https://github.com/e6qu/fun-with-pipes/pull/167) · [nine production jobs](https://github.com/e6qu/fun-with-pipes/actions/runs/39141587973) · [documentation](https://github.com/e6qu/fun-with-pipes/actions/runs/39141587926) · [four-host terminal probes](https://github.com/e6qu/fun-with-pipes/actions/runs/39141595653) · [language, Python, disassembly and browser checks](https://github.com/e6qu/fun-with-pipes/actions/runs/39141618594)

## Numeric map and set construction (PR #166)

Numeric map/set construction skips temporary lists and eligible tuples, calls
known callbacks directly, and joins related buffers. At 65,536 inputs with at
most 257 keys, map requests fall 196,614 → 5 and set requests 131,077 → 4.
An unnecessary second compiler build caused the Intel macOS timeout and was
removed without reducing coverage. **At this revision, Xeon 8573C full-map tracing
was 4.4–4.6% slower**; allocation savings do not resolve that result.

Cached-map
borrowing candidate `774d838c` is not part of this merge. PR #167 above supplies
the subsequent implementation and matching-host repair evidence.

[PR #166](https://github.com/e6qu/fun-with-pipes/pull/166) · [Production](https://github.com/e6qu/fun-with-pipes/actions/runs/39109626103) · [docs](https://github.com/e6qu/fun-with-pipes/actions/runs/39109626314)

## Owned C results and failure cleanup (PR #165)

C callers can own returned strings/records and release them with
`fwp_release_NAME`. Returning two aliases needs one extra owner; eligible record
fields return directly without a temporary box. Read-only inputs still copy.
Failed map/set callbacks and allocations now release partial output: 32 caught
failures leave zero bytes instead of 2,048. Windows DLL exports, toolchains,
newlines, executable paths and cancellation fixtures were repaired before the
final gate; six original production failures and eight focused failures were
not counted as passes.

[PR #165](https://github.com/e6qu/fun-with-pipes/pull/165) · [Production](https://github.com/e6qu/fun-with-pipes/actions/runs/39094927776) · [docs](https://github.com/e6qu/fun-with-pipes/actions/runs/39094927727) · [library-results-2026-10-18](measurements/library-results-2026-10-18.json) · [map-failures-2026-10-18](measurements/map-failures-2026-10-18.json)

## Server entries, exact JSON and WebAssembly task owners (PR #164)

Generated REST and MCP entries can use checked ARC. JSON keeps number text until
conversion: large integers and F128 values no longer lose precision through F64.
WebAssembly task cleanup frees the last state snapshot and pooled stacks;
browser-loader callback exceptions propagate once. Loader tests run in Node,
so actual browser-engine coverage remains open. Native cache keys now include
compiler/header identity. CSV goldens, Intel scheduling and a failed artifact
upload were repaired/retried before acceptance. The scheduling report is a
simulation, not a measured speedup.

[PR #164](https://github.com/e6qu/fun-with-pipes/pull/164) · [Production](https://github.com/e6qu/fun-with-pipes/actions/runs/39087594221) · [docs](https://github.com/e6qu/fun-with-pipes/actions/runs/39087594154) · [server-entries-2026-10-18](measurements/server-entries-2026-10-18.json) · [wasm-host-owners-2026-10-18](measurements/wasm-host-owners-2026-10-18.json) · [ci-scheduling-2026-10-18](measurements/ci-scheduling-2026-10-18.json)

## HTTP server owners and fixed function storage (PR #163)

HTTP request/connection/task owners now clean up on failure and cancellation.
A 24-byte combined handle replaces separate handle/job allocations; a 64 KiB
receive buffer moves to the stack. Socket waits use readiness and deadlines.
Keeping one copy of the existing ARC check reduces code size without removing
checks.

Fixed function captures use static records: approximately 899 → 722
allocations and 2,318 → 1,901 retains per HTTP request. Paired Linux request
measurements are 4–6% faster than older fwp, not a C/Rust comparison. Failure
injection and UDP counter fixtures were repaired before acceptance.

[PR #163](https://github.com/e6qu/fun-with-pipes/pull/163) · [Production](https://github.com/e6qu/fun-with-pipes/actions/runs/39073022259) · [docs](https://github.com/e6qu/fun-with-pipes/actions/runs/39073022233) · [fixed-functions-2026-10-18](measurements/fixed-functions-2026-10-18.json)

## HTTP client owners and complete connection keys (PR #162)

HTTP clients own pooled connections, requests and copied responses through
errors/cancellation. Full connection keys distinguish long TLS options.
Repeated-call memory is bounded in the measured interval, but each extra call
still costs 237 allocations and 543 retains. ARC code is larger in this revision;
later shared-check placement addresses that. Windows socket/loading/header-order
fixtures and a stale cleanup injection were fixed before the full passing gate.
HTTP server acceptance follows in #163.

[PR #162](https://github.com/e6qu/fun-with-pipes/pull/162) · [Production](https://github.com/e6qu/fun-with-pipes/actions/runs/39055466891) · [docs](https://github.com/e6qu/fun-with-pipes/actions/runs/39055442588) · [http-client-owners-2026-10-17](measurements/http-client-owners-2026-10-17.json)

## Remote calls without tracing and record-field moves (PR #161)

Checked ARC now covers supported gRPC clients and services, including replies,
channel deliveries, errors and iterator handler lifetimes. Unique record fields
move into compiled calls; shared records retain independent owners. A greeting
needs two retains instead of three, plus one per connection. Memory counts stay
bounded, but code size grows; no elapsed-time or C/Rust parity claim follows.

[PR #161](https://github.com/e6qu/fun-with-pipes/pull/161) · [Production](https://github.com/e6qu/fun-with-pipes/actions/runs/39044644736) · [docs](https://github.com/e6qu/fun-with-pipes/actions/runs/39044644846) · [remote-arc-field-moves-2026-10-17](measurements/remote-arc-field-moves-2026-10-17.json)

## Server cleanup and borrowed fold values (PR #160)

Server tasks, jobs, method values, channels, requests and connections gain
explicit cleanup. For example, 256 greetings no longer leave per-call storage;
final charge is 544 bytes on Linux and zero on the other measured platforms.
Known fold callbacks borrow captures, removing 64 retain/release pairs per
64-message channel call. A separate 32,000-call ARM64 test exposed process-memory
growth missed by narrower counters; the complete repair passes its unchanged
8 MiB growth bound.

[PR #160](https://github.com/e6qu/fun-with-pipes/pull/160) · [Production](https://github.com/e6qu/fun-with-pipes/actions/runs/39030633846) · [docs](https://github.com/e6qu/fun-with-pipes/actions/runs/39030633906)

## Streamed input cleanup and continuation moves (PR #159)

Remote clients release sent iterators, background senders and completed tasks.
Unique iterator nodes move their continuation (the function producing the next
node); shared nodes preserve it. Repeated-call storage becomes bounded, but
complete-input modes still perform 5.7–36.8% more retains than the old
tracing-dependent implementation. Those percentages measure count operations,
not elapsed time. Early completion records actual input work because scheduling
can change how much is sent.

[PR #159](https://github.com/e6qu/fun-with-pipes/pull/159) · [Production](https://github.com/e6qu/fun-with-pipes/actions/runs/39016595534) · [docs](https://github.com/e6qu/fun-with-pipes/actions/runs/39016595480)

## Closed connections and completed I/O tasks (PR #158)

Closing a socket now also leads to release of connection/task records after
their last users finish. Previously 256 closed Linux AMD64 connections left
about 1 MiB charged; afterward only the live root-task remainder stays.
Shared connections add three retains per connection; uniquely owned internal
tasks free without task count updates. Failure/cancellation and recoverable TLS
startup errors remain covered.

[PR #158](https://github.com/e6qu/fun-with-pipes/pull/158) · [Production](https://github.com/e6qu/fun-with-pipes/actions/runs/39011071759) · [docs](https://github.com/e6qu/fun-with-pipes/actions/runs/39011071706) · [closed-remote-ownership-2026-10-17](measurements/closed-remote-ownership-2026-10-17.json)

## Freed requests and transferred selected fields (PR #157)

Completed requests and unread messages free when their owners finish, without
turning reader release into remote cancellation. A unique record can transfer
its selected owned field; shared records retain it. At 256 full reads, the
combined path uses 50,178 retains rather than 66,562 after request cleanup alone.
Allocation counts are unchanged. TLS-settings partial-construction cleanup is
also checked.

[PR #157](https://github.com/e6qu/fun-with-pipes/pull/157) · [Production](https://github.com/e6qu/fun-with-pipes/actions/runs/39004098429) · [docs](https://github.com/e6qu/fun-with-pipes/actions/runs/39004095234) · [remote-projection-moves-2026-10-17](measurements/remote-projection-moves-2026-10-17.json)

## Released stream caches and moved closure captures (PR #156)

Remote stream positions now own and release their saved values after the last
reader. Retaining an old iterator deliberately keeps its history. Unique closures
move captures into calls instead of retaining them again; shared closures keep
separate owners. At 16,384 received integers, retain counts fall from 81,921 to
49,154 versus cache ownership alone. Counts remain higher than the earlier
tracing-dependent path; connection/queue ownership follows in later deliveries.

[PR #156](https://github.com/e6qu/fun-with-pipes/pull/156) · [Production](https://github.com/e6qu/fun-with-pipes/actions/runs/38996879616) · [docs](https://github.com/e6qu/fun-with-pipes/actions/runs/38996879603) · [remote-client-capture-moves-2026-10-17](measurements/remote-client-capture-moves-2026-10-17.json)

## Shared remote reads and bounded chain cleanup (PR #155)

Repeated reads of a remote position preserve the same value. Combining its
unread source and completed result saves eight bytes per position (24 → 16).
Record/optional/tuple chains release through loops rather than one recursive
cleanup call per link, with aliases preserved. This bounds the measured cleanup
stack growth; it does not guarantee constant stack for arbitrary source recursion.

[PR #155](https://github.com/e6qu/fun-with-pipes/pull/155) · [Production](https://github.com/e6qu/fun-with-pipes/actions/runs/38990872293) · [docs](https://github.com/e6qu/fun-with-pipes/actions/runs/38990872208) · [remote-stream-compact-2026-10-17](measurements/remote-stream-compact-2026-10-17.json) · [wrapped-chain-cleanup-2026-10-17](measurements/wrapped-chain-cleanup-2026-10-17.json)

## Service settings and iteration storage (PR #154)

Service settings and outgoing headers get scoped owners; eligible captures and
argument storage avoid heap records. `each` walks with a fold instead of building
and discarding a mapped result list. A million-element counting example uses
about half the elapsed time and one fewer result-node allocation per element
than the repaired old-definition control. The first attempt was slower; known
callback specialization resolved that measured regression.

[PR #154](https://github.com/e6qu/fun-with-pipes/pull/154) · [Production](https://github.com/e6qu/fun-with-pipes/actions/runs/38977201910) · [docs](https://github.com/e6qu/fun-with-pipes/actions/runs/38977126983) · [service-context-iteration-2026-10-16](measurements/service-context-iteration-2026-10-16.json)

## Owned decoded values and network resources (PR #153)

Decoded values, DNS/socket results and temporary network buffers gain explicit
owners and partial-failure cleanup. CPU tensor execution writes directly to its
result array: 8,193 F64 outputs no longer need a separate 65,544-byte temporary
and full copy. Input/workspace storage remains; this was a memory comparison,
not a timing comparison with C/Rust.

[PR #153](https://github.com/e6qu/fun-with-pipes/pull/153) · [Production](https://github.com/e6qu/fun-with-pipes/actions/runs/38958379514) · [docs](https://github.com/e6qu/fun-with-pipes/actions/runs/38955543617) · [service-values-2026-10-16](measurements/service-values-2026-10-16.json)

## Less temporary memory in hashing and numerics (PR #152)

Hash pipelines avoid temporary tuples/range lists and borrow array fields.
For the measured small/large hash programs, surrounding managed requests become
two and retains zero. Fixed numeric lanes eliminate eligible list/product/splat
storage; actual loops use registers/vector instructions. Paired C/Rust reports
retain remaining overhead and slower samples. These specific programs do not
establish free abstractions for arbitrary vectors or callbacks.

[PR #152](https://github.com/e6qu/fun-with-pipes/pull/152) · [Production](https://github.com/e6qu/fun-with-pipes/actions/runs/38901011355) · [docs](https://github.com/e6qu/fun-with-pipes/actions/runs/38901011298) · [vector-paired-2026-10-16](measurements/vector-paired-2026-10-16.json)

## Synchronous WASI ownership and streaming hashes (PR #151)

Synchronous WASI main/function/CLI entries can use checked ARC and release
module-owned values at shutdown. Native structural hashing feeds bytes directly
into FNV-1a instead of allocating an encoded buffer; output still agrees with
the interpreter. Hash-buffer allocation disappears, while surrounding pipeline
costs remain at this revision.

[PR #151](https://github.com/e6qu/fun-with-pipes/pull/151) · [Production](https://github.com/e6qu/fun-with-pipes/actions/runs/38872161681) · [docs](https://github.com/e6qu/fun-with-pipes/actions/runs/38872161673)

## Numeric zip intermediates and owned list/text results (PR #150)

Known numeric `zip | map` pipelines avoid temporary pairs and zip list nodes.
Returned lists still need storage. List/text constructors gain owned-result and
failure cleanup; WASI size checks preserve 32-bit request limits. Derivative
allocation/count savings are measured separately from timing; small cases can
still be slower.

[PR #150](https://github.com/e6qu/fun-with-pipes/pull/150) · [Production](https://github.com/e6qu/fun-with-pipes/actions/runs/38851567232) · [docs](https://github.com/e6qu/fun-with-pipes/actions/runs/38851565415) · [zip-maps-2026-10-16](measurements/zip-maps-2026-10-16.json) · [zip-map-cpu-2026-10-16](measurements/zip-map-cpu-2026-10-16.json)

## Owned processes and numeric mapped arrays (PR #149)

Process/pipe results and interrupted operations gain cleanup with correct signal
behavior. Numeric `map | array.from-list` skips temporary mapped list nodes while
preserving callbacks and traps. Direct numeric work improves substantially;
repeated derivative and tiny nested cases have their own mixed timings. Windows
process probes use native executable and handle rules.

[PR #149](https://github.com/e6qu/fun-with-pipes/pull/149) · [Production](https://github.com/e6qu/fun-with-pipes/actions/runs/38841142126) · [docs](https://github.com/e6qu/fun-with-pipes/actions/runs/38841118993)

## Record moves and application utilities (PR #148)

Unique flattened/boxed records transfer fields; shared aliases keep owners.
Working-directory, clock, empty-map/set and Boolean results get checked ownership.
Missing directories report errors in both engines and logs emit one newline.
The matrix output-pointer experiment was not adopted: smaller code did not give
a dependable speed improvement.

[PR #148](https://github.com/e6qu/fun-with-pipes/pull/148) · [Production](https://github.com/e6qu/fun-with-pipes/actions/runs/38825629531) · [docs](https://github.com/e6qu/fun-with-pipes/actions/runs/38825487182)

## Numerical precision and filesystem ownership (PR #147)

Six F64 solvers own scratch/results, and array loops borrow invariant data
addresses. Reverse differentiation preserves F128 seeds, weights and accumulated
derivatives without narrowing through F64. Console/environment/filesystem results
clean up on failure; paths reject embedded zero bytes before OS access. This
preserves precision and ownership, not universal numerical speed parity.

[PR #147](https://github.com/e6qu/fun-with-pipes/pull/147) · [Production](https://github.com/e6qu/fun-with-pipes/actions/runs/38814786923) · [docs](https://github.com/e6qu/fun-with-pipes/actions/runs/38814787519)

## Checked boundaries and numerical kernels (PR #146)

Checked C-library calls initially accept copied inputs and pointer-free results;
later #165 adds owned strings/records. Channel payload restrictions reject values
that could capture the channel. List transpose cleans partial columns; allocator
charging includes its first small allocation. Fixed-size copies expose matrix
vectorization and proved taskless programs omit scheduler ticks. An Intel
compiler abort passed an unchanged retry; its historical cause remains unknown.

[PR #146](https://github.com/e6qu/fun-with-pipes/pull/146) · [Production](https://github.com/e6qu/fun-with-pipes/actions/runs/38803349673) · [docs](https://github.com/e6qu/fun-with-pipes/actions/runs/38803349640) · [numerical-memory-modes-2026-10-15](measurements/numerical-memory-modes-2026-10-15.json)

## Infix arithmetic and numeric loop cleanup (PR #145)

`2 + 3 * 4` now uses standard mathematical precedence while functions remain
curried and single-argument. Proven bounded internal array increments avoid
per-element cleanup; ARC omits tracing liveness barriers. Benchmark order is
rotated, and tutorial source/output copies agree again. The sampled fused
reductions allocate no intermediate storage; changed timing methods prevent an
isolated before/after speed claim.

[PR #145](https://github.com/e6qu/fun-with-pipes/pull/145) · [Production](https://github.com/e6qu/fun-with-pipes/actions/runs/38779284746) · [docs](https://github.com/e6qu/fun-with-pipes/actions/runs/38779284697) · [ownership-performance-2026-10-15](measurements/ownership-performance-2026-10-15.json)

## Documentation rewrite (PR #142)

The guides/tutorials gained introductory explanations and explicit C/Rust
benchmark baselines. Tutorial fixes also repaired a C-buffer leak and incorrect
bill-remainder distribution. Merge `bbdbf8dc` matches PR head `4ea1b687`, but
was made **before CI finished**. The [production run](https://github.com/e6qu/fun-with-pipes/actions/runs/38752839908)
found a stale OpenAPI description expectation; [docs](https://github.com/e6qu/fun-with-pipes/actions/runs/38752840023)
also has its own record. PR #143 supplied the fixture repair; later accepted
#145 includes the corrected documentation/tutorial checks. The early merge
itself is not passing platform evidence.

[PR #142](https://github.com/e6qu/fun-with-pipes/pull/142)

## Accepted paired metadata allocations (PR #141)

[PR #141](https://github.com/e6qu/fun-with-pipes/pull/141) merged as
`41f30475c5e59951e784fe686aa6c69c7f2738e3`. Its tested head was
`f31f7b66b8ea625c86161cf2978732bcd9be310d`, with identical files.
[Four-platform derivative tests](https://github.com/e6qu/fun-with-pipes/actions/runs/38726490082)
and [both WebAssembly checks](https://github.com/e6qu/fun-with-pipes/actions/runs/38726508454)
passed at runtime revision `24620eadbcc8c03fa1aefc2190bf1af483720840`.
The linked PR and historical snapshot below retain its final gate records.

[PR #141](https://github.com/e6qu/fun-with-pipes/pull/141) · [Recorded measurements](measurements/ad-metadata-2026-10-15.json)

## Source identities

[Preparation records](preparation-records.md) retain the immutable commit/tag
mapping used by the documentation audit. Detailed job tables and merge bookkeeping remain in the
[November 8 snapshot](https://github.com/e6qu/fun-with-pipes/blob/f227830b0/docs/roadmap-history.md) and the
[pre-overhaul snapshot](https://github.com/e6qu/fun-with-pipes/blob/a33c8ba944635283899407349e3e3a761ed30db5/docs/roadmap-history.md).
It is historical evidence, not instructions for current work. Numerical samples
and acceptance records remain in the repository with their original identities.
