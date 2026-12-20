# Current work

Updated 2026-12-20. **No implementation project is active.** The last project,
direct stopping traversal for service dispatch, is delivered in merged
[PR #288](https://github.com/e6qu/fun-with-pipes/pull/288). The only open change
is [PR #289](https://github.com/e6qu/fun-with-pipes/pull/289) on branch
`claude/gracious-rubin-9f0jyv`, based on main `69e01f81`. It records the #288
delivery, removes status text that still described that PR as in progress, and
adds milestones 9–20 with the [expansion survey](expansion-survey.md) behind
them. It changes no compiler, runtime, library, test or measurement file.

**Next: after #289's gates pass, freeze the milestone 9 contract** in a new
protocol document before any implementation. Milestone 9 is science
foundations: seeded random generators as values, distributions, special
functions and descriptive statistics. The contract must fix the generator
algorithm and stream-splitting rule, the function list, accuracy limits with
their reference sources, fixed-seed statistical checks, C/Rust/Swift/Go peer
programs, and the compile-cost measurement for programs that do not import the
new modules.

The user chose this order on 2026-12-20, together with two scope decisions:
fwp's own numerical kernels with no BLAS/LAPACK binding, and WebGL/WebGPU
rendering plus WebGPU compute, which replaces the earlier GPU exclusion. Go
joins C, Rust and Swift as a peer. The earlier candidate, omitting count lookups
for values without count metadata, now belongs to milestone 12; its
[caller counts](measurements/lookup-callers-2026-11-30/README.md) do not predict
a speedup. Do not continue the five inconclusive #288 comparisons as another
micro-optimization sequence, and do not rerun unchanged timings.

## Delivered: service dispatch (#288)

The repository owner squash-merged #288 on 2026-12-01 as `69e01f81`. Tested head
`7d552db9` and the merge have the same tree; the subject is one line with no
body. All nine production jobs, documentation and the complete-log/native-artifact
audit pass at the tested head, and both post-merge runs on main pass.
[The receipts](development-receipts-2026-12-01.md#pr-288-delivery) record run,
job and artifact identities, and preserve the complete pre-delivery handoff with
its focused checks and unsuccessful runs.

The [readable result](measurements/service-dispatch-2026-12-01/README.md)
compares candidate `83e03db3` with merged #287 (`f1e050e8`) under the
[frozen protocol](measurements/service-dispatch.md):

| Comparison | Outcome |
|---|---|
| Sixteen 4,096-message service timings | All pass the 25% target: 53–76% less time on ARM64, 59–78% on AMD64 |
| Sixteen 64-message service timings | Fifteen pass; AMD64 session 2 cancellation fails copy qualification (3.15% against 2%) |
| HTTP timings | Four ARM64 comparisons fail copy qualification; no HTTP gain or ARM64 non-regression is claimed |
| Process RSS, managed storage, compiler cost | All forty RSS, all managed-storage and all 64 compiler comparisons pass |
| Full delivery against peers | 5.82–6.47× C, 5.19–5.57× Rust and 1.37–1.67× Swift time |

Combined performance acceptance therefore remains open. The five failed
qualifications stay recorded as failures; later measurements do not pass them
retroactively. Peer programs use different queue layouts and synchronization,
so the ratios are not an isolated ARC cost.

The same PR delivers the retained direct-caller evidence that
[#287](development-receipts-2026-12-01.md#merged-collector-and-remaining-acceptance)
left pending. Its documentation gate reconstructs that evidence on a runner.

## Checks for this refresh

These facts were read on 2026-12-20 from GitHub's records for the PR, commits,
runs, jobs and audit artifact; identities are in the receipts. The work ran in a
cloud checkout, not on the user's computer.

- `python3 scripts/local-guard.py python3 scripts/check-roadmap.py` stopped with
  `less than 64 GiB free disk` (57 GiB free). The limit was not raised or
  bypassed, so no focused local check ran.
- That checkout is shallow and has no `roadmap/preparation-*` tags, which the
  roadmap check requires. Link, heading and handoff validation for this change
  is therefore the GitHub documentation gate.
- No build, test suite, benchmark or artifact download ran. The audit archive's
  size and hash come from GitHub's artifact record, not a fresh download.

The refresh needs the same final-head gates as any delivery: nine production
jobs, documentation and the complete-log/native-artifact audit.

## Open acceptance

Earlier results remain historical facts; no threshold is relaxed. The
[unmet comparisons](measurements/unmet-comparisons.md) keep their original
outcomes and do not require repeating old experiments.

- **Memory.** Four original process-RSS limits from #279 miss 5%. The
  [416 corrected charged-memory executions](measurements/charged-memory-2026-11-28/README.md)
  pass coarse and fail fine calibration; no service host/case qualifies for a
  fine gate. Do not keep changing that observer to seek qualification.
- **Timing.** Steps 1–3, 6 and 7 retain noisy or unmet original comparisons,
  mostly on AMD64. Step 8 adds the five #288 qualifications above.
- **Peers.** The largest ARM64 local-derivative case still takes 2.47× C and
  4.98× Rust time in its [single-session comparison](measurements/loop-array-peers-2026-11-08/README.md).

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
| 8 | In progress | #279 constructed-value proof; #280–283 diagnostics; #284 last-owner release; #285 cleanup controls; #286 helper census; #287 caller attribution; #288 direct stopping folds; all gates | Four original RSS limits; five unqualified #288 small/HTTP comparisons |
| 9 | Pending | Nothing | Contract, then generators, distributions, special functions and statistics |
| 10 | Pending | Nothing | Eigenvalues, SVD, least squares, FFT and sparse matrices |
| 11 | Pending | Nothing | Interpolation, quadrature, ODE solvers, root finding and optimizers |
| 12 | Pending | Nothing | Wider benchmark coverage, then one structural ownership-cost change |
| 13 | Pending | Nothing | Hash collections, text, encodings, dates and exact numbers |
| 14 | Pending | Nothing | Parallel user computation with worker-independent results |
| 15 | Pending | Nothing | Bayesian models, samplers, filters and diagnostics |
| 16 | Pending | Nothing | Tree search, nearest-neighbor indexes and statistical learning |
| 17 | Pending | Nothing | Astronomy and finance kits |
| 18 | Pending | Nothing | Charts as data with SVG, PNG and canvas output |
| 19 | Pending | Nothing | WebGL/WebGPU rendering and GPU tensor kernels |
| 20 | Pending | Nothing | Language and tooling changes demonstrated by milestones 9–19 |

## Historical receipts and preservation

[The December 1 receipts](development-receipts-2026-12-01.md) preserve #287–288
delivery and the handoff that preceded this one. [November 30 receipts](development-receipts-2026-11-30.md)
retain #283–286; [November 29 receipts](development-receipts-2026-11-29.md)
retain #281–282; [November 28 receipts](development-receipts-2026-11-28.md)
retain #277–280. Old next actions are historical; this file is the live handoff.
[Delivery history](roadmap-history.md) and [measurement records](measurements/README.md)
retain original contracts and observations.

On the user's computer, preserve existing worktrees, stash
`451bbf713d451f2d62d80fd7676839404875846a` and backup
`540b0682408d751afb6e439d58a3b887bdcba373`. The preceding handoff records
that local main there had not yet been advanced; synchronize it before new work.
