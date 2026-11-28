# Charged peaks qualify at coarse resolution, not for small service gates

**Both native hosts pass coarse calibration and fail fine calibration. None of
the sixteen host/case combinations qualifies for a fine-memory gate.** Cgroup
accounting therefore does not replace the four historical 5% RSS limits or prove
a new service memory improvement. The experiment's stopping rule applies: keep
these outcomes rather than changing thresholds or repeating unchanged runs.

[Collection 46189740149](https://github.com/e6qu/fun-with-pipes/actions/runs/46189740149)
passes at `3ce6819e38f8c7d20aedcf90e21f2c5646fbaba4`, retained by
`roadmap/charged-memory-settlement-2026-11-28`. All 416 corrected executions
reconstruct. Fifteen native lifecycle/failure tests and five altered-record
controls pass on each host. The
[protocol](../charged-memory-protocol.md) fixes the qualification rules before
collection and records the release-counter repair. The
[175 initial executions](../charged-memory-first-2026-11-28/README.md) remain
separate, including both failed release observations and original fine misses.

## What was measured

Each fresh cgroup contains GNU time, its child and any descendants. The Python
observer remains outside. `memory.peak` is the largest charge to this group:
anonymous pages, charged file pages and kernel storage. Shared pages may have
been charged elsewhere, and pre-entry charges do not migrate with a process.
This is a different quantity from process RSS or all resident pages. No startup
value is subtracted from an application peak.

Each host runs 80 calibration executions: ten controls, four rounds and two
identical binary paths in alternating order. It then runs 128 service executions:
64/4,096 messages with 16-integer payloads, four outcomes, four balanced rounds
and reference/reference-copy/candidate/candidate-copy. Service batches use the
original C-only pilot counts. Reference is #278 and candidate is #279's proof;
their exact original executable bytes come from run `46067853489`, source
`33149ad2fd888a66ff36b8eb7f2c5b61faccfccb`. They are not rebuilt.

The ARM64 host is Neoverse-N2 on Linux `7.0.0-1020-azure`; AMD64 is Intel Xeon
6975P-C on `7.0.0-1018-aws`. Both use 4 KiB pages and libc `2.39-0ubuntu8.12`.
These native Ubuntu hosts are not the original timing containers. Exact loaded
library hashes, GCC versions and launcher/control O2/no-LTO/architecture commands
are retained. Timing text checks program output only; no new speed claim or
ordinary-time acceptance is collected.

## Calibration establishes a resolution limit

Calibration error is touched peak minus the same round/path's untouched peak,
minus the known touched allocation. It diagnoses the observer; it is not a
baseline subtraction applied to service peaks. Every signed error is retained.

| Touched increment | ARM64 calibration error, KiB | AMD64 calibration error, KiB |
|---|---:|---:|
| 64 KiB | −316 to +188 | −316 to +188 |
| 256 KiB | −280 to −20 | −280 to +232 |
| 1 MiB | −272 to −20 | −276 to −20 |
| 32 MiB | −284 to −20 | −280 to +236 |
| 64 MiB | −276 to +224 | −284 to −16 |

The largest identical-control differences are 260 KiB on ARM64 and 504 KiB on
AMD64. Both exceed the 128 KiB fine criterion. The 256 KiB increments also miss
their ±128 KiB criterion. Both hosts meet coarse calibration: every 32/64 MiB
error and every copy difference stays within 1 MiB.

Qualification describes these controls on these hosts, not a universal error
bound. Its tolerance is not an automatically allowed application regression.
A future MiB-scale charged budget still needs contemporaneous calibration and
copy controls, plus a frozen workload and explicit margin for observed variation.

## The small service is not a qualified percentage comparison

Across the 64 copy pairs per host, 28 ARM64 and 25 AMD64 pairs differ by more
than 5%. The largest ratios are 1.33871 and 1.41361 respectively. Each case
requires all eight pairs to meet both 5% and 128 KiB, in addition to globally
qualified fine calibration.

| Population / outcome | ARM64 maximum copy ratio | AMD64 maximum copy ratio |
|---|---:|---:|
| 64 / delivery | 1.33871 | 1.41361 |
| 64 / cancellation | 1.01613 | 1.35870 |
| 64 / expiration | 1.33333 | 1.34409 |
| 64 / handled error | 1.32804 | 1.35135 |
| 4,096 / delivery | 1.14253 | 1.14773 |
| 4,096 / cancellation | 1.14932 | 1.14512 |
| 4,096 / expiration | 1.14932 | 1.14773 |
| 4,096 / handled error | 1.14932 | 1.00397 |

Only ARM64 small cancellation and AMD64 large handled-error meet their local
copy controls; neither qualifies overall because fine calibration fails. Small
service charged peaks range from 736–1,080 KiB and large peaks from 1,760–2,040
KiB across both hosts, roles and copies. Their scale makes the observed variation
material. All candidate/reference ratios remain in the raw analysis and are not
selected or presented as memory acceptance.

## Release verification and failure controls

The immediate anonymous counter is nonzero in 20/128 ARM64 and 8/128 AMD64 service
executions even though the groups are empty. After the fixed three-second wait,
every settled anonymous counter is zero. Every one of the 416 peaks is unchanged
between immediate and settled reads. The observer preserves both snapshots;
it does not poll for a preferred peak or reset a high-water mark.

Known touched 32/64 MiB transients survive unmapping in the peak; worker storage,
simultaneous parent/child allocations and executable replacement are included.
Untouched and deliberately pre-entry 32 MiB mappings fail the touched-charge
validator. Deadlines before/after entry, a child that changes its process session,
failed commands, signals, read failure, actual OOM and a handled task limit all
exercise cleanup or rejection. Every observation verifies an empty group and
removes it. Limits remain 256 MiB, no swap and 32 tasks.

Five altered records reject a changed peak, group membership, limit event,
release counter and cleanup claim, including refreshed hashes on altered raw
files. New records require the delayed snapshot; historical preparation uses
its explicitly separate reader. No compiler or language runtime semantics change.

## Reproduce and use the result

[The reader](read.py) reconstructs all raw files, membership, limits, schedules,
qualification and altered-record controls without executing native images.
Run/artifact/job metadata and full job logs accompany the text archive. Runner
export verifies original source and archive identities and checks reconstruction
again after filtering.

[Export 46192770122](https://github.com/e6qu/fun-with-pipes/actions/runs/46192770122)
passes those checks. Its artifact `15282107980` is 2,058,871 bytes, GitHub SHA-256
`f18695558dca95a42973f2df5eb3f00f8e9622e8ca41bf47bc677d6818670021`.
Native images stay on runners; only small text evidence is retained here.

For the next optimization, keep exact managed-storage counts and named resident
snapshots separate from coarse charged peaks and ordinary time. Do not turn
terminal residency into a transient maximum or this calibration into historical
RSS acceptance. Refresh current executed-cost attribution after the two delivered
ownership improvements before selecting another change; the old CPU shares
describe the program before those improvements.
