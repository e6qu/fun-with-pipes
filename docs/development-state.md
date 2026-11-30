# Current work

Updated 2026-11-30. **Current work: attribute the larger remaining reference-count
lookup costs before selecting another optimization.** Branch:
`lookup-callsite-attribution`, based on merged #286, `061a61ef93b0d29368f0c86b8c97711d8f98d780`.
Local main is synchronized. No new optimization or observation protocol is yet
implemented or frozen on this branch.

**Next: freeze a bounded direct-caller census against this baseline.** Inventory
the runtime callers of `fwp_rc_slot`, then specify executed caller counts and
whether the returned slot represents no count, a unique owner or sharing.
Require the category totals to reconcile with the independent global observer;
cover null/unmanaged values, real counted storage, wide counts, reuse and
missing/extra-event controls. Preserve ordinary service/HTTP outputs, O1/O2
agreement, exact generated-source reconstruction and uninstrumented assembly.
Use the existing representative service and HTTP cases; collect on native
GitHub runners. Choose an ownership improvement only after this attribution
identifies substantial avoidable work. Do not retry the rejected weak-metadata
final-free or structural cleanup extensions, or rerun unchanged timings.

## Latest delivery

[PR #286](https://github.com/e6qu/fun-with-pipes/pull/286) is squash-merged.
All nine exact-head production gates, documentation and complete-log/native
artifact audit pass. [Delivery receipts](development-receipts-2026-11-30.md#pr-286-delivery)
record the exact sources, equal trees, artifact hash and native coverage.
The two interrupted macOS jobs reran successfully; original cancellation records
and the Intel log remain preserved. No test or acceptance limit was relaxed.

The [helper census](measurements/runtime-helper-census-2026-11-30/README.md)
passes sixty service/HTTP cases and sixteen controls on native Linux ARM64/AMD64.
Each complete service case performs one final weak-metadata recheck; HTTP has
none. That is only 0.000119–0.000220% of large-service logical lookups. The result
does not justify a final-free optimization and establishes no elapsed-time gain.
The permanent reader reconstructs observations and ordinary-assembly excerpts
on GitHub. Compiler/runtime/library code remains identical to #284.

## Validation and local resources

The final audit is [46514065197](https://github.com/e6qu/fun-with-pipes/actions/runs/46514065197),
job `142184808076`, at tested head `0905f4cf2e806e1817680adb182910147b13ff31`.
It verifies all ten reports with `issues-all.json == []`. Guarded bounded
artifact hash/CRC/source/coverage checks pass (0.18 s CPU, 3.29 s elapsed).
All ten complete gate logs were reviewed: 3,599,165 bytes, no unexpected
diagnostics. Full builds and artifact reconstruction ran on GitHub.

The local guard stopped post-merge synchronization when external disk use took
free space below 64 GiB. Workloads remained stopped; no limits were changed and
no historical temporary evidence was deleted. GitHub independently confirmed
tested/merged tree equality and the one-line, empty-body squash message. After
free space recovered, the unchanged guard passed local verification and main
synchronization (0.00 s CPU, 0.13 s elapsed). The fetch had passed earlier
(1.09 s CPU, 3.00 s elapsed). Duplicate post-merge runs were cancelled only after
tree equality was verified. Existing worktrees, stash and backup are preserved.

The receipt-only handoff passes `python3 scripts/check-roadmap.py` under the
local guard, including the newly retained interruption record. Whitespace checks
also pass. These documentation changes are separate from the verified production
head and do not represent another optimization.

## Roadmap status

| Step | Status | Delivered | Remaining |
|---|---|---|---|
| 1 | In progress | #270 docs and fresh F64 stores | Original AMD timing acceptance |
| 2 | In progress | #271 captured maps and empty-owner transfer | Original noisy timing acceptance |
| 3 | In progress | #272 structured gradients and known callbacks | Original AMD timing acceptance |
| 4 | Verified | #273 ownership/peer comparisons and parser cleanup; all gates | Recorded comparison limits apply |
| 5 | Verified | #274 applications, compiler reports/growth, HTTP load; all gates | Recorded observation limits apply |
| 6 | In progress | #275 borrowed types; application speed/memory targets; all gates | Four noisy growth comparisons |
| 7 | In progress | #276 nested lifetime borrowing, gains, diagnosis; all gates | Original noisy/RSS acceptance |
| 8 | In progress | #279 constructed-value proof; #280–283 diagnostics; #284 last-owner release; #285 cleanup controls; #286 helper census; all gates | Four original RSS limits; attribute larger remaining lookup costs before further selection |

The [416 corrected memory executions](measurements/charged-memory-2026-11-28/README.md)
qualify coarse calibration but fail fine calibration. No service host/case
qualifies for the fine gate. The four historical RSS misses remain open.
Do not keep changing that observer to seek qualification.

## Historical receipts and preservation

[The latest receipts](development-receipts-2026-11-30.md) preserve #283–286
preparation and delivery. [Earlier receipts](development-receipts-2026-11-29.md)
retain #281–282; [November 28 receipts](development-receipts-2026-11-28.md)
retain #277–280. Old next actions are historical; this file is the live handoff.
[Delivery history](roadmap-history.md) and [measurement records](measurements/README.md)
retain original contracts and observations.

Preserve existing worktrees, stash `451bbf713d451f2d62d80fd7676839404875846a`
and backup `540b0682408d751afb6e439d58a3b887bdcba373`.
