# Reference-count lookup caller census

This census attributes logical metadata lookups to every direct caller, then
classifies the returned slot before that caller changes it. It is intended to
identify a worthwhile ownership improvement. It does not measure elapsed time
or assign CPU time to callers.

Both native Linux hosts pass thirty application cases and nine controls in
[run 46527676669](https://github.com/e6qu/fun-with-pipes/actions/runs/46527676669):
ARM64 job `142232986782` and AMD64 job `142232987445`. Source
`0e8ce15ac51aa77ed48f4c41097e39965ec9d53b` is frozen by
`roadmap/count-lookups-callers-reuse-2026-12-01`. The
[protocol](../lookup-callers.md) was committed at `8f3599f2` before implementation.
Compiler, runtime, library and measured applications match merged #286,
`061a61ef93b0d29368f0c86b8c97711d8f98d780`.

Both hosts use Ubuntu GCC 13.3.0. The ARM64 runner exposes four Neoverse-N2
CPUs; the AMD64 runner exposes four Intel Xeon 6975P-C CPUs. Ordinary assembly
uses O2; observed service builds use O1 and O2, and HTTP uses O2. Exact commands
and flags are retained in the reports.

## Reading the observations

The service has twelve direct callers, including callable frames and owned
channel send/receive. HTTP adds stream-reader release and six generated
fresh-tree helpers, for nineteen callers. The inventory includes calls that
execute zero times; neither unused functions nor inactive conditional branches
are silently removed from the report.

| Returned slot state | Meaning before the caller acts |
|---|---|
| No slot | The value has no count slot, for example an immediate or unmanaged address. |
| Zero | A managed slot exists but has no counted owner. |
| Unique | The count is one; this can permit destructive reuse or final release. |
| Inline shared | Counts 2–254 fit directly in the slot. |
| Wide | Slot value 255 refers to a larger count stored separately. |

A fresh-value check can observe zero and then establish one owner. A duplicate
operation can observe one owner and establish sharing. Thus these columns are
lookup outcomes, not numbers of allocations or final owners. The same allocation
can appear in many events. Zero-count storage and uncounted-boundary validation
are not automatically unnecessary work.

Every diagnostic wrapper performs the original lookup once and returns the
identical pointer. Its before/after delta must equal one in the independent
global slot counter. All caller/outcome totals must sum to that global total.
Ordinary O2 programs contain no caller counters; observed O1/O2 programs retain
the existing output, allocation-request and managed live/peak checks. Service
observations agree between optimization levels; HTTP scheduling can vary.

## The dominant callers

Both hosts report identical distributions for every observed case, including
HTTP in this run. Release and duplicate operations account for 72.52–75.93% of
large-service logical lookups and 75.79% of the 256-request HTTP case. Their
shared-owner work cannot simply be removed: decrements and retains preserve
the required lifetimes.

| Ordinary workload input, observed at O2 | All lookups | Release-last calls | Duplicate calls | Their calls returning no slot | No-slot share of all lookups |
|---|---:|---:|---:|---:|---:|
| Service, 4,096 items, delivery | 843,849 | 364,577 | 253,969 | 49,177 | 5.83% |
| Service, 4,096 items, cancellation | 794,697 | 345,121 | 240,657 | 45,081 | 5.67% |
| Service, 4,096 items, expiration | 663,610 | 299,034 | 204,813 | 49,177 | 7.41% |
| Service, 4,096 items, error | 454,884 | 196,706 | 133,183 | 24,591 | 5.41% |
| HTTP, 64 requests | 279,913 | 127,136 | 84,966 | 68,755 | 24.56% |
| HTTP, 256 requests | 1,116,841 | 507,296 | 339,174 | 274,195 | 24.55% |

For example, the HTTP case performs 183,234 release-last calls and 90,961
duplicate calls that return no slot. Their sum, 274,195, is 24.55% of 1,116,841
logical lookups. These calls perform no reference-count update. The result
identifies an investigation target; it does not establish that all such
lookups can be omitted or predict the time saved by doing so.

The outcome distributions distinguish real sharing from no-op entries. For
4,096-item delivery and 256-request HTTP, the leading callers observe:

| Application | Caller | No slot | Zero | Unique | Inline shared | Wide |
|---|---|---:|---:|---:|---:|---:|
| Service | Release-last | 45,071 | 0 | 69,643 | 238,331 | 11,532 |
| Service | Duplicate | 4,106 | 0 | 57,353 | 180,981 | 11,529 |
| Service | Last-owner query | 12,289 | 0 | 69,640 | 8,192 | 0 |
| Service | Fresh-owner initialization | 0 | 73,740 | 8,193 | 0 | 0 |
| HTTP | Release-last | 183,234 | 0 | 75,849 | 248,213 | 0 |
| HTTP | Duplicate | 90,961 | 0 | 89,650 | 158,563 | 0 |
| HTTP | Last-owner query | 18,740 | 0 | 64,574 | 22,791 | 0 |
| HTTP | Fresh-owner initialization | 256 | 76,619 | 12,826 | 0 | 0 |

The next two callers are the last-owner query and fresh-owner initialization.
For large delivery they contribute 90,121 and 81,933 lookups; for HTTP with 256
requests they contribute 106,105 and 89,701. Fresh-owner initialization observes
both zero and already-unique slots, so treating every invocation as a new
allocation would be incorrect. `fwp_rc_drop`, `fwp_rc_share` and
`fwp_rc_unique_mut` execute zero direct lookups in every measured application
case. HTTP's stream-reader release and fresh-tree helpers 1, 4 and 5 also have
explicit zero observations; helpers 0, 2 and 3 execute.

The next proof question is which no-op release/duplicate entries the compiler
can rule out before runtime. The no-slot category does not distinguish small
immediates from static values or heap storage without count metadata. Generated
zero-capture functions have static closure storage, so this distinction matters:
an immediate-value fast path alone need not cover them. Resolve the value classes
and their owning call sites, and inspect ordinary assembly, before freezing a
production change. The current census selects no optimization and reopens
neither rejected final-free extension.

## Ordinary code still performs the checks

The three leading callers are release-last, duplicate and last-owner query,
ranked by aggregate O2 counts within each application. The runner-generated
review keeps up to two standalone variants (180 lines each) and two matching
debug-scope windows per caller. Omitted variants/scopes are counted explicitly;
the complete ordinary assembly remains in the archive. Debug-scope counts are
not executed calls or machine-instruction counts.

On both architectures the service's standalone release-last and duplicate
helpers call `fwp_rc_slot` before testing its result. The service has no
standalone last-owner-query symbol, but its matching scopes in free helpers
still call the slot lookup and test the count. Absence of that standalone
symbol therefore does not imply absence of work.

HTTP's standalone release-last helper instead contains the slot lookup inline:
heap-range checks, metadata/count-slot checks, small-allocation index calculation,
then the ownership-count decision. Both ARM64 and AMD64 exhibit this layout.
Inlining removes a function-call boundary, not the underlying metadata work.
The same logical count can therefore correspond to different machine code in
the two applications. No elapsed-time saving is inferred from these excerpts.

## Controls and reproducibility

Four existing global-observer controls remain independent of the caller layer.
The five caller controls include a successful known-state exercise and four
deliberate faults: an extra actual lookup, an omitted event, a misclassified
event and an omitted physical release. Every faulty variant exits with status
83 before application execution.

The known-state exercise uses null and unmanaged values, then real small and
big allocations. Each allocation moves from zero to one owner, to inline
sharing, to 301 owners using a wide count, and back to one owner. It checks
uniqueness before reusing storage in place and checks physical release. Four
rounds restore initial managed live storage. Synthetic probes use a separate
control-only category; all counters and managed peak reset before the application.
The application then reproduces the unperturbed counts and ownership totals.

The first collector, `3398ffa90e1f8f5f3a39c0e98d680e118197e436`, passed native
[count collection](https://github.com/e6qu/fun-with-pipes/actions/runs/46520451999)
and [export](https://github.com/e6qu/fun-with-pipes/actions/runs/46522258074).
Source review then found that its ordinary payload write/read could be optimized
away. The corrected collector makes those accesses volatile. Both native hosts
reran all cases and controls successfully and reproduced every original caller
distribution. The frozen protocol and production code did not change; the
original run establishes counts, while the corrected control establishes the
payload reuse exercise.

[Export 46532627424](https://github.com/e6qu/fun-with-pipes/actions/runs/46532627424),
job `142250267290`, verifies original archive hashes and native executable
identities before exporting text. Exact generated sources, commands, outputs,
inventories, caller totals and control failures reconstruct independently.
The exported text view reconstructs again after native images are removed.
Artifact `15432403082` is 14,737,505 bytes with SHA256
`b415c8bd36aa23d61793339c62676bf29c84ebb08653da782add46f020c08783`.
The exporter is `b533744d48fc2ec008a4b6d7ba0d087544d8126f`, frozen by
`roadmap/count-lookups-caller-review-2026-12-01`. It passes nine focused caller
tests and produces the bounded ordinary-assembly review on the runner. The
[earlier corrected export](https://github.com/e6qu/fun-with-pipes/actions/runs/46529518287)
also passed native/text verification before this review output was added.

The saved archive contains 2,146 entries, 15,277,649 compressed bytes and
108,299,600 expanded bytes. Bounded local checks verify the export hash, metadata
and byte-identical ordinary C against the preceding helper census. The saved
reader reconstructs the complete observations and 125,761-byte assembly review
on a GitHub runner; the [#288 documentation gate](../../development-receipts-2026-12-01.md#pr-288-delivery)
passes with that reconstruction.

For 4,096-item delivery, both hosts report 73,750 allocation requests totaling
2,425,128 bytes, 320 initial/final managed live bytes and 1,016,280 peak charged
bytes. HTTP with 256 requests reports 87,376 requests totaling 2,288,521 bytes,
zero initial/final managed live bytes and 6,368 peak charged bytes. These are
instrumented allocation/live-storage observations, not process RSS or timing.

PR #287 merged the collector after all nine production gates and documentation
passed. The merged tree matches the tested head. The
[complete-log/native-artifact audit](https://github.com/e6qu/fun-with-pipes/actions/runs/46564589961)
also passes; all ten receipts and the empty issue list are retained in
[delivery-audit.zip](delivery-audit.zip), with [artifact metadata](delivery-audit.json).
Its 1,203,870-byte archive has SHA256
`8942f636d2171abb50d2d95879a26a285ecc1ab0a8cfc33ae1f9fa1b718f6e3b`.
Merged PR #288 delivers this retained evidence.
Original timing/RSS misses and previously rejected optimizations remain open.
