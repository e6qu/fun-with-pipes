# Qualify charged-memory peaks before using them

Use this protocol to decide whether Linux cgroup accounting can constrain a
future compiler change's working memory. A cgroup is a kernel-managed group of
processes. Its `memory.peak` records the greatest memory charged to that group
and its descendants. This includes anonymous pages, charged file pages and
kernel storage; it is **not process RSS** or the sum of all resident mappings.
The measured group includes GNU time itself as well as its child and workers.

[The same-process diagnostic](executable-rss-2026-11-28/README.md) found GNU time
below terminal residency in 254/256 executions and over 5% variation between
ordinary identical copies in 42/128 pairs. Neither those observations nor this
new protocol clears the four historical RSS misses. Do not change their limits.

## Fixed experiment

Run once on each native Linux ARM64/AMD64 Ubuntu 24.04 host. Record source,
kernel, CPU, page size, libc, GCC, executable hashes and cgroup configuration.
Build only the launcher and native controls with GCC O2, no LTO and explicit
architecture flags. Reuse the exact service reference/candidate binaries and
copies from run `46067853489`; verify archive and executable identities.
The host environment is new: record dynamic-library dependencies rather than
claiming the original container's environment or repeating timing acceptance.

Create a fresh empty cgroup per execution, with a 256 MiB memory limit, no swap,
no soft limit and at most 32 tasks. A small native launcher enters it before
executing GNU time. The Python observer stays outside. Verify actual membership
at a pre-exec stop; then continue without tracing or periodic sampling. Preserve
the initial and final raw controller files, GNU-time result, child output and
exit status. Never reset a peak or subtract a startup value from a peak.

Set a 30-second deadline. On every failure, kill the new cgroup, reap children,
verify it is empty and remove it. Refuse missing controllers or unsupported
interfaces. Change no existing group's resource limits and never move unrelated
processes. Charges created before entry remain outside: a deliberate pre-entry
allocation must demonstrate this limitation. A fresh cgroup does not make
already cached/shared file pages become privately charged.

First test lifecycle failures and retained-record reconstruction. Then collect
four balanced rounds of original/copy controls for these known allocations:
untouched 32 MiB; touched-and-unmapped 64 KiB, 256 KiB, 1 MiB, 32 MiB and 64 MiB;
32 MiB in a joined thread; simultaneous 32 MiB parent and child; 32 MiB followed
by exec; and a 32 MiB allocation before cgroup entry. Keep every execution.
Copies must have identical bytes and distinct paths. Alternate their order.

The large controls must preserve at least their touched allocation in the peak:
32/64 MiB, the worker, exec and simultaneous 64 MiB parent/child. Untouched and
pre-entry cases must fail a validator expecting a touched 32 MiB charge. Final
anonymous storage must release. Limit hits, OOM, swaps, escaped processes,
nonzero exits or missing records are failures, not numerical noise.

For each increment, subtract the same round/label's untouched peak only for a
**calibration error**, never as an application peak. Report every signed error.
Fine resolution requires every 256 KiB increment within 128 KiB of its known
size and every identical-copy difference within 128 KiB. Coarse resolution
requires every 32/64 MiB increment within 1 MiB of its known size and every
identical-copy difference within 1 MiB. Report the 64 KiB and 1 MiB observations
too. Qualification failure is a retained result; do not rerun to obtain a pass.

Regardless of resolution outcome, collect the unchanged service as a diagnostic:
eight population/outcome cases, four balanced rounds, reference/reference-copy/
candidate/candidate-copy, using original C-only batch counts. This is 128 service
executions per architecture. Preserve all charged peaks and GNU-time readings;
do not compare one metric's numerator with another metric's denominator.

Each service case additionally needs all identical-copy larger/smaller ratios
at most 1.05 and differences at most 128 KiB to qualify for a future small-memory
gate. Report each case independently, even if another case qualifies. No new
candidate acceptance or speedup is inferred from this diagnostic.

## Prospective acceptance and stopping rule

Keep four distinct claims: exact managed allocation/live-storage counts; resident
pages at named boundaries; charged whole-group peaks; ordinary process time.
Each needs its own observer and controls. A transient peak cannot be recovered
from terminal residency. A charged peak cannot establish exact RSS.

Before a new optimization, freeze its source, workloads, effect/trap/cleanup
checks and budget in the metric it can actually support. Small-memory claims
require fine calibration and per-case copy qualification in that experiment.
Coarse-only qualification supports explicit MiB-scale charged budgets, not
sub-MiB or historical percentage claims. If neither tier qualifies, report the
peak as descriptive and stop selecting optimizations on it. Do not keep changing
the observer or repeating unchanged runs to force qualification.

The next optimization must still come from representative executed-cost evidence;
this experiment changes no compiler or runtime semantics. Preserve unresolved
historical acceptance separately from delivery correctness.

Accounting and migration rules are specified by the
[Linux cgroup v2 documentation](https://docs.kernel.org/admin-guide/cgroup-v2.html).

## Release-counter correction before a completed service batch

Initial run `46188672686` completes all 80 calibration executions on each host,
then fails during the first service case. The groups are empty after successful
process exit, but immediate `memory.stat` still reports anonymous bytes; ARM64's
first service observation reports 303,104 bytes. All raw records remain retained.
This is an observer failure, not a measured release leak or a qualification pass.

Upstream Linux v7.0's
[memory controller](https://github.com/torvalds/linux/blob/v7.0/mm/memcontrol.c)
flushes per-CPU statistics periodically at two-second intervals, while reads
flush only above an update threshold. This mechanism is consistent with the
immediate stale readings; the exact vendor kernel was not rebuilt.

The corrected observer keeps the immediate snapshot and takes one additional
snapshot after a fixed three seconds with no live group members. Require zero
anonymous bytes in that settled snapshot and an unchanged peak between both
reads. Do not poll until a desirable peak appears, reset it or alter thresholds.
The additional interval stays inside the 30-second observation deadline.
Repeat calibration on the corrected observer's new hosts because earlier-host
calibration cannot qualify their service results; retain the original calibration
and partial service observations separately. This repairs the release observer,
not a numerical qualification miss. No completed service batch is repeated.
