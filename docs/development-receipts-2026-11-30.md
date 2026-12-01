# Last-owner release delivery and preparation receipts

This file preserves the preceding handoff as historical evidence. Its old next
actions are superseded by [the live handoff](development-state.md).

## PR 286 delivery

[PR #286](https://github.com/e6qu/fun-with-pipes/pull/286) squash-merged at
2026-11-30T21:23:31Z as `061a61ef93b0d29368f0c86b8c97711d8f98d780`.
Tested head `0905f4cf2e806e1817680adb182910147b13ff31` and the merge have tree
`8fba9c95d243c952e40702ef47398e9fc32b1db2`. The actual one-line subject is
`Measure weak-metadata cleanup and retain native census evidence`, with no body.
The [native census and retained evidence](measurements/runtime-helper-census-2026-11-30/README.md)
rule out a weak-metadata final-free optimization for these workloads; no runtime
change or elapsed-time benefit is claimed.

All nine production jobs pass in [46480742014](https://github.com/e6qu/fun-with-pipes/actions/runs/46480742014),
final attempt 2. Seven results carry forward from attempt 1. Regular Intel macOS
`142135176862` and ARM macOS ownership `142135177341` reran successfully after
the [original interruptions](measurements/runtime-helper-delivery-2026-11-30/README.md).
No assertion failure was found in the cancelled Intel log; subsequent uploads
had DNS errors. ARM ownership never acquired a runner. Original records remain
retained; no skipped execution is counted as native support.

[Documentation 46480741233](https://github.com/e6qu/fun-with-pipes/actions/runs/46480741233),
job `142067046549`, passes at the exact head, including permanent reconstruction
of all sixty census cases, sixteen controls and ordinary assembly excerpts.
Before merge, [audit 46514065197](https://github.com/e6qu/fun-with-pipes/actions/runs/46514065197),
job `142184808076`, verifies all ten reports with `issues-all.json == []`.
Each Linux host has 257 retained target logs, regular macOS 131, ownership macOS
126 and Windows 57; each Windows job's 155 started targets match successful
retained results. Benchmark and documentation complete logs are included.

Audit artifact `15424087829` is 1,205,388 bytes, SHA256
`5fde382d6ffbbce707255d5438f5636506bc85b530a5299301bc3abeea14d204`.
Guarded bounded size/hash/CRC, all ten source/log/coverage receipts and the empty
issue list pass (0.18 s CPU, 3.29 s elapsed). Full artifact reconstruction ran on
GitHub. Complete review of all ten job logs covers 3,599,165 bytes and finds no
unexpected diagnostics (1.14/0.13/0.13 s CPU; 20.32/2.27/2.58 s elapsed).

Guarded fetch passes (1.09 s CPU, 3.00 s elapsed). Synchronization then stopped
when free disk fell below 64 GiB; GitHub independently verified tree equality
and the actual one-line message. No limits changed and no historical temporary
evidence was deleted. After free space recovered, the same guard passed local
merge/preservation verification and main synchronization (0.00 s CPU, 0.13 s
elapsed). Stash `451bbf713d451f2d62d80fd7676839404875846a`, backup
`540b0682408d751afb6e439d58a3b887bdcba373` and other worktrees remain preserved.
Duplicate post-merge runs `46516248092` and `46516247199` were cancelled only after
tested/merged tree equality was established; they supply no gate evidence.
The next work branch is `lookup-callsite-attribution`.

## PR 285 delivery

The user merged [PR #285](https://github.com/e6qu/fun-with-pipes/pull/285) at
2026-11-30T12:32:16Z as `cf9863c4710057011672f448417a7406c5112614`.
Tested head `b5a25784d479f1389ca8ce12c84e8b349c0ef882` and the merge both have
tree `399f9cb31260e9bf90401e0e8ffd330d9cc42c80`. The actual one-line subject is
`Retain child-cleanup measurements and strengthen release checks (#285)`, with
no body. Production compiler/runtime/library code remains identical to #284;
the failed structural extension is retained as evidence, not shipped.

All nine production jobs pass in [run 46403341991](https://github.com/e6qu/fun-with-pipes/actions/runs/46403341991),
attempt 1. [Documentation 46403342291](https://github.com/e6qu/fun-with-pipes/actions/runs/46403342291),
job `141795190480`, also passes at the exact tested head. After the user's merge,
[audit 46419720541](https://github.com/e6qu/fun-with-pipes/actions/runs/46419720541),
job `141851471715`, verifies all ten reports with `issues-all.json == []`.
Each Linux host retains 257 target logs, regular macOS 131, ownership macOS 126
and Windows 57; each Windows job's 155 started targets match successful retained
results. Benchmark and documentation full logs are included.

Audit artifact `15378840524` is 1,199,417 bytes, SHA-256
`4039ab255b124bd44c2a02dc866bee3392a64ea150207fbec6e4a5b151b133a5`.
Guarded bounded size/hash/CRC and empty-issue checks pass (0.09 s CPU,
2.51 s elapsed); full native artifact reconstruction ran on GitHub. Every
completed job log was also reviewed under the local guard, with only the
expected macOS OpenSSL notices and three deliberate documentation controls.

Revised [focused run 46400796594](https://github.com/e6qu/fun-with-pipes/actions/runs/46400796594),
job `141786450011`, passes native O1/O2, actual WASI allocator/weak/task cleanup
and all twelve release-suite controls at `f0079be0`. Its complete 67,205-byte
log has no unexpected diagnostics. Guarded source/test/workflow equality with
the final head passes (0.00 s CPU, 0.13 s elapsed).

Post-merge duplicates `46419603082` and `46419602828` were cancelled only after
tested/merged tree equality was verified. Guarded main fetch/switch/fast-forward
passes (1.45/0.00/0.19 s CPU; 3.02/0.13/0.37 s elapsed). Clean main, tree equality,
one-line merge message, stash `451bbf713d451f2d62d80fd7676839404875846a` and
backup `540b0682408d751afb6e439d58a3b887bdcba373` verification passes (0.16 s CPU,
0.24 s elapsed). Existing worktrees are preserved.

## Verified delivery of PR #284

[PR #284](https://github.com/e6qu/fun-with-pipes/pull/284) merged at
2026-11-30T00:22:59Z as `5d29fd7b78df4dbe4d3783a823ea5d17f555968a`.
The tested head was `b0c95953bf7e46eff4f3e3b55fa067cd767bdef0`; both trees are
`1cf741f90bb1cec38daba1d95bfb0bcdc390322d`. The actual squash subject is
`Reduce redundant metadata work during native value release`, with no body.

All nine jobs pass in [production 46318405849](https://github.com/e6qu/fun-with-pipes/actions/runs/46318405849),
attempt 1. [Documentation 46318405761](https://github.com/e6qu/fun-with-pipes/actions/runs/46318405761),
job `141520584693`, passes. The [complete-log audit 46327223825](https://github.com/e6qu/fun-with-pipes/actions/runs/46327223825),
job `141548723143`, verifies all ten reports with `issues-all.json == []`.
Native target logs cover 257 targets per Linux host, 131 per regular macOS host,
126 per ownership macOS host and 57 per Windows host, plus benchmark/docs logs.

Audit artifact `15336618307` is 1,196,317 bytes, SHA-256
`399dfab4726ccb131ff358848be9348bcebc6688669b39f5dfeac1106b5b8fe8`.
Guarded bounded local size/hash/CRC and ten source/coverage-receipt checks pass
(0.08 s CPU, 2.40 s elapsed); full artifact reconstruction ran on GitHub.
Guarded merge receipt verification passes (0.08 s CPU, 1.38 s elapsed), followed
by guarded clean main synchronization (2.16 s CPU, 4.34 s elapsed). Duplicate
postmerge runs `46328562107` and `46328562087` were cancelled only after tree
equality was verified; they supply no gate evidence.

## Pre-delivery handoff (historical)

# Current work

Updated 2026-11-30. **Current work: prove and measure a last-owner final free.**
The user merged [#283](https://github.com/e6qu/fun-with-pipes/pull/283) as
`b564657c2e1491dc7816099fd8b4e3f2203f09b8`. Local main is fast-forwarded and the
new branch is `proved-last-owner-free`, published as [PR #284](https://github.com/e6qu/fun-with-pipes/pull/284).

**Next: finish any outstanding exact-head gates and squash-merge #284.**
The [PR's live delivery receipt](https://github.com/e6qu/fun-with-pipes/pull/284)
identifies the final head, every gate and the merge result. The measured repair
and retained evidence are complete; preserve the original failure. After delivery,
remaining project goals stay in PLAN; old preparation entries are not new tasks.
The [reciprocal small-free repair](measurements/reciprocal-final-free.md) freezes
the next source change and counterfactual before implementation: reuse the
existing exact slot reciprocal to remove the physical allocator's integer
division. Keep all original limits and observations. Eight jobs plus docs pass
on `0bbbf5bf`; Intel macOS ownership job `141430239307` was cancelled mid-shard
without a test failure or timeout. Its isolated retry `141476959641` in run
`46289693617` passes all native tests and ownership evidence, but the early
native-corpus upload fails with `ENOTFOUND`. Add the same one-retry policy used
for individual test logs: keep both attempts visible and fail on a second failure.
The log auditor accepts only that exact timed DNS diagnostic after a successful
retry and successful job; all unrelated diagnostics remain failures. Eleven
focused audit controls pass under `python3 scripts/local-guard.py python3
scripts/test-production-log-audit.py` (0.09 s CPU, 0.25 s elapsed). Guarded
`actionlint .github/workflows/ci.yml` passes (0.21 s CPU, 0.39 s elapsed).
The preceding `f8cc8d10` matrix and docs both pass.
Preparation is frozen at `da337cdf`, tag
`roadmap/proved-free-repair-plan-2026-11-29`. The implementation changes only
the small-free slot index from division to the already stored reciprocal product.
Native probes now exhaust all offsets for all forty classes, free/reuse every
class and allocation kind, cover wide/big cleanup and reject a corrupted actual
reciprocal. Local source/assembly/acceptance controls pass (eleven tests,
0.12 s CPU, 0.62 s elapsed); guarded Rust formatting passes (0.00 s CPU,
0.14 s elapsed). Native checks and repaired measurements pass as recorded below.
The collector keeps the original reference, limits and workloads and adds an
explicit unrepaired-candidate counterfactual for the originally failing input.
Its reader retains the original transformation for the first saved report.
Guarded repair workflow lint and four Python AST checks pass (each 0.00 s CPU,
0.13 s elapsed), as do the roadmap audit (489 link sets, 106 immutable records,
eight steps; 0.36 s CPU, 2.87 s elapsed) and staged whitespace (0.00 s CPU,
0.01 s elapsed). No local compiler build or performance measurement ran.
Repair/collector source is `0f021149`, tag
`roadmap/proved-free-measure-repair-2026-11-29`. Native/WASI checks `46305503147`,
native comparison `46305528950`, production `46305488198` and docs `46305488178`
are dispatched. A guarded source-only check verifies that the counterfactual
service C exactly matches the failed candidate on both hosts (SHA-256
`ae065ff5f646ab9ce77ae975792b97692b2a17ed9b9a9a5724670870feda9e7a`;
0.00 s CPU, 0.13 s elapsed). This is source identity, not a new timing result.
Focused `46305503147`, job `141479798424`, now passes the expanded O1/O2 native
probe, actual WASI checks and all twelve physical-release suite tests.
Documentation `46305488178`, job `141479741955`, passes, including reconstruction
of the unchanged first comparison with the extended reader.
Both native comparison jobs pass: ARM64 `141479883370` and AMD64 `141479883707`
in `46305528950`. All 32 service timings and six HTTP timings qualify and pass;
ARM64 HTTP session 1/256 and AMD64 HTTP session 2/64 remain unqualified. There
are no qualified regressions or frame-alias gaps. The repaired AMD64 64-expiration
case is 1.32–1.54% faster than the original reference in its two sessions.
At the original failing 4,096-batch input, the repair is 1.08–1.33% faster than
the unrepaired candidate on AMD64 and 0.36–0.37% faster on ARM64, with all four
comparisons qualified. Both native readers verify removal of the physical-free
division, exact count/storage invariants and compiler/text/frame limits.
The source repair has demonstrated benefit; these results do not attribute the
entire original 3.16% slowdown to one instruction or erase that failed experiment.
Saved-data export `46308209108`, job `141488355657`, reconstructs both native
records but stops at 100,754,035 AMD64 text bytes against the unchanged
100,663,296-byte cap. C packing now shares exact prefixes/suffixes with one
retained source and stores only the differing bytes when that saves space.
Every original path still resolves to its original SHA-256; both old whole-source
and new explicitly versioned packing remain readable. Twelve focused controls
pass, including changed-middle rejection (0.09 s CPU, 0.54 s elapsed).
Exporter `240fde10` is tagged `roadmap/proved-free-export-repair-2026-11-29`.
Its retry `46309249163`, job `141491644003`, never started after more than fifteen
minutes and was cancelled after publishing its replacement. Architecture-neutral
saved-byte export now uses the standard ARM documentation-audit runner at
`0c9dced6`, tag `roadmap/proved-free-export-arm-2026-11-29`; workflow lint passes
under the guard (0.00 s CPU, 0.14 s elapsed). Replacement `46310874636`, job
`141496738367`, likewise remained unstarted and was cancelled after publishing
macOS export `c24620b7`, tag `roadmap/proved-free-export-macos-2026-11-29`.
Its lint check passes under the guard (0.00 s CPU, 0.13 s elapsed).
Run `46312140114`, job `141500709235`, passes and retains the same saved Linux
bytes on macOS; it does not execute those binaries or establish platform coverage.
The [repaired report](measurements/proved-last-owner-repaired-2026-11-29/README.md)
retains 90,408,516 ARM64 / 98,515,586 AMD64 text bytes and a 22,564,443-byte ZIP,
within all original limits. Artifact `15330312980` is 21,098,628 bytes, SHA-256
`7861e43938d161ce4a528f90ef33d4824cf2f8ee2ba6c847f9b824635c186ecb`.
`python3 scripts/local-guard.py python3 /private/tmp/fwp-284-retain-export.py`
passes download, exact size/hash, outer ZIP CRC and exact native-audit-summary
comparison (0.18 s CPU, 6.60 s elapsed). Only bounded text was downloaded;
full reconstruction remains on GitHub. Hardware records identify four Neoverse-N2
CPUs and four Intel Xeon 6975P-C CPUs. The first AMD64 run used EPYC 9V74;
only within-experiment ratios and the same-host counterfactual establish benefit.
The original failed experiment remains retained. Documentation now reconstructs
both reports. Its workflow lint passes under the guard (0.16 s CPU, 0.25 s elapsed).
The complete repaired-source production matrix `46305488198` now passes all
nine jobs at `0f021149`; docs and focused native/WASI checks also pass. This is
separate from final publication gates.

First publication head `786117da` passes documentation `46313339609`, job
`141504502865`, including both retained reconstructions and audit controls.
Its benchmark and both ARM macOS jobs pass. Focused guarded log inspection finds
no benchmark diagnostics, only the three deliberate documentation failure controls
(0.20 s CPU, 3.40 s elapsed), and only the recognized OpenSSL notice in ARM macOS
ownership (0.16 s CPU, 2.40 s elapsed). Full target/archive audit is still required.
Regular Intel macOS job `141504503577` in production `46313339672` fails checkout:
a transfer timeout is followed by two failures resolving `github.com`. No tests
ran; later missing-source/artifact errors follow that failed checkout. GitHub
rejects an isolated retry while the containing run is still active (HTTP 403).

That failed job exposes an audit edge case: the jobs API reports a failed
`continue-on-error` upload step with a successful conclusion, while its failed
outcome triggers the retry. The auditor now uses the retry conclusion and still
requires exactly one matching DNS diagnostic within the first attempt, a later
successful retry and successful job. Unknown diagnostics remain errors. Eleven
controls pass including the observed API semantics and rejection of a retry
without the exact diagnostic, under `python3 scripts/local-guard.py python3
scripts/test-production-log-audit.py` (0.10 s CPU, 0.26 s elapsed). Publish this
reader repair at the final head and require fresh exact-head gates; it changes
no compiler/runtime or measured program.

The retained-report batch passed `python3 scripts/local-guard.py python3
scripts/check-roadmap.py`: 490 document link sets, 106 immutable preparation
records and eight roadmap steps (0.35 s CPU, 2.75 s elapsed). Guarded staged
whitespace passed (0.00 s CPU, 0.14 s elapsed). A guarded
`git diff --quiet 0f021149 -- src runtime tests lib bench` passed (0.00 s CPU,
0.01 s elapsed): compiler/runtime, tests and measured programs match the accepted
measured source. Final delivery requires all nine production gates,
documentation and the complete-log audit at the exact final head.

## Original candidate and CI repair history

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
Focused run `46288109968`, job `141425281443`, passes at `f8cc8d10`: native
ownership, actual WASI storage/count metadata and all twelve `arc_execution` /
`ad_tape_scopes` tests pass. Complete focused logs contain no compiler warnings
or failing tests. Production `46288115191` and docs `46288115016` both pass;
they do not override the original failed performance acceptance.

The proof/limits remain frozen at `a81d969c`, tag
`roadmap/proved-last-owner-free-2026-11-29`. Collector source is `5e6b78c7`, tag
`roadmap/proved-free-measure-2026-11-29`. Both native jobs in `46263464114`
completed collection, then failed the audit's requirement for a named
`fwp_rc_free_obj` symbol. Optimizers may inline or fold that helper. The reader
now verifies native disassembly format and generated destructor symbols without
requiring that inlinable symbol; exact source, binary hashes, counts and frozen
acceptance limits remain required. A focused control covers this case and rejects
wrong-architecture or missing-destructor disassembly. Reconstruction now passes;
do not rerun unchanged timings. Performance acceptance fails as recorded below.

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

Export `46288113799`, job `141425290109`, passes at `f8cc8d10` and reconstructs
both original native and filtered views. The [retained comparison](measurements/proved-last-owner-free-2026-11-29/README.md)
records all 80 observed cases and four controls, exact lookup savings, unchanged
managed storage, sixteen passing compiler-cost comparisons and unchanged frames.
There is no unresolved frame alias. ARM64's sixteen service timing comparisons
pass; AMD64 has nine passes, six unqualified cases and one qualified failure.
All eight HTTP comparisons are unqualified. No input qualifies for a cross-host
speedup claim. AMD64 session 1, 64 expired messages, has ratio **1.031558** against
the frozen **1.02** maximum; both identical-copy controls qualify. This rejected
the first candidate. The reciprocal repair and its separate passing comparisons
are recorded above; preserve the original failure and limits.
Focused inspection of retained AMD64 service disassembly confirms that the
selected list/array last-owner paths bypass the second lookup. Function placement
also changes, but its causal role is unproved. The subsequent source repair uses
the existing exact reciprocal, with a frozen counterfactual and unchanged limits;
no unchanged timing rerun was used to obtain acceptance.

Artifact `15321590441` is 21,024,381 bytes, SHA-256
`0668c49ee3670abf4abc720f9908e3e697d0264180411e7aef41140b05b8f28c`.
Guarded download (0.16 s CPU, 7.30 s elapsed) and size/hash/outer CRC verification
(0.00 s CPU, 0.13 s elapsed) pass. The bounded text archive is retained; no native
archive was downloaded locally. Documentation CI now reconstructs the retained
comparison, including its failed acceptance. The separate repaired-source
comparison and final delivery requirements are recorded in the current section.
The retained-report update passes guarded `actionlint .github/workflows/roadmap.yml`
(0.15 s CPU, 0.25 s elapsed) and `python3 scripts/check-roadmap.py`
(488 link sets, 106 immutable records, eight steps; 0.38 s CPU, 2.90 s elapsed).
Staged whitespace passed (0.00 s CPU, 0.13 s elapsed). At that report update,
compiler/runtime and both applications still matched frozen collector `5e6b78c7`;
the subsequently measured reciprocal repair changes that source explicitly.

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
