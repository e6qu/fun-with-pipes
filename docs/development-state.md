# Current work

Updated 2026-11-30. **Current work: collect and verify weak-metadata
runtime-helper count checks.** Branch: `runtime-helper-census`.
[PR #285](https://github.com/e6qu/fun-with-pipes/pull/285) is merged as
`cf9863c4710057011672f448417a7406c5112614`; all nine exact-head production jobs,
documentation and the complete-log/native-artifact audit pass. The tested and
merged trees match. [Delivery receipts](development-receipts-2026-11-30.md#pr-285-delivery)
retain actual identities, checks and preservation results. The new observer
implements the [frozen helper protocol](measurements/runtime-helper-lookups.md)
from `b4ed7d0d`; native collection is not yet verified. No production optimization
is implemented. The structural optimization remains rejected;
shipping compiler/runtime/library source exactly matches merged #284,
`5d29fd7b78df4dbe4d3783a823ea5d17f555968a`. [#284 receipts](development-receipts-2026-11-30.md)
verify its nine production jobs, documentation, complete-log audit and equal
tested/merged trees. No tracing collector or new ownership syntax is introduced.

**Next: audit helper census run `46459949620` on both native Linux hosts.**
Frozen source `a6df5fe129888dfd387c4297a4e7437ace0d6b21`, tag
`roadmap/count-lookups-runtime-helper-2026-11-30`, retains the collector before
dispatch. ARM64 job `141993119895` and AMD64 job `141993120487` both pass all
thirty cases, eight controls and independent reconstruction. Retain and inspect
the evidence on a runner before interpreting results or selecting another proof.
The observer counts weak-helper calls, final releases, live/expired targets,
entry/final lookup deltas and physical-release confirmation separately from
generated-parent events. Four new native controls cover wide/shared handles,
expiration/reuse, an extra lookup, missing event and missing release. Reconstruct
all source and results, inspect ordinary assembly, then select and freeze any
later optimization only from executed evidence.
Standing authorization covers publication, fixes and squash merge after all
final gates. No unchanged timing rerun or relaxed acceptance limit is new work.

## Result and shipping scope

The [current census](measurements/child-cleanup-census-2026-11-30/README.md)
reconstructs 60 native cases and eight controls at source `4f59b122`, run
`46389243824`, export `46390411444`. Structural cleanup including weak metadata
accounts for 2.42–3.15% of current service lookup entries and 2.74–2.75% in HTTP.
These are operation counts. The [proof and limits](measurements/child-cleanup-last-owner.md#selected-extension-and-frozen-acceptance)
were frozen at `7c983661` before implementation `2d5bbf73`.

The [rejected comparison](measurements/child-cleanup-rejected-2026-11-30/README.md)
retains source `98f062f573b273f439c75050fba1880ebcb26764`, tag
`roadmap/proved-free-measure-child-cleanup-collector-2026-11-30`, run `46394627170`.
Its production code/tests match `2d5bbf73`. All 80 observed cases/four controls,
exact allocation/live-storage invariants, compiler costs and text limits pass.
ARM64 HTTP frames grow 48→64 and 32→48 bytes. Ordinary assembly shows additional
register saves with unchanged child-call structure. No input reaches the required
1% benefit in both sessions on both hosts. Three timing comparisons stay noisy.
There is no justified repair in this batch; the compiler extension is removed
at `f0079be0`. No unchanged timing rerun or relaxed limit qualifies it.

The shipping tests retain shared-parent/child, views, maps/sets, wrapped recursion,
weak expiry and four deliberate broken-cleanup controls. Expected counts include
the retained final checks (131 in the wrapped chain). Focused CI now requires
actual WASI weak/task cleanup and installs its Asyncify dependency. The observer
separates pre-existing proved frees from new events; the reader records frame
failures before its final acceptance failure, so full evidence remains exportable.

A smaller operation count alone does not establish a useful optimization.
The rejected structural extension is not an outstanding implementation task.

## Validation and evidence

- Current helper preparation: guarded `python3 scripts/test-runtime-helper-lookups.py`
  passes four mutation/boundary controls (0.09 s CPU, 0.24 s elapsed).
  Guarded `python3 scripts/test-reference-count-lookups.py` passes all eight
  historical controls (0.11 s CPU, 0.25 s elapsed). Actual helper controls and
  native service/HTTP executions now pass on both hosts; no performance claim is made.
  Guarded `actionlint .github/workflows/reference-count-lookups.yml .github/workflows/roadmap.yml`
  passes (0.13 s CPU, 0.26 s elapsed), as does guarded `python3 scripts/check-roadmap.py`
  (496 link sets, 106 records, eight steps; 0.37 s CPU, 2.89 s elapsed).
  HTTPS publication rejected workflow changes because its credential lacks
  workflow scope. Publication succeeded with the existing verified `e6qu` SSH
  identity without changing credentials or configuration. The dispatch against
  the old branch, `46459708115`, was cancelled; neither host completed collection.
  Local free space later fell below 64 GiB, so local checks and large downloads
  stopped. Only redundant #285 temporary archives were removed; saved reports,
  worktrees, stash and backup remain intact. New retention checks and complete
  archive reconstruction run on GitHub, with evidence committed on this work
  branch without a local artifact download. No local limit is raised.
- Experimental focused run `46394617565`, job `141765351866`, passes all type-proof,
  native O1/O2, actual WASI allocator/weak/task and twelve release-suite controls.
  Its complete log has no unexpected diagnostics. The [first setup failures](measurements/child-cleanup-first-checks-2026-11-30/README.md)
  remain retained: missing Asyncify and the wrong reference census were repaired
  before measurement, with no production-code or acceptance-limit change.
- Export `46401082309`, job `141787437112`, passes at reader `1e653ad5`:
  both native archives and their filtered text reconstruct. Artifact `15369997369`
  is 20,610,378 bytes, SHA-256
  `2b34318ae455b750309d6a19bdcea0431f81dc052ff860e8f0aa52c4dd6ec758`.
  The queued macOS export `46399577082` was cancelled before execution; the
  successful Linux export only reads saved bytes and does not rerun native work.
- Revised shipping tests run at `f0079be0` in `46400796594`, job `141786450011`.
  Native O1/O2, actual WASI allocator/weak/task and twelve release-suite controls
  all pass. Final source/tests/workflow match this passing revision.
- All nine jobs in production `46403341991` and documentation `46403342291`, job
  `141795190480`, pass at `b5a25784d479f1389ca8ce12c84e8b349c0ef882`.
  Complete audit `46419720541`, job `141851471715`, passes all ten reports with
  an empty issue list. Merge `cf9863c4` has the identical tested tree. Post-merge
  duplicates were cancelled only after equality verification; main was synced
  cleanly before creating this next-work branch.
  All superseded preparation/experimental/interim matrices were cancelled.

## Local checks and repository hygiene

Use `python3 scripts/local-guard.py COMMAND...` for serial bounded checks. Full
builds, test gates, benchmarks and large evidence reconstruction stay on GitHub.
No local build or timing collection ran. Fixed resource limits remain unchanged.

- Guarded `git diff --exit-code 5d29fd7b -- src runtime lib` passes: shipping
  production source is unchanged (0.00 s CPU, 0.13 s elapsed).
- Eight census controls pass (0.10 s CPU, 0.24 s elapsed); thirteen source/event/
  acceptance controls pass after the reader fix (0.15 s CPU, 0.64 s elapsed).
- Guarded `cargo fmt --all` passes for retained tests (0.98 s CPU, 1.98 s elapsed).
  Workflow lint passes, including the updated documentation gate (0.13 s CPU,
  0.24 s elapsed). Retained reader syntax passes (0.00 s CPU, 0.13 s elapsed).
- `python3 scripts/local-guard.py python3 scripts/check-roadmap.py` passes 495
  link sets, 106 immutable records and eight steps (0.36 s CPU, 2.79 s elapsed).
  An initial invocation named nonexistent `audit-roadmap.py`; the correct command
  above passes. Whitespace checks pass.
- Delivery-handoff update: guarded `python3 scripts/check-roadmap.py` passes
  the same 495 link sets, 106 records and eight steps (0.36 s CPU, 2.79 s elapsed);
  guarded `git diff --check` passes (0.00 s CPU, 0.13 s elapsed).
- Census download/hash/outer-CRC and selected source hashes pass (0.30 s CPU,
  5.49 s elapsed). Failed-comparison export size/hash/outer-CRC and summary
  identities pass (0.18 s CPU, 7.59 s elapsed). Selected ordinary assembly
  inspection passes (0.49 s CPU, 1.00 s elapsed); full reconstruction is a runner
  receipt. Focused/measurement log review finds only the expected ARM frame failure.
- Ignore probes confirm generated count/proved-free outputs are ignored while
  source, protocols and retained evidence are trackable. No `.gitignore` change
  is needed. Preserve all existing worktrees, stash and backup below.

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
| 8 | In progress | #279 constructed-value proof; #280–283 diagnostics; #284 last-owner release; #285 rejected-extension evidence and cleanup controls; all gates | Four original RSS limits; attribute remaining runtime-helper checks before selecting another optimization |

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
