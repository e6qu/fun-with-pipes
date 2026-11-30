# Current work

Updated 2026-11-30. **Current work: retain and deliver the bounded runtime-helper
census.** Branch: `runtime-helper-census`. The [native result](measurements/runtime-helper-census-2026-11-30/README.md)
passes on Linux ARM64/AMD64: sixty service/HTTP cases and sixteen fault controls.
Each complete service case frees weak metadata once; HTTP never invokes this
helper. No runtime optimization or elapsed-time benefit is claimed.

**Next: finish runner-side retention, inspect ordinary assembly, then publish
this coherent batch with all final gates.** Established read-only export
`46472377562`, job `142037407798`, is queued at the cleaned head `f615eb26`.
It verifies both original native
archives and the filtered text. Retain its bounded export and inspect ordinary
assembly under the local guard, then reconstruct the permanent reader on CI.
The nine production jobs,
documentation and complete-log/native-artifact audit remain required before
merge. Standing authorization covers publication, fixes and squash merge.
The established exporter now also has a direct manual entry point with the same
required run/source/kind inputs and identical verification steps; validate that
route independently of the large numerical-workflow dispatch graph.

## Current result and scope

The [protocol](measurements/runtime-helper-lookups.md) was frozen at `b4ed7d0d`
before implementation. Collector `a6df5fe129888dfd387c4297a4e7437ace0d6b21`, tag
`roadmap/count-lookups-runtime-helper-2026-11-30`, runs against merged #285,
`cf9863c4710057011672f448417a7406c5112614`, with identical compiler, runtime,
library and application source. [Run 46459949620](https://github.com/e6qu/fun-with-pipes/actions/runs/46459949620)
passes ARM64 job `141993119895` and AMD64 job `141993120487`, including independent
reconstruction. O1/O2 service counts agree on both hosts.
Guarded complete-log review covers 755,462 ARM64 bytes and 756,000 AMD64 bytes
(0.17 s CPU, 3.98 s elapsed). No unexpected diagnostics appear; each log's sole
failure-pattern match is the printed dependency-retry script text.

The helper makes 12,289 calls in large delivery/cancellation/expiration cases,
but only one final recheck; the error case makes 8,195 calls and one recheck.
Final rechecks are 0.000119–0.000220% of large-service logical lookups. All HTTP
helper counters are zero. Generated-parent counts do not establish helper-internal
execution counts. A weak-metadata final-free optimization is not selected.
Future investigation must address more substantial remaining lookup work from
executed attribution and ordinary code; unchanged timing reruns are not new work.

The observer counts entry/final lookup deltas, shared and final releases,
live/expired targets and physical-release confirmation. Native controls cover
null input, live/expired actual channels, wide counts, repeated reuse, extra
lookups, omitted observer events and omitted physical release. New broken
helper variants fail with status 82 before application execution; the known
control restores storage and reproduces unperturbed application observations.

The PR also adds a permanent evidence reader, ordinary-assembly excerpts checked
against the retained full disassembly, a documentation gate and an
ignore rule for `/resource-value-review/`. No production source changes are made.

## Validation and resource handling

Focused local checks run serially through `python3 scripts/local-guard.py`:

- `python3 scripts/test-runtime-helper-lookups.py`: five controls pass
  (0.10 s CPU, 0.25 s elapsed), including the new ordinary-assembly selector.
- `python3 scripts/test-reference-count-lookups.py`: eight historical controls
  pass (0.11 s CPU, 0.25 s elapsed).
- `actionlint .github/workflows/numerics.yml .github/workflows/reference-count-lookups.yml .github/workflows/roadmap.yml`:
  final workflow scope passes (3.39 s CPU, 6.83 s elapsed). The unused
  write-enabled retention workflow is removed.
- `python3 scripts/check-roadmap.py`: the prepared report passes 497 link sets,
  106 immutable records and eight steps (0.41 s CPU, 3.14 s elapsed); retained
  evidence still needs the final documentation audit after publication.
- `git diff --check`: passes (0.00 s CPU, 0.13 s elapsed). Four changed Python
  collector/reader files parse (0.00 s CPU, 0.13 s elapsed).
- `git diff --exit-code cf9863c4 -- src runtime lib tests/fixtures/weak_callback_service.fwp examples/server/api.fwp`:
  production/compiler/application equality passes (0.00 s CPU, 0.01 s elapsed).
- Guarded equality against #285 for `numerics.yml`, `resource-value-review.yml`
  and `export-resource-value-evidence.py` passes (0.00 s CPU, 0.13 s elapsed).
  The final export dispatch uses that unchanged workflow path; queued export
  `46470042455` from the earlier workflow graph was superseded without execution.
- Guarded `git check-ignore --no-index` probes confirm generated export/census
  outputs are ignored and retained reports/source are trackable (0.00 s CPU,
  0.13 s elapsed).

All builds, native collection and complete reconstruction stay on GitHub. Local
free space temporarily fell below 64 GiB; checks and large downloads stopped.
Only redundant #285 temporary archives were removed. When free space recovered,
focused checks resumed under the unchanged guard. No limits were raised.
The generated target directory contains no build output.

HTTPS publication rejected workflow changes because its credential lacks workflow
scope. Publication succeeds with the existing verified `e6qu` SSH identity, with
no credential/configuration changes. Dispatch `46459708115` against the old
branch was cancelled. Queued retention `46461228901` was superseded to include
assembly excerpts; queued AMD64 retention `46462027088` was moved to the ARM64
byte-audit lane. That queued job, `46463411413`, was subsequently cancelled for
macOS `46466814578`, which also remained unassigned. All were cancelled before
execution. With local disk reserve recovered, use the established read-only
exporter; the unused publication workflow is removed. None of these attempts
reruns the native census. No scheduling/permission annotation or pending approval
was reported. The old October 16 run `38888712709` remains listed in progress
despite all 24 jobs being completed (failure/skipped). Its metadata was preserved
under the guard (0.10 s CPU, 1.73 s elapsed); GitHub rejected cancellation because
the run is already completed internally. The attempt changed no job or artifact.

## Preceding delivery

[PR #285](https://github.com/e6qu/fun-with-pipes/pull/285) merged as `cf9863c4`.
All nine exact-head production jobs, documentation and complete-log/native-artifact
audit pass with identical tested/merged trees; [receipts](development-receipts-2026-11-30.md#pr-285-delivery)
retain identities and preservation checks. Its structural optimization is
rejected and removed: ARM64 HTTP frames grow and the cross-host benefit rule
fails. Original setup failures, noisy comparisons and all saved evidence remain.
Shipping compiler/runtime/library source still matches #284, `5d29fd7b`.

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
| 8 | In progress | #279 constructed-value proof; #280–283 diagnostics; #284 last-owner release; #285 rejected-extension evidence and cleanup controls; all gates | Four original RSS limits; deliver the bounded weak-helper census before further selection |

The [416 corrected memory executions](measurements/charged-memory-2026-11-28/README.md)
qualify coarse calibration but fail fine calibration. No service host/case
qualifies for the fine gate. The four historical RSS misses remain open.
Do not keep changing that observer to seek qualification.

## Historical receipts and preservation

[The latest receipts](development-receipts-2026-11-30.md) preserve #283–285
preparation and delivery. [Earlier receipts](development-receipts-2026-11-29.md)
retain #281–282; [November 28 receipts](development-receipts-2026-11-28.md)
retain #277–280. Old next actions are historical; this file is the live handoff.
[Delivery history](roadmap-history.md) and [measurement records](measurements/README.md)
retain original contracts and observations.

Preserve existing worktrees, stash `451bbf713d451f2d62d80fd7676839404875846a`
and backup `540b0682408d751afb6e439d58a3b887bdcba373`.
