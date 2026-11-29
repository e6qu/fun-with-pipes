# Current work

Updated 2026-11-29. **Current work: prove and measure a last-owner final free.**
The user merged [#283](https://github.com/e6qu/fun-with-pipes/pull/283) as
`b564657c2e1491dc7816099fd8b4e3f2203f09b8`. Local main is fast-forwarded and the
new branch is `proved-last-owner-free`, published as [PR #284](https://github.com/e6qu/fun-with-pipes/pull/284).

**Next: verify the repaired probes and leak controls, reconstruct the saved native
comparison, then pass the complete final-head delivery gates.**
The production run `46265018623` at `1de3912c` failed eight native jobs. Benchmarks
and documentation `46265018628` passed. The failures have three causes:

- The new `probe-entry` fixture lacked `export`, so descriptor generation stopped
  before the native C probe. The fixture now declares the export explicitly.
- `arc_execution` disabled only the two checked free helpers. Its array workload
  now uses the proved helper, so the deliberate leak was not injected. The control
  now disables all three paths while preserving the same expected ledger failure.
- The scoped-gradient missing-release control likewise missed the proved path.
  It now suppresses both relevant helpers; its expected failure remains unchanged.

Focused run `46264006782` also stopped at the missing export. Its real WASI
allocator/count-table test passed at O1/O2, including missing-free, missing-guard
and disabled-free variants. The focused workflow now includes `arc_execution`
and `ad_tape_scopes` to verify both repaired controls as well as the new probe.
Repair run `46287400939` at `e29a4335` passes the actual WASI probe and all
`arc_execution` / `ad_tape_scopes` checks, including both repaired leak controls.
The native probe progressed past export/type generation and exposed a call to
`fwp_heap_finish`, available only under `FWP_LIBRARY`. The executable probe now
ends after its live-storage assertions, without calling library teardown.
Complete original production logs show only the three identified failed targets;
no additional compiler warning was found. No compiler/runtime implementation
change is part of this CI repair.

The proof/limits remain frozen at `a81d969c`, tag
`roadmap/proved-last-owner-free-2026-11-29`. Collector source is `5e6b78c7`, tag
`roadmap/proved-free-measure-2026-11-29`. Both native jobs in `46263464114`
completed collection, then failed the audit's requirement for a named
`fwp_rc_free_obj` symbol. Optimizers may inline or fold that helper. The reader
now verifies native disassembly format and generated destructor symbols without
requiring that inlinable symbol; exact source, binary hashes, counts and frozen
acceptance limits remain required. A focused control covers this case and rejects
wrong-architecture or missing-destructor disassembly. Re-audit the saved artifacts;
do not rerun unchanged timings. Full reconstruction and acceptance remain pending.

The text exporter verifies original native identities on GitHub before omitting
executables/objects. It keeps exact sources, command logs, responses and audit
receipts under fixed 96 MiB per-host text / 32 MiB compressed-archive bounds.
Response bodies are deduplicated losslessly using the original path/hash manifest;
this avoids tens of thousands of duplicate ZIP entries without increasing limits.
Export `46287404903` passed native reconstruction for ARM64, then stopped at
106,975,369 text bytes against the unchanged 100,663,296-byte bound. Identical
emitted C is now also stored once by its original hash. The native manifest maps
every original source path to those exact bytes; no data or acceptance check is
omitted. Partial audit results are retained if a later export step fails.
The retained reader explicitly treats binary identity as a runner receipt.

Both original comparison job failures are recorded above. Dispatch `numerics.yml` with `suite=proved-free-export`, that `evidence_run`, and
`source_revision=5e6b78c7f9878ff453ffdba389e70ca8e2cb9fca` to verify/filter on GitHub.
Do not rerun unchanged timings to seek qualification. Retain accepted or failed
results, resolve qualified regressions and frame-alias gaps, then require all nine
current-head production jobs, documentation and complete-log audit before merge.

Serial local guard checks pass: ten collector/export controls, including inlined-helper and lossless C-source
packing regressions (0.09 s CPU, 0.63 s elapsed); workflow lint
(3.27 s CPU, 6.50 s elapsed); four Python ASTs (0.00 s CPU, 0.14 s elapsed);
compiler/test formatting (0.12 s CPU, 0.25 s elapsed); roadmap audit
(487 link sets, 106 immutable records, eight steps; 0.32 s CPU, 2.63 s elapsed). Generated output roots are ignored while retained documentation archives remain
trackable (`git check-ignore -v -n`, 0.00 s CPU, 0.01 s elapsed). The CI repair also passes guarded Rust formatting (0.03 s CPU, 0.25 s elapsed)
and focused workflow lint (0.00 s CPU, 0.13 s elapsed). No local build or native
performance measurement ran. Full validation and reconstruction stay on GitHub.

Postmerge main CI `46247441997` passes after an isolated benchmark setup retry.
Original job `141297664397` failed downloading Ubuntu package indexes before any
benchmark executed; the missing-artifact error was secondary. The other eight
jobs passed. Retry `141326825947` passes at the same source, run attempt 2.
Main documentation `46247441905` also passes. No full-log audit of this main run
is claimed; those records are not the next candidate's gates.

## #282 final validation

Production [`46213212981`](https://github.com/e6qu/fun-with-pipes/actions/runs/46213212981),
attempt 1, passes all nine jobs on the exact head. Documentation `46213213009`,
job `141191331801`, passes. All complete job logs have been inspected: no
unexpected compiler diagnostic. macOS has only the recognized Homebrew OpenSSL
notice; Windows ARM64's unknown-CA diagnostic belongs to the passing deliberate
untrusted-client test. Documentation's failure text belongs to deliberate controls.

Partial audit `46217120716`, job `141203644435`, passes regular ARM macOS's
131 target logs and complete job log. The required all-host audit
[`46221194081`](https://github.com/e6qu/fun-with-pipes/actions/runs/46221194081),
job `141216057913`, passes all ten reports: Linux 257 target logs per host,
regular macOS 131 each, ownership macOS 126 each, Windows 57 logs covering
155 targets each, plus benchmark/documentation full logs. Audit artifact
`15293399962` is 1,207,427 bytes, GitHub SHA-256
`e6b312c1eb152e5a9b9758fb6d88ee10a5b24efdcedb9f4434b2bb6cdc0dac4a`.
Artifact/source/coverage verification ran on GitHub; no local archive check is claimed.

#282 squash-merged as `1fc63529e5c60b9d5939d8a76fbf8adc1760bb33`. Its actual
message is exactly one line, with no body/trailers. Its tree equals the tested
head: `741dcaefecb170d3b535e49464800fd3d3e04b35`. Local main fast-forwarded;
duplicate postmerge `46221868009` and `46221868052` were cancelled only after
tree equality. Those cancellations are not gate evidence.
Merging that squash history into the census branch produced seven overlapping
conflicts. The incoming tree equals the existing `6ba20fe3` ancestor, so the
census versions were preserved. Merge `4e7558c6` has the unchanged census tree
`a73edc8a4c3da2445c416d37214c63cace558077`; frozen tags remain intact.

## Completed census and remaining validation

The [retained report](measurements/reference-count-lookups-2026-11-29/README.md)
records frozen source `edafeef4d1f9b02105cc3b1f4fc87e16a9f1ac6a`, tag
`roadmap/count-lookups-plain-2026-11-29`, collection `46215883560`, and passing
native jobs `141199794860` / `141199795122`. All 60 cases and eight controls
reconstruct, with identical observed counts on both hosts and at O1/O2.
Large-service typed rechecks are 6.67–8.33% of logical lookups; HTTP is 5.54%.
Representative ordinary service and HTTP assembly retains the repeated lookup.
These counts are not speedup estimates or new RSS acceptance.

Corrected export `46220974205`, job `141215368092`, passes at
`51b8f82211c360c3e1a6bdf7426abf8348ee6e6a`. Original bytes, native ELF identity,
exact generated sources, flags and outputs are checked on GitHub before text
export. The filtered views reconstruct independently. Artifact `15293712803`
is 12,875,520 bytes, SHA-256
`013d050266e92a49e9ab9b9e7c28804416076ad150cda4ee10e4c36097f705b1`.
A guarded local check verifies its size/hash/outer ZIP CRC and retains compact
evidence (0.36 s CPU, 0.74 s elapsed). No original native archive is downloaded.

The initial collection was cancelled while queued because ordinary service
disassembly incorrectly selected diagnostic mode. The first export verified
native bytes but exceeded its 64 MiB text budget because disassembly was
duplicated in the command log. The corrected export retains one copy and
reconstructs the original command bytes against their original hash. No native
measurement was repeated and no limit raised. All receipts and original tags
remain preserved; the partial export is not complete evidence.

The retained reader runs in documentation CI, including successful main run
`46247441905`. Full reconstruction stays on GitHub with a fixed 128 MiB aggregate
text bound. Native identity is explicitly a runner receipt. Superseded census
PR gates are historical; they are not new tasks or candidate acceptance.

## Local checks and repository hygiene

All checks are serial, low priority and bounded by
`python3 scripts/local-guard.py COMMAND...`. Latest meaningful checks:

- `python3 scripts/test-reference-count-lookups.py`: six pass, including source
  mutations, actual builder flags, export filtering and rehashed assembly
  rejection (0.10 s CPU, 0.25 s elapsed).
- `python3 scripts/check-roadmap.py`: 484 link sets, 106 immutable pairs/tags,
  eight statuses and commit messages pass (0.36 s CPU, 2.74 s elapsed).
- `actionlint .github/workflows/roadmap.yml`: pass (0.09 s CPU, 0.26 s elapsed).
- AST parsing of the retained reader: pass (0.00 s CPU, 0.13 s elapsed).
- Final roadmap recheck after handoff consolidation: pass (0.34 s CPU,
  2.72 s elapsed); staged whitespace: pass (0.00 s CPU, 0.13 s elapsed).
- Targeted streaming inspection of ordinary HTTP free-helper assembly: pass
  (0.36 s CPU, 0.73 s elapsed); full disassembly stays in the retained archive.

The new root directories `/count-lookup-build/` and `/reference-count-lookups/`
are ignored. A guarded `git check-ignore --no-index` probe checks
`count-lookup-build/build.log` and
`reference-count-lookups/fwp-observed-2-diagnostic/program`, with source,
protocol and retained evidence as negative controls: pass (0.00 s CPU,
0.13 s elapsed). Existing generated-output rules still pass; retained reports
remain trackable.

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
| 8 | In progress | #279 constructed-value proof; #280 accounting; #281 resolution diagnostics; current CPU profiles and lookup census reconstruct | Four original RSS limits; prove and freeze a bounded last-owner-free candidate |

The [416 corrected memory executions](measurements/charged-memory-2026-11-28/README.md)
qualify coarse calibration but fail fine calibration. No service host/case
qualifies for the fine gate. The four historical RSS misses remain open.
Do not keep changing that observer to seek qualification.

## Historical receipts and preservation

[Today's preparation receipts](development-receipts-2026-11-29.md) preserve
#282 preparation, intermediate checks, failures, repairs and the verified #281
delivery. [The earlier receipts](development-receipts-2026-11-28.md) preserve
#277–280. Their old next actions are historical; this file is the live handoff.
[Delivery history](roadmap-history.md) and [measurement records](measurements/README.md)
retain older contracts and observations.

Preserve existing worktrees, stash `451bbf713d451f2d62d80fd7676839404875846a`
and backup `540b0682408d751afb6e439d58a3b887bdcba373`.
