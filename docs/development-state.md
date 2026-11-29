# Current work

Updated 2026-11-29. **Current work: refresh service CPU attribution after #276
and #279**, on `current-service-cpu-costs`, based on merged #281.

**Next: repair the bounded export of completed native collection `46210847850`,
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

The frozen source is `ee34aa55`, retained by
`roadmap/service-cpu-current-2026-11-29`. Both hosts pass sampler capability
checks and complete all 32 cases and 16 profiles per host. Jobs `141183993640`
and `141183993749` pass without compiler/profiler diagnostics; package notices
concern optional manual pages. New audit work explicitly checks the
recorded sampler settings and supplies a text-only view after full native-byte
verification on a runner. Guarded `python3 scripts/test-service-cpu-collect.py`
passes six tests, including six rehashed mutations;
`python3 scripts/test-service-cpu-samples.py` passes five tests. The repeated
collection-control check after sharing validation with replay passes too
(1.38 s sampled CPU, 2.69 s elapsed).

Guarded historical reconstruction stopped before extraction: the ARM archive
expands to 108,646,803 bytes, above its 64 MiB local bound. No local bound was
bypassed. That full check now runs only on GitHub with a fixed 128 MiB per-archive
budget. Prospective CPU exports use the runner's existing 256 MiB text budget,
1 GiB original unpacked limit and 20 MiB compressed export limit. No native
images or large recordings are downloaded locally.
Guarded actionlint passes both changed workflows (3.52 s CPU, 6.99 s elapsed),
and the updated documentation audit passes all 482 link sets and eight statuses.

Export `46211622687`, job `141186413031`, verifies and exports AMD64's 64,028,641
text bytes, then stops before extracting ARM64 because its original archive
expands beyond 1 GiB. The partial export is not complete evidence. Preserve this
failure and both original native artifacts. The repair hashes every archive
member in 1 MiB blocks and checks native ELF headers without materializing
recordings/images. Retained text stays below 256 MiB per host; compressed input
stays below 256 MiB, each streamed member below 1 GiB, and the export below 20 MiB.
Guarded `python3 scripts/test-service-cpu-collect.py` now passes eight tests,
including streamed data larger than the text budget, altered native hashes,
wrong native architecture, unsafe paths and text-budget rejection
(2.45 s CPU, 4.87 s elapsed). No service measurement is repeated.
Documentation `46211575868` has passed historical CPU reconstruction and is
still completing the remaining audit; its final result is pending.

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
