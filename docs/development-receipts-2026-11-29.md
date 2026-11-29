# Preparation and validation receipts, 2026-11-29

This is a historical snapshot before PR #282's final all-host log audit.
Its pending statuses and next actions are superseded by [the live handoff](development-state.md).

# Current work

Updated 2026-11-29. **Current work: deliver current service CPU attribution and
investigate repeated count lookup**. PR #282 remains at `6ba20fe3` on
`current-service-cpu-costs`; independent census preparation is on
`count-lookup-census`, based on that head.

**Next: run and reconstruct the frozen [count-lookup census](measurements/reference-count-lookups.md)
in the service and HTTP while PR #282's final gates run; merge #282 only after
all exact-head jobs and complete-log audit pass.**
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
budget. CPU exports retain the runner's existing 256 MiB text budget
and 20 MiB compressed export limit. The original aggregate extraction limit
failed and is replaced by the streaming verification below. No native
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
Documentation `46211575868`, job `141186266712`, passes at `0066401a`, including
historical CPU reconstruction. Its complete log has no compiler diagnostics;
reported test failures are intentional runner controls. Corrected export
`46212434200`, job `141188907925`, passes at `f15a5c3f`: all original bytes are
verified and all 64 cases / 32 profiles reconstruct from the text view.
The [retained evidence](measurements/service-cpu-current-2026-11-29/README.md)
includes both original job logs and the failed/successful export logs.
Artifact `15290740440` is 3,720,430 bytes, SHA-256
`9cd2fdb5c01fe55d3a4384eb564ba9f3e678d120e1bba7c89f91a45db1580368`.
A guarded local check verifies its size/hash/ZIP CRC and retains compact
summaries (0.00 s sampled CPU, 0.13 s elapsed); no raw native archive is downloaded.
Count lookup accounts for 16.5–18.6% ARM64 / 23.7–25.4% AMD64 leaf samples.
Typed destructors contain a second last-owner check, but its executed share,
native survival and safe removal are unproved. No performance or memory
acceptance is added. Final-head runner validation remains required.

Final local checks remain serial and guarded: `python3 scripts/check-roadmap.py`
passes 484 link sets, 106 immutable pairs/tags and eight statuses (0.62 s CPU,
4.34 s elapsed); actionlint passes the changed numerics/documentation workflows
(4.01 s CPU, 8.07 s elapsed); `git diff --cached --check` passes (0.01 s CPU,
0.15 s elapsed). A guarded `git check-ignore` probe confirms nine generated
paths are ignored and the retained CPU archive, reader and metadata stay
trackable (0.00 s CPU, 0.14 s elapsed). No ignore-rule change is needed.

## Current delivery and independent preparation

