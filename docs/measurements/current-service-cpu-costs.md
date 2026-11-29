# Locate service costs after the delivered ownership improvements

The November 10 profiles describe the service before #276 and #279 removed
unnecessary lifetime holds. Use new profiles of the current implementation to
choose the next change. Do not apply the old CPU percentages to current code or
interpret a smaller percentage as a speedup: its denominator is also changing.

This protocol is frozen before collection on `current-service-cpu-costs`, based
on merged #281 (`f848db300871ed3951cdbd59f1dc0e2a1f99a1c4`). The recording commit
is retained by `roadmap/service-cpu-current-2026-11-29`. No compiler, runtime,
service source or profiling boundary changes precede this observation.

## Fixed workload and observation

Reuse [the existing service CPU protocol](service-cpu-costs.md), its collector,
repaired symbol reader and independent audit. Keep the following choices fixed:

- Native Linux ARM64 and AMD64, fwp/C/Rust/Swift, the existing separate service
  and checking callers, O2-equivalent settings, no LTO and explicit baseline
  architectures. Use the workflow's GCC 13.3, Rust 1.99.1 and Swift 6.4.2 settings;
  retain actual installed versions, host topology, kernel, commands and image IDs.
- Check 64 and 4,096 messages, each with 16 integers, for delivery, cancellation,
  expired receivers and handled errors. All 32 peer/case results per host must
  match independently computed checksums, delivery counts and handled-error
  outcomes. Physical-release counts remain a separate ownership observation;
  neither these result fields nor CPU samples measure released storage.
- Profile the sixteen large peer/cases per host. For each, retain every trial
  in the existing 16–16,384 batch ladder, stopping at the first trial with at
  least one second of service work. Retain one ordinary and one sampled
  invocation at that batch count. These independent batch choices do not
  support peer elapsed-time ratios or an ordinary-time acceptance decision.
- Pin to one allowed logical CPU without claiming exclusivity. Keep 997 Hz
  user CPU-clock sampling, explicit general-purpose registers, 32 KiB stack
  snapshots, a 256 KiB event buffer and 120-second child deadlines. Probe
  recording/decoding before compiler builds; unsupported observation fails.
- Retain exact generated C and function names, native images and their hashes,
  the pinned perf source/repair, tool versions and enabled unwind features.
  Keep binaries and large raw recordings on runners; export verified text
  evidence for the repository. Preserve all first-attempt failures.

## Reconstruct before interpreting

The independent audit must reconstruct results, first qualifying pilot choice,
raw/decoded sample counts and periods, and every attribution row. Lost samples,
missing cases, altered totals and false phase assignments must fail their
existing controls. Audit all compiler and profiler diagnostics on both hosts.

Export verifies the original artifact identity, streams every original member
through its hash/CRC checks, and checks native ELF headers. It writes only the
bounded text view, preserving original hashes for omitted native bytes. The
retained reader reconstructs the text independently and identifies native-byte
verification as a runner receipt. A failed extraction/export is not a failed
service observation and does not authorize rerunning a completed collection.

Report each sample once by phase and once by operation. Retain actual classified
ancestors as well as leaves; report unresolved leaves, unknown ancestors and
entirely missing stacks separately. Inlining can erase the construction/dispatch/
drain boundaries in fwp. Do not invent those phases from an instruction name or
count every allocation helper as ownership work. Cleanup push/pop leaf shares
and the broader ownership category use different rules and must not be added
into a promised saving. Include all peers and all four outcomes, not just the
largest apparent opportunity.

One completed collection is the observation. Do not repeat it to obtain a more
convenient profile. A decoder repair replays the original recordings; preserve
both the failed reader and corrected reconstruction. An execution failure
requires a documented cause and repair before collecting unfinished work.

## Decision after the observation

Choose a concrete compiler, runtime or library change only after the current
profiles and source evidence identify executed work worth removing. Inspect
the same mechanism in the maintained HTTP endpoint before claiming a reusable
service improvement. Freeze that candidate's semantics, exact ownership and
physical-release controls, whole-service time and compiler-cost limits before
implementing it. Keep ordinary inference, pipes and observable cleanup/trap order.

The [charged-memory result](charged-memory-2026-11-28/README.md) qualifies only
coarse observations. Future small-service memory claims need exact managed
storage and explicitly named resident snapshots; neither is a process transient
maximum. A coarse charged budget needs contemporaneous calibration, identical
copies and an explicit absolute margin. Do not relabel the four historical RSS
misses or tune the observer until it passes. CPU samples alone establish neither
allocation counts nor memory acceptance nor a new C/Swift speed ratio.
