# Current work

Updated 2026-11-30. **Current work: retain rejected child-cleanup evidence and
deliver stronger cleanup regression coverage.**
[PR #284](https://github.com/e6qu/fun-with-pipes/pull/284) is merged as
`5d29fd7b78df4dbe4d3783a823ea5d17f555968a`. Its nine production jobs,
documentation and complete-log audit all pass at the tested head; the merged
and tested trees match. [Delivery receipts](development-receipts-2026-11-30.md)
retain exact identities, checks and the original failures. The current branch
is `child-cleanup-last-owner`.

**Next: finish native evidence export, validate the retained tests against
#284's unchanged production source, and pass all final-head gates.**
[PR #285](https://github.com/e6qu/fun-with-pipes/pull/285) contains this batch.
The [current census](measurements/child-cleanup-census-2026-11-30/README.md)
passes all 60 cases/eight controls in run `46389243824`, source `4f59b122`, tag
`roadmap/count-lookups-child-cleanup-2026-11-30`. Export `46390411444` reconstructs
both original native archives and retains bounded text. The
[proof and acceptance contract](measurements/child-cleanup-last-owner.md#selected-extension-and-frozen-acceptance)
is frozen before implementation by `roadmap/child-cleanup-proof-2026-11-30`.
Structural cleanup including weak metadata covers 2.42–3.15% of current service
lookup entries and 2.74–2.75% in HTTP. Ordinary assembly confirms the repeated
checks. These are operation counts, not speedups. The experimental compiler
checked complete monomorphic cleanup graphs and cached only completed proofs.
It is rejected after measurement and removed from the shipping compiler.
Guarded `git diff --exit-code 5d29fd7b -- src runtime lib` passes (0.00 s CPU,
0.13 s elapsed): production source exactly matches accepted #284. Expanded native
probes cover aliasing, maps/sets, views, wrapped recursion, weak metadata and four
additional deliberately broken cleanup variants. The retained tests expect
the original final checks, including 131 lookups for the wrapped chain.
Focused CI retains actual WASI weak/task cleanup. The experimental type-proof
controls remain in its frozen source, alongside its passing focused results.
Final native/WASI, production, documentation and complete-log gates remain required.

Thirteen focused source/event/acceptance controls pass under
`python3 scripts/local-guard.py python3 scripts/test-proved-last-owner-free.py`
(0.14 s CPU, 0.61 s elapsed). Guarded `cargo fmt --all` passes (0.99 s CPU,
1.98 s elapsed). The measurement observer counts pre-existing proved frees on
both variants, so only the additional final-free events establish savings.
Its independent emitted-call-graph transformation must exactly match candidate
C. The frozen service counts and HTTP slope are mandatory audit checks.
Source `2d5bbf73`, tag `roadmap/proved-free-measure-child-cleanup-2026-11-30`,
passes all three type-proof tests, the expanded native O1/O2 probe, actual WASI
allocator/count-table checks and twelve physical-release controls. The
[first validation logs](measurements/child-cleanup-first-checks-2026-11-30/README.md)
retain two setup failures: focused WASI weak/task checks lack Asyncify, and both
measurement hosts compare the new reference with the old census archive before
running any measurements. Install the production Node 24/binaryen tool and select
the current census for this extension. Production code, limits and workloads
remain unchanged. Repaired collector `98f062f573b273f439c75050fba1880ebcb26764`
is frozen at `roadmap/proved-free-measure-child-cleanup-collector-2026-11-30`.
Focused run `46394617565` passes, including actual WASI weak/task cleanup.
Native comparison `46394627170` completes both hosts: AMD64 job `141765386704`
passes its reader, but ARM64 job `141765386653` fails the frozen frame limit:
HTTP `fwp_drop65` grows from 48 to 64 bytes and `fwp_drop37` from 32 to 48.
ARM service improvements are approximately 0.6–1.0%; no input reaches the
required 1% in both sessions. This candidate is not accepted. Preserve the
complete failed experiment. Assembly confirms extra saves of `x23` in the list
and `x21` in JSON with unchanged child-call structure. There is no justified
repair in this batch; withdraw the optimization without an unchanged timing
rerun or relaxed limit. Guarded selected assembly inspection passes (0.49 s CPU,
1.00 s elapsed); original artifact download/hash checking passes (1.18 s CPU,
60.57 s elapsed). Full reconstruction stays on GitHub.
The reader now records frame regressions before its final failure, allowing
native/text export to reconstruct all evidence instead of stopping at the
first bad frame. Export `46399577082`, job `141782252914`, is queued at reader
commit `b9da4e12`. Its thirteen focused controls pass (0.15 s CPU, 0.64 s elapsed).
Superseded production `46394595514` is cancelled after withdrawal; reader-only
matrix `46399576464` is cancelled without counting it as validation. The old
documentation `46394595834`, job `141765262216`, passes. Its complete
501,041-byte log contains only three expected deliberate-failure controls
(guarded 0.00 s CPU, 0.13 s elapsed).
The benchmark job `141765261489` passes; its complete 127,534-byte job log has
no unexpected diagnostics under the production scanner (guarded 0.00 s CPU,
0.14 s elapsed). Full target/artifact audit is still required.
Guarded `git diff --exit-code 2d5bbf73 -- src runtime tests lib bench` passes
(0.00 s CPU, 0.01 s elapsed); production code and tests match the focused native
success. The repair's roadmap audit passes 494 link sets, 106 immutable records
and eight steps (0.35 s CPU, 2.77 s elapsed); focused workflow lint and whitespace
pass. The superseded `2d5bbf73` matrix `46393206276` had a passing benchmark and
no failed jobs before cancellation after replacement publication.
Preparation documentation `46391683453` passes, including full census and weak
classification reconstruction. Superseded preparation matrices `46389563038`
and `46391683434` were cancelled after the implemented source was published.

## Local checks and repository hygiene

Focused census controls pass: eight tests under
`python3 scripts/local-guard.py python3 scripts/test-reference-count-lookups.py`
(0.10 s CPU, 0.24 s elapsed). Guarded `actionlint` on the census and dispatcher
workflows passes (3.11 s CPU, 6.19 s elapsed).
The roadmap audit passes 493 link sets, 106 immutable records and eight steps
(0.35 s CPU, 2.76 s elapsed). Guarded documentation workflow lint passes
(0.21 s CPU, 0.37 s elapsed); staged whitespace passes (0.00 s CPU, 0.13 s elapsed).
`python3 scripts/local-guard.py python3 /private/tmp/fwp-285-retain-census.py`
verifies the bounded text export size/hash/outer CRC and selected source/summary
hashes (0.30 s CPU, 5.49 s elapsed). Full reconstruction ran on GitHub.
The collector now checks actual `lib/` rather than nonexistent `std/`; guarded
source equality confirms the frozen collector had no library or production
changes (0.00 s CPU, 0.01 s elapsed). The guarded ignore probe confirms generated
outputs are ignored and source/protocol/retained reports trackable (0.00 s CPU,
0.13 s elapsed). No local builds or performance measurements run for this batch. Use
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
| 8 | In progress | #279 constructed-value proof; #280–283 diagnostics; #284 last-owner release with all gates | Four original RSS limits; deliver rejected child-cleanup evidence and stronger regression coverage |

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
