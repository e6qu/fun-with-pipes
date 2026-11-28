# Initial charged-memory collection stops at unsettled release counters

Both native jobs complete their 80 fixed calibration executions, then reject a
service observation whose cgroup is empty but whose immediate anonymous counter
is nonzero. No service case or complete service batch finishes. These are failed
release observations, not proof that application-owned storage survived exit.

| Host | Calibration executions | Accepted service executions before rejection | Rejected service observation | Immediate anonymous bytes |
|---|---:|---:|---|---:|
| ARM64 | 80 | 0 | 64 messages, full delivery, round 0 reference | 303,104 |
| AMD64 | 80 | 13 | 64 messages, full delivery, round 3 reference | 323,584 |

All 175 executions remain in the archive, including the two rejected ones. Both
initial calibrations fail the fixed fine-resolution criteria and meet the coarse
criteria. Those results describe these original hosts; they cannot qualify a
later host or supply a completed service comparison.

[Collection 46188672686](https://github.com/e6qu/fun-with-pipes/actions/runs/46188672686)
uses source `75dd4688c6cb7c79f85d9013fc472e7d701c1bff`. All thirteen native
lifecycle/failure tests pass before collection on each host. The collector saves
after each accepted execution, so ARM's first rejected execution has raw files
but no service-case summary entry. The reader explicitly checks that shape.

Upstream Linux v7.0's
[memory controller](https://github.com/torvalds/linux/blob/v7.0/mm/memcontrol.c)
aggregates per-CPU statistics periodically and may avoid a read-triggered flush
below its update threshold. This is consistent with the observed stale counters;
it does not reconstruct the exact vendor kernel. The
[protocol correction](../charged-memory-protocol.md#release-counter-correction-before-a-completed-service-batch)
preserves the immediate snapshot, adds one fixed three-second post-exit snapshot
and requires unchanged peak and zero settled anonymous bytes. No qualification
threshold changes, and these original fine-resolution misses remain visible.

[Export 46192037598](https://github.com/e6qu/fun-with-pipes/actions/runs/46192037598)
verifies original source, archive size/SHA-256 and members, reconstructs all raw
observations and checks the filtered text export. It repairs the earlier export
`46189743664` reader failure on ARM's missing first-case summary; native records
are unchanged. Export artifact `15281967823` is 824,910 bytes, GitHub SHA-256
`f11aafb1c07d214ad30247025e3a5f94b15cbb771a60c998408609a47e3de3bf`.

[The reader](read.py) checks every retained member against the exported hash and
reproduces both rejected release observations. It never runs native images or
turns these failed collections into acceptance evidence. Original job logs and
run/artifact/job metadata accompany the records. The four historical RSS limits
remain unchanged and open.
