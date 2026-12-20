# Service dispatch delivery and preparation receipts

This file preserves the preceding handoff as historical evidence. Its old next
actions are superseded by [the live handoff](development-state.md).

## PR 288 delivery

The repository owner squash-merged [PR #288](https://github.com/e6qu/fun-with-pipes/pull/288)
at 2026-12-01T10:52:46Z as `69e01f81e6f143032df45f7caf3850ff49c5c377`.
Tested head `7d552db9545a0106d1bef1506a2a987da2ddc37d` and the merge both have
tree `be85b24c47a2b7dc277b354ec75d1d1d00e12e97`. The actual one-line subject is
`Reduce service dispatch overhead with direct stopping folds (#288)`, with no
body. The [measured results](measurements/service-dispatch-2026-12-01/README.md)
pass every large-service benefit comparison. One small AMD64 and four ARM64 HTTP
comparisons fail copy qualification, so combined performance acceptance remains
open. The same PR delivers the retained [direct-caller evidence](measurements/lookup-callers-2026-11-30/README.md)
that #287 left pending.

All nine production jobs pass in [run 46579704541](https://github.com/e6qu/fun-with-pipes/actions/runs/46579704541),
attempt 1, at the exact tested head:

| Job | ID |
|---|---|
| Linux AMD64 `test (ubuntu-latest)` | `142410874104` |
| Linux ARM64 `test (ubuntu-24.04-arm)` | `142410874196` |
| macOS ARM64 `macos (macos-15)` | `142410874221` |
| macOS AMD64 `macos (macos-15-intel)` | `142410873895` |
| macOS ARM64 ownership `macos_ownership (macos-15)` | `142410874141` |
| macOS AMD64 ownership `macos_ownership (macos-15-intel)` | `142410874130` |
| Windows AMD64 `windows / native (windows-2025)` | `142410874276` |
| Windows ARM64 `windows / native (windows-11-arm)` | `142410874211` |
| C/Rust benchmarks `bench` | `142410874187` |

[Documentation 46579681585](https://github.com/e6qu/fun-with-pipes/actions/runs/46579681585),
job `142410795896`, passes at the same head, including reconstruction of the
saved dispatch and caller evidence. Before merge, [audit 46590900413](https://github.com/e6qu/fun-with-pipes/actions/runs/46590900413),
job `142448235390`, passes for that head. GitHub records its artifact
`15459307062` (`production-log-audit-all`) as 1,208,565 bytes with SHA256
`24790adf936a1eed382d3ad75c5844445a7456c4440863f3b0a60090748e6547`, matching
the size and hash in the PR description. That description records ten verified
source/log/coverage receipts, zero audit issues and a guarded local archive
check (0.13 s elapsed).

Unlike earlier deliveries, the post-merge runs on main were not cancelled.
[Production 46630966250](https://github.com/e6qu/fun-with-pipes/actions/runs/46630966250)
passes all nine jobs and [documentation 46630966208](https://github.com/e6qu/fun-with-pipes/actions/runs/46630966208),
job `142585072198`, passes at the merge commit, both on attempt 1.

These receipts were verified on 2026-12-20 through GitHub's run, job, commit and
artifact records, from a cloud checkout. The audit archive was not downloaded
again and no full build ran: `python3 scripts/local-guard.py python3
scripts/check-roadmap.py` stopped with `less than 64 GiB free disk` (57 GiB
free), and the limit was not bypassed. The preceding handoff was not updated
after the merge; it follows unchanged.

## Pre-delivery handoff (historical)

# Current work

Updated 2026-12-01. **Current work: one substantial whole-service dispatch PR.**
The user approved one project covering implementation, tests, measurements and
saved evidence, with at least 25% less complete service time as the target.
The [frozen protocol](measurements/service-dispatch.md) defines the reference,
semantic obligations and stop rules. Everything is in [PR #288](https://github.com/e6qu/fun-with-pipes/pull/288),
branch `service-dispatch-costs`, based on merged #287 (`f1e050e8`).

**Next: save the verified evidence and complete the final nine-job production
matrix, documentation and complete-log/native-artifact audit in PR #288.**
Native semantic and partial-preparation tests pass on both Linux architectures
in run `46573039609` at `bcb272b8`. Measurement run `46573575071` at `83e03db3`
meets every large-service benefit target: 53–76% less time on ARM64 and 59–78%
on AMD64. All forty RSS comparisons, managed-storage checks and all 64 compiler
comparisons pass. One small AMD64 and four ARM64 HTTP time comparisons fail copy
qualification, so combined performance acceptance remains open. Preserve these
failures; do not rerun unchanged timing or claim HTTP non-regression on ARM64.
The [readable result](measurements/service-dispatch-2026-12-01/README.md) also
records fresh C/Rust/Swift ratios, workload differences and original failures.

Export `46576801484` at `49b50474` successfully verifies all twelve original
artifacts and reconstructs every saved decision. Its final single-file 95 MiB
repository limit fails. Preserve all bytes by splitting the exact ZIP into
hash-checked 64 MiB parts; five focused archive/corruption controls pass locally.
The expanded plan also includes corrected WASI/browser run `46576052492` at
`49b50474`, now passing on both architectures (32 tests per host). Export
`46577597063` at `8af3a6f6` includes both failed and corrected WebAssembly runs.
The final export passes: seven original runs and fourteen artifacts reconstruct.
Artifact `15452938859` is 123,294,580 bytes, SHA256
`604331ea6c250400d457fdf2c49cd29d0efac9db4e2d4f52e50f04b9e43d824f`.
The saved ZIP contains 124,184,306 bytes in two hash-checked parts. Complete
original and export logs, metadata and source identities accompany the files.
Guarded download passed (0.64 s CPU/31.11 s elapsed); bounded retention/hash
verification passed (0.24 s CPU/0.48 s elapsed). Full reconstruction passed on
the runner; the documentation gate now repeats it from the committed parts.
No performance observation is changed by export.

The first WASI/browser run finds only the new instrumented long-list cases
failing: 20,000 nodes exceed the physical observer's fixed 16,384 allocation
slots; its exit runs the final live-allocation check before program completion.
All ordinary variants pass. The probe now uses 4,096 items on WASI/browser with
the same reference oracle; native long-list coverage remains 20,000. No runtime
or observer resource limit is raised. Both corrected native-host runs pass,
including ordinary/measured/omitted-shutdown/missing-Step variants at O1/O2,
WASI/browser, JSPI/Asyncify. Complete logs `142398708587` and `142398708615`
confirm the passing suites.
Complete native passing logs `142388607749` and `142388607807` confirm both new
tests and library documentation pass without unexpected diagnostics.

The implementation adds internal `list._fold-until`, direct known callbacks,
interpreter support and an explicit borrowed-input/owned-result contract. The
original callback, seed and list stay alive throughout traversal. Current state
is separately owned and protected through failure/cancellation. Tests compare
against the old library, including shared Steps, aliases, effects, early stop,
eager failures, overflow, unknown callbacks, suspension, weak seed lifetime and
cancellation. Deliberate missing releases and incomplete argument preparation
must fail their allocation/alias checks. Captured resource arguments are prepared
atomically so a later duplicate failure releases earlier copies.

Original unsuccessful runs remain part of the evidence plan:
- `46570445594` at `563c53a3`: a deliberate-fault text marker matched two helpers;
  scope it to the Step payload helper. The production comparison had passed up
  to that test error.
- `46571629725` at `cf8bfc39`: the new weak-lifetime fixture had an invalid pipe;
  corrected to explicit `modify (Cons alive)` before native execution.
- `46571634012` at `cf8bfc39`: peer collection rejected the new tag prefix before
  any service timing. Independent compiler sessions continued, including an
  AMD64 session-1 `generic-128` comparison that did not meet acceptance. Keep
  every original result; later measurements do not retroactively pass it.
- `46569320304` was superseded while queued and established no support.

The evidence exporter preserves complete logs and exact native artifact files,
including unsuccessful runs. Identical files share one stored copy; readers
restore and hash-check the original bytes without executing saved binaries.
Large export/reconstruction and all compiler builds run on GitHub runners.

Focused local checks use `python3 scripts/local-guard.py`. Formatting, primitive
inventory (398 declarations, 388 symbols, zero unreviewed contracts), roadmap,
six service-decision controls, six compiler-cost controls and four existing
timing controls pass. Standalone generated-library documentation validation
passes without a compiler build (0.11 s CPU/0.37 s elapsed). Four archive
round-trip/corruption controls and compiler controls pass together with help
and whitespace checks (0.16 s CPU/0.47 s elapsed). These checks do not substitute
for native gates. Caller evidence reconstruction passes on documentation runners
`46570585575` and `46571595008`.

Final local inventory, roadmap, formatting and whitespace checks pass under the
guard (1.33 s CPU/4.55 s elapsed). The first inventory invocation omitted its
required baseline/output arguments and exited before doing work; the corrected
command uses `tests/fixtures/primitive-inventory-baseline.json` and writes only
`/tmp/fwp-dispatch-final-inventory.json`. No full local build or benchmark ran.

Root-only ignore entries cover generated `dispatch-*` directories; source and
permanent reports under `docs` remain trackable. A guarded commit was stopped
when external builds reduced free disk below 64 GiB. Under existing cleanup
authorization, only regenerable golangci-lint, Miri, pnpm, pre-commit and GitHub
response caches were removed. Active external builds, source and all measurement
evidence were preserved. Free space recovered to 66.39 GiB before retrying.

Earlier acceptance results remain historical facts; no threshold is relaxed or
retroactively passed. The same PR includes pending caller evidence committed
with the protocol in `0e836a25`, before production edits. The complete nine-job
production matrix, documentation and complete-log/native-artifact audit remain
required at the final head before delivery.

## Merged collector and remaining acceptance

The user merged [PR #287](https://github.com/e6qu/fun-with-pipes/pull/287).
All nine production jobs in `46527644001` and documentation `46527643710`
pass at `0e8ce15ac51aa77ed48f4c41097e39965ec9d53b`. GitHub confirms the merged
and tested trees both equal `252c738856a1cc05e59c85f2c165d90b3553d7ae`.
The actual squash subject is one line with no body:
`Attribute remaining reference-count lookups to every direct caller (#287)`.
Complete-log/native-artifact audit `46564589961`, job `142360265588`, passes.
All ten source/log/coverage receipts and `issues-all.json == []` are verified.
Artifact `15447722008` is retained in the caller report as `delivery-audit.zip`
with metadata in `delivery-audit.json`: 1,203,870 bytes, SHA256
`8942f636d2171abb50d2d95879a26a285ecc1ab0a8cfc33ae1f9fa1b718f6e3b`.
Guarded receipt verification passed (0.19 s CPU/3.48 s elapsed); the audit's
complete log has no unexpected diagnostics. All merged-collector gates pass.

Protocol `8f3599f2` precedes original collector `3398ffa9`. Review found its
known-state payload store/read could be optimized away; corrected collector
`0e8ce15a` uses volatile accesses. Native run `46527676669` passes sixty cases
and eighteen controls and reproduces every original caller distribution on both
hosts. Initial census `46520451999` and export `46522258074` preserve the original
counts but do not establish observable payload reuse. Initial production
`46522896187` was deliberately cancelled after publishing the correction.

The bounded assembly selector and two additional focused tests are published
at `b533744d48fc2ec008a4b6d7ba0d087544d8126f`, on `lookup-callsite-review`, tagged
`roadmap/count-lookups-caller-review-2026-12-01`. Export `46532627424` passes all
nine caller tests and native/text reconstruction against collector `0e8ce15a`.
Complete census/export logs have no unexpected diagnostics. Ordinary service
helpers retain slot calls; HTTP release-last inlines the metadata checks.
Release/duplicate no-slot events account for 24.55% of all 256-request HTTP
lookups. If this candidate is selected after the roadmap review, distinguish
immediate, static-closure and other uncounted values before selecting compiler
omissions. These counts are not evidence of a speedup.

## Retained evidence and local resources

The user authorized disk cleanup. Removed only Git-ignored emulator debug/release
build outputs (no active build) and regenerable uv, Playwright, Go and Zig caches.
Sources, worktrees, guest images, historical evidence, stash and backup remain.
Free space increased from about 51.5 GiB to 66.2 GiB, recovering about 14.7 GiB.
Earlier local guard refusals below 64 GiB remain valid; no limits were changed.

With the reserve restored, guarded fetch passed (0.62 s CPU/2.23 s elapsed),
and branch synchronization preserved every pending working file (0.00 s/0.13 s).
The branch was synchronized to merged main before protocol preparation. Review
tooling, report, reader and documentation workflow step are now committed in
`0e836a25`. Local main itself has not yet been advanced. Full reconstruction
and final delivery gates remain GitHub checks for the combined PR.

Guarded download of artifact `15432403082` passed (0.14 s/5.15 s). Its exact
14,737,505-byte export has SHA256
`b415c8bd36aa23d61793339c62676bf29c84ebb08653da782add46f020c08783`.
`python3 scripts/local-guard.py python3 /tmp/retain-fwp-callers.py
/tmp/fwp-lookup-callers-export.zip 14737505 <the SHA256 above>` passed
(0.08 s CPU/0.24 s elapsed). The retained archive has 2,146 entries and
108,299,600 expanded bytes. Bounded checks verify hash, metadata, caller/control
coverage and ordinary C equality against the previous helper census. The saved
reader's full reconstruction remains a runner check, not a local success claim.

Original focused checks passed serially under `python3 scripts/local-guard.py`:
`python3 scripts/test-lookup-callers.py` (7 tests, 1.20 s CPU/2.40 s elapsed),
`python3 scripts/test-runtime-helper-lookups.py` (5 tests, 0.12 s/0.25 s), and
`python3 scripts/test-reference-count-lookups.py` (8 tests, 0.11 s/0.25 s).
The first caller-test run caught and fixed an assertion's declaration-format
mismatch. The expanded nine-test caller suite passes on the export runner.
Original timing/RSS misses remain open; the selected production candidate is
the direct service traversal described above.

After cleanup, `python3 scripts/local-guard.py python3 scripts/test-lookup-callers.py`
passes all nine tests (1.13 s CPU/2.21 s elapsed).
`python3 scripts/local-guard.py python3 scripts/check-roadmap.py` passes 499 doc
link sets, 106 immutable anchors and eight steps (0.37 s/2.87 s). The saved
evidence and review tooling are committed in `0e836a25` and included in PR #288.

## Previous delivery: #286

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

## Previous delivery checks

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
| 8 | In progress | #279 constructed-value proof; #280–283 diagnostics; #284 last-owner release; #285 cleanup controls; #286 helper census; all gates | Four original RSS limits; validate the whole-service dispatch candidate against its 25% time target |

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