[PR #282](https://github.com/e6qu/fun-with-pipes/pull/282) is a normal PR at
`6ba20fe3478e4c5ca94b0017a83ed512dfcf866d`. Production `46213212981` has begun
its nine jobs after queueing; documentation `46213213009`, job `141191331801`,
passes. The complete final-head gate remains pending. Its head is preserved while
the next branch prepares an untimed census.

The new observer selects only generated typed destructors with their explicit
last-owner guard, counts final rechecks without adding an extra lookup, and
checks the existing predicate succeeds once for each selected execution. It
retains ordinary O2 disassembly separately. Existing HTTP request/ownership
helpers are shared without changing their bodies. Per host: 30 service/HTTP
cases, observed O1/O2 and ordinary O2, plus four actual fault/count controls.
No compiler/runtime production code changes. Source is frozen before collection
with `roadmap/count-lookups-plain-2026-11-29` after the pre-execution repair below.

Guarded `python3 scripts/test-reference-count-lookups.py` passes three controls
(0.00 s CPU, 0.13 s elapsed). Its first run exposed an overstrict test expectation
that adding a harmless comment should invalidate the lookup marker; the control
now removes the boundary and verifies rejection. Guarded
`python3 scripts/test-resource-frames.py` passes four tests (0.00 s CPU, 0.13 s
elapsed). Guarded actionlint passes all three changed workflows (3.34 s CPU,
6.63 s elapsed). Native exact-count controls, actual collection and independent
reconstruction remain pending. Initial dispatch `46214080123` at
`a3ee3be0c56f80f8fc308b7e26259a46f851c90a`, jobs `141194059870` (ARM64) and
`141194060374` (AMD64), was cancelled with both jobs queued and no steps started.
Review found that ordinary service disassembly would have come from diagnostic
mode, which adds a live-storage check. The correction uses plain mode for the
ordinary binary and retains diagnostic mode for observers and controls. The
original source/tag remain immutable; no program observation was repeated.
The reader now verifies actual compile/link flags, including mode, level,
architecture and no LTO. Four guarded controls pass (0.10 s CPU, 0.26 s elapsed),
including rejection of a diagnostic image labelled ordinary. The corrected
pre-collection tag freezes `edafeef4d1f9b02105cc3b1f4fc87e16a9f1ac6a`.
Corrected census `46215883560`, jobs `141199794860` (ARM64) and `141199795122`
(AMD64), passes: each host reconstructs 30 cases and four native controls.
Both complete logs have no unexpected diagnostics. Their reported summaries
have identical counts across all 20 observed cases per host; a guarded comparison
of the small log summaries passes (0.00 s CPU, 0.13 s elapsed). This comparison
does not replace the full artifact reconstruction.
Export `46219836343` at `ef9e5e4accd12743a80212981d2f3ca44f7b7ecd`, job
`141211856451`, verified AMD64 native bytes and source reconstruction, then
stopped at the unchanged 64 MiB per-host text limit. Its partial artifact
`15293412760` is 9,695,234 bytes, SHA-256
`f3611a2a7f9539e8462ee6f58f1f1565e44e9cbd4057928fcb1ad350f661944e`.
Guarded size/hash and archive-directory inspection passes (0.00 s CPU, 0.12 s
elapsed): the partial view contains 83,347,545 text bytes, including ordinary
disassembly both as files and inside the 31,414,378-byte command log. No large
text member was expanded locally. The repair retains one disassembly copy and
reconstructs the original command log byte-for-byte against its original hash.
Six guarded tests pass (0.10 s CPU, 0.25 s elapsed), including a rehashed assembly
mutation that must fail original-command reconstruction. No measurement is
repeated and no export limit is raised. Corrected export remains pending.
It verifies every original byte/native image first, then reconstructs retained
text and identifies native verification as a runner receipt. Native ARM artifact
`15292304437` is 20,192,845 bytes, SHA-256
`1a09e07353a190eb797854c7f27fc4cdcd1124b6ee66a712f62e4cd3149344ac`;
AMD artifact `15292364670` is 21,759,985 bytes, SHA-256
`134e36ba3e5506873b0347dc8eb97e0ebb392fcabe2b16ba4f09b10dd493b7e1`.
No original native archive is downloaded locally.

Seven census/shared-helper Python files parse under the guard (0.00 s CPU,
0.14 s elapsed). Roadmap checks pass 484 link sets (0.37 s CPU, 2.89 s elapsed).
The first staged whitespace check found an extra blank line in the moved helper;
it was removed and the guarded check passes (0.00 s CPU, 0.01 s elapsed).
Explicit source-tag routing passes actionlint (3.30 s CPU, 6.66 s elapsed).
The new text export parses (0.00 s CPU, 0.14 s elapsed), and its workflow choice
passes actionlint (3.27 s CPU, 6.52 s elapsed).

PR #282's benchmark job `141191332656`, documentation job `141191331801`,
regular ARM macOS job `141191332586`, ownership ARM macOS job `141191332640`
and ownership Intel macOS job `141191332591`
pass. Complete logs contain no unexpected compiler diagnostics; documentation's
failure text belongs to deliberate runner controls, and macOS reports only the
recognized Homebrew notice that OpenSSL is already current. Five production
jobs are running. Partial regular ARM macOS artifact audit `46217120716`, job
`141203644435`, passes all 131 target logs and the full job log; the full
all-host audit remains required.
No full final-head acceptance is claimed. Guarded `cmp` confirms
identical current generated C on both hosts (0.00 s CPU, 0.01 s elapsed).
The census reader also rejects extra service diagnostics; its four focused
controls pass under the guard (0.10 s CPU, 0.25 s elapsed). The protocol now
explicitly distinguishes logical observed entries from ordinary native calls
or metadata loads: counters can constrain optimization.
Independent export reconstruction now checks exact generated C for ordinary,
observed and deliberate fault builds. Five focused census tests pass under the
guard (0.12 s CPU, 0.25 s elapsed), including rejection of changed increments,
removed output release and an omitted report. This reader change leaves the
frozen measurement source untouched.
Pre-export review caught a sequencing bug: the text-only reader would reject
native files still present in the temporary export directory after native
verification. The exporter now verifies all native bytes, removes only the
non-text members from that temporary copy, then verifies the exact text set.
Original artifacts and their full manifests remain intact. Six guarded census
tests pass (0.10 s CPU, 0.24 s elapsed), including preservation of all files on
native-audit failure and successful hash-checked filtering. This export has not
yet run on a completed native census.
The new root output directories `/count-lookup-build/` and
`/reference-count-lookups/` are now ignored. A guarded
`python3 scripts/local-guard.py python3 -c ...` probe of
`git check-ignore --no-index` confirms both generated paths are ignored while
source and retained measurement evidence stay trackable (0.00 s CPU, 0.13 s
elapsed). These additions leave the existing #282 ignore check valid for its
own outputs.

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
| 8 | In progress | #279 constructed-value proof and all gates; #280 accounting and #281 resolution diagnostics; current CPU profiles reconstruct | Four original RSS limits; count repeated last-owner lookups before choosing the next change |

## Historical receipts and preservation

[The previous handoff](development-receipts-2026-11-28.md) preserves #277–280
preparation, failures and final receipts. Its old next actions are historical.
[Delivery history](roadmap-history.md) and [measurement records](measurements/README.md)
retain older contracts and observations; they are not a queue to repeat.
Preserve existing worktrees, stash `451bbf713d451f2d62d80fd7676839404875846a`
and backup `540b0682408d751afb6e439d58a3b887bdcba373`.
