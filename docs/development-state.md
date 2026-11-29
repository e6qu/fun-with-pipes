# Current work

Updated 2026-11-29. **Current work: refresh service CPU attribution after #276
and #279**, on `current-service-cpu-costs`, based on merged #281.

**Next: collect both native hosts under the frozen current-source protocol,
and reconstruct all observations before selecting another optimization.**
[The protocol](measurements/current-service-cpu-costs.md) reuses the existing
four-peer workloads, sampler and independent audit. No compiler/runtime change
or new timing acceptance is selected yet. Old CPU shares predate both ownership
improvements and cannot describe current costs.

Local `python3 scripts/local-guard.py git diff --check` initially stopped because
the sandbox denied process sampling. With sampling permitted, the same bounded
command passed (0.00 s sampled CPU, 0.14 s elapsed). No limits changed. Focused
checks remain serial and guarded; full builds, measurements and full gates run
on GitHub. Existing worktrees and stashes remain intact.
Guarded `python3 scripts/check-roadmap.py` passes 482 link sets, 106 immutable
preparation pairs/tags and all eight roadmap statuses (0.64 s sampled CPU,
4.27 s elapsed).

## Verified #281 delivery

[PR #281](https://github.com/e6qu/fun-with-pipes/pull/281) squash-merged as
`f848db300871ed3951cdbd59f1dc0e2a1f99a1c4`. It and tested head
`2db33b0fef9c337b6ffe946094b0885bf521c78a` have identical tree
`2edf8cb770976802a9c55de80dfee9fce0a7fc1b`. The actual message is one line,
with no body or trailers. Local main was fast-forwarded cleanly before this branch.

- [Production `46193545159`](https://github.com/e6qu/fun-with-pipes/actions/runs/46193545159), attempt 1: all nine jobs pass.
- [Documentation `46193545214`](https://github.com/e6qu/fun-with-pipes/actions/runs/46193545214), job `141129539799`: pass.
- [Complete-log audit `46201627461`](https://github.com/e6qu/fun-with-pipes/actions/runs/46201627461), job `141154919701`: all ten reports pass. Linux has 257 logs per host; regular macOS 131 and ownership macOS 126; Windows has 57 logs covering 155 successful started targets per host.
- Audit artifact `15285738440`: 1,203,047 bytes, GitHub SHA-256 `b70a667f2077b3c36fc82e9c63f7cdd80a9ffabef18bcf70852a5f69a8b2558c`. Source/artifact/coverage checks ran on GitHub; no local archive verification is claimed.
- Duplicate postmerge `46201879541` and `46201879543` were cancelled after tree equality; cancellations are not gate evidence.

The [416 corrected executions](measurements/charged-memory-2026-11-28/README.md)
qualify coarse calibration on both hosts but fail fine calibration. Copy pairs
exceed 5% in 28/64 ARM64 and 25/64 AMD64 pairs; no service host/case qualifies
overall. The [175 initial executions](measurements/charged-memory-first-2026-11-28/README.md)
retain their two release-counter failures and original fine misses. The four
historical RSS misses stay open. Stop changing the observer to seek qualification.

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
| 8 | In progress | #279 constructed-value proof and all gates; #280 accounting and #281 resolution diagnostics | Four original RSS limits; refresh current executed costs before choosing the next change |

## Historical receipts and preservation

[The previous handoff](development-receipts-2026-11-28.md) preserves #277–280
preparation, failures and final receipts. Its old next actions are historical.
[Delivery history](roadmap-history.md) and [measurement records](measurements/README.md)
retain older contracts and observations; they are not a queue to repeat.
Preserve existing worktrees, stash `451bbf713d451f2d62d80fd7676839404875846a`
and backup `540b0682408d751afb6e439d58a3b887bdcba373`.
