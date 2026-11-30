# Current work

Updated 2026-11-30. **Current work: last-owner proof across child cleanup.**
[PR #284](https://github.com/e6qu/fun-with-pipes/pull/284) is merged as
`5d29fd7b78df4dbe4d3783a823ea5d17f555968a`. Its nine production jobs,
documentation and complete-log audit all pass at the tested head; the merged
and tested trees match. [Delivery receipts](development-receipts-2026-11-30.md)
retain exact identities, checks and the original failures. The current branch
is `child-cleanup-last-owner`.

**Next: measure remaining checked frees on the merged implementation, then
freeze one worthwhile child-cleanup extension before changing production code.**
The [investigation contract](measurements/child-cleanup-last-owner.md) separates
ordinary structural destruction from resource and closure cleanup. The previous
census identifies likely sites, but its counts and CPU shares predate #284.
Run the current-source census on native Linux ARM64/AMD64, inspect ordinary
assembly and preserve output, ownership, physical-free and observer controls.
No extension has been implemented or accepted yet.

## Local checks and repository hygiene

Focused census controls pass: seven tests under
`python3 scripts/local-guard.py python3 scripts/test-reference-count-lookups.py`
(0.08 s CPU, 0.25 s elapsed). Guarded `actionlint` on the census and dispatcher
workflows passes (3.11 s CPU, 6.19 s elapsed).
No local builds or performance measurements run for this batch. Use
`python3 scripts/local-guard.py COMMAND...` for serial bounded focused checks.
The census reuses ignored `/count-lookup-build/` and `/reference-count-lookups/`
outputs. Full builds, measurements and evidence reconstruction run on GitHub.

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
| 8 | In progress | #279 constructed-value proof; #280–283 diagnostics; #284 last-owner release with all gates | Four original RSS limits; measure remaining child-cleanup checks before extending the proof |

The [416 corrected memory executions](measurements/charged-memory-2026-11-28/README.md)
qualify coarse calibration but fail fine calibration. No service host/case
qualifies for the fine gate. The four historical RSS misses remain open.
Do not keep changing that observer to seek qualification.

## Historical receipts and preservation

[The latest receipts](development-receipts-2026-11-30.md) preserve #283–284
preparation and delivery. [Earlier receipts](development-receipts-2026-11-29.md)
retain #281–282; [November 28 receipts](development-receipts-2026-11-28.md)
retain #277–280. Old next actions are historical; this file is the live handoff.
[Delivery history](roadmap-history.md) and [measurement records](measurements/README.md)
retain original contracts and observations.

Preserve existing worktrees, stash `451bbf713d451f2d62d80fd7676839404875846a`
and backup `540b0682408d751afb6e439d58a3b887bdcba373`.
