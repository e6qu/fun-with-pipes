# Current work

Updated 2026-12-01. **Current work: one substantial whole-service dispatch PR.**
The user approved a project targeting at least 25% less whole-service time and
explicitly requested one PR for implementation, tests, measurements and evidence.
The [frozen protocol](measurements/service-dispatch.md) defines the reference,
selected direct early-stopping traversal, semantic obligations and stop rules.

**Next: finish native correctness, including partial argument-preparation failure,
and inspect the complete service comparison already running on both architectures.**
Protocol and pending caller evidence were committed before production edits in
`0e836a25`. The branch is `service-dispatch-costs`, based on merged #287,
`f1e050e84844c8ae344c039a977178ad06e7cce1`. The entire project is in [PR #288](https://github.com/e6qu/fun-with-pipes/pull/288),
currently a draft while correctness and performance checks are completed.

The first candidate adds internal `list._fold-until`, direct known callbacks,
interpreter support and an explicit borrowed-input/owned-result contract. The
original callback, seed and list stay alive throughout traversal. Current state
is separately owned and protected through failure/cancellation. Tests compare
against the old library, including shared Steps, aliases, effects, early stop,
eager failures, overflow and a deliberate missing release. These changes have
not yet passed compiler or runtime checks; they are not verified support or a
performance result. Full compilation, tests and measurements run on GitHub.

Local guarded checks passed: `cargo fmt --all` (1.04 s CPU/2.03 s elapsed),
and whitespace, primitive inventory and roadmap checks together (0.42 s/3.33 s).
The inventory verifies 398 declarations, 388 symbols and zero unreviewed runtime
contracts. These checks do not establish native correctness.

Earlier acceptance results remain historical facts; no threshold has been relaxed
or retroactively passed. The one PR includes the previously saved caller evidence.

Focused two-architecture check run `46569320304` was submitted at candidate
`42d9f663`; both jobs remained queued while measurement tooling was prepared.
Run `46569320304` was superseded while still queued by `46570445594` at
`563c53a3`. The expanded candidate also tests unknown callbacks, suspension and cancellation,
and saves its native probe artifacts. Six service-decision controls and six
compiler-cost controls pass locally under the guard. Combined formatting,
controls and roadmap validation passed (1.83 s CPU/6.13 s elapsed).

The native measurement workflow now builds reference and candidate independently,
checks unchanged application fixtures, records ordinary balanced service/HTTP
sessions and separate ownership observations, and reconstructs decisions from
saved raw outputs. It includes contemporary C/Rust/Swift peers and all sixteen
compiler inputs. None of these performance measurements has run yet.

To free runner capacity, duplicate post-merge run `46564451105` was cancelled
after re-verifying identical merged/tested trees and all nine passing gates at
`0e8ce15a`. The stale October run `38888712709` has no unfinished jobs; GitHub
rejected its cancellation with HTTP 409 because it is not actually running.

Native ARM compilation at `563c53a3` passes. The old implementation passes native
O1/O2 comparison and the direct traversal passes O1, including the allocation
ledger, before the deliberate-leak test fails because its text marker matched
two helpers. The fix scopes the injection to `fwp_loop_payload`; it does not
change production code. Full log: `/tmp/fwp-dispatch-first-arm.log`. Native
artifact `15451055384`, 781,014 bytes, SHA256
`13933636f1228700e49cace2ddbd65c106f3bd9f3d158199536efba9ce1eb404`, was downloaded
under the guard (0.05 s CPU/2.04 s elapsed). The complete expanded suite still
requires a passing run. The new cases observe weak seed lifetime and an unknown
resource-bearing callback; WASI/browser ownership tests also compare this
fixture against the original raw interpreter and inject a missing Step release.

Standalone library documentation validation passed under the guard with no
compiler build: `CARGO_MANIFEST_DIR="$PWD" rustc --edition=2021 --test
tests/stdlib_doc.rs -o /tmp/fwp-dispatch-stdlib-doc`, then its single test
(0.11 s CPU/0.37 s elapsed). The generated documentation is current.

The scoped control repair and expanded tests were published at `cf8bfc39`, tagged
`roadmap/service-dispatch-candidate-2026-12-01`. Correctness run `46571629725`
finds a type error in the new weak-lifetime fixture before executing either
implementation; use explicit `modify (Cons alive)` instead of its invalid pipe.
Whole-service/peer/compiler run `46571634012` is building both exact compilers.

Review also found that direct captured callbacks prepared captures and elements
in separate spans. A later element-duplicate failure could leave earlier copied
captures owned. The correction prepares the complete span atomically when both
captures and elements need owners, then releases the former state owner. Integer
captures keep their simpler path. A new native probe repeats normal and injected
failure calls, checks original aliases and the exact live baseline, and requires
a deliberately split preparation to fail. This repair is not yet runner-verified.

The capture cleanup repair is committed at `bcb272b8`; correctness run
`46573039609` includes both semantic comparisons and the new partial-preparation
probe. Initial measurement run `46571634012` fails at peer collection and
continues its independent compiler checks. The peer collector's tag whitelist
omits this project's new prefix; extend it to `roadmap/service-dispatch-` while
retaining exact tag/head equality. Its frozen timing and acceptance logic are
unchanged. Four existing timing controls and six service-decision controls pass
under the local guard (0.03 s CPU/0.25 s elapsed).

Root-only ignore entries now cover the new generated `dispatch-*` measurement
directories. `git check-ignore --no-index` verifies all eight output groups;
source files and permanent reports under `docs` remain trackable.

A later commit attempt was stopped by the unchanged local guard when external
builds reduced free space below 64 GiB. Removed only regenerable golangci-lint,
Miri, pnpm, pre-commit and GitHub response caches under the user's cleanup
authorization. Active external builds, source and all measurement evidence were
preserved. Free space recovered to 66.39 GiB before retrying guarded work.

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
