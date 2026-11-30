# Child cleanup: correct release, insufficient benefit

The structural last-owner extension is rejected under its
[original acceptance contract](../child-cleanup-last-owner.md#selected-extension-and-frozen-acceptance).
Focused native/WASI correctness passes and the expected checks disappear, but
two ARM64 HTTP destructor frames grow by 16 bytes. No service or HTTP input
takes at least 1% less time in both sessions on both native hosts. The shipping
compiler, runtime and library therefore retain merged #284's implementation.
The experiment is preserved rather than rerun with unchanged code or weaker
limits. It does not establish parity with C or resolve earlier memory misses.

## Implementations and equivalent work

Reference: merged #284, `5d29fd7b78df4dbe4d3783a823ea5d17f555968a`.
Experimental compiler: `2d5bbf73e24120598936d7d76fb5a947d163bf2d`.
Measured source and repaired collector: `98f062f573b273f439c75050fba1880ebcb26764`,
tag `roadmap/proved-free-measure-child-cleanup-collector-2026-11-30`.
Production code and tests at those two experiment revisions are identical.
The proof and all acceptance limits were frozen at `7c983661` before implementation.

[Native run 46394627170](https://github.com/e6qu/fun-with-pipes/actions/runs/46394627170)
contains ARM64 job `141765386653` and AMD64 job `141765386704`.
The reference repeats a final count check after child cleanup. The candidate
uses the existing proved-free helper after checking the complete monomorphic
cleanup graph. It admits structural data and weak metadata; it excludes
closures, strong resources and unknown cleanup. Field order, physical-free
order, allocation policy, weak-target semantics and guarded view/tail traversal
are identical. Independent C reconstruction permits only the selected final
frees and two explanatory comments.

| Native host | Hardware and kernel |
|---|---|
| ARM64 Ubuntu 24.04 | Four Neoverse-N2 CPUs; Linux 7.0.0-1020-azure |
| AMD64 Ubuntu 24.04 | Four Intel Xeon 6975P-C CPUs; Linux 7.0.0-1018-aws |

Both compilers use Rust 1.99.1 at O1 with debug/overflow assertions. Ordinary
programs use GCC 13.3.0, GNU11, O2, explicit `armv8-a`/`x86-64`, no LTO and
disabled floating contraction. Separate observed builds use O1/O2.

Both implementations deliver, cancel, expire or reject 64/4096 service messages
with sixteen-integer payloads. Reference-only pilots choose fixed batch counts
before timing; service time covers construction, dispatch and cleanup on one
pinned CPU. HTTP validates 64/256 sequential requests over one persistent
connection, timing the request loop separately from startup/shutdown. Client
and server share the host. Exact compiler commands and inputs remain retained.

Each input has two sessions, two warmups and sixteen rotated rounds of
reference, identical reference copy, candidate and identical candidate copy.
Timing qualifies only above 5 ms with at most 2% copy-median spread. Qualified
candidate/reference ratios must be at most 1.02. The additional benefit rule
requires the same input to reach 0.99 or less in all four qualified host/session
views. Compiler emission uses the same design with 5% copy/regression limits.

## Timing and acceptance

All sixteen ARM64 service comparisons qualify; their ratios range from
0.98981 to 0.99410. No input reaches 0.99 in both sessions. Fifteen AMD64 service
comparisons qualify, with ratios from 0.98132 to 0.99585; session 2 with 64
cancelled messages is noisy. Its apparently larger gain is not qualified.

| HTTP input | ARM64 session 1 | ARM64 session 2 | AMD64 session 1 | AMD64 session 2 |
|---|---:|---:|---:|---:|
| 64 requests | 0.99083, noisy | 1.01152 | 1.00501, noisy | 0.96001 |
| 256 requests | 1.01501 | 0.98705 | 1.01979 | 1.01061 |

Ratios compare candidate time with reference time; values above one are slower.
All six qualified HTTP results meet the 2% nonregression limit, but neither
input meets the cross-host benefit rule. The two noisy HTTP comparisons and
the noisy AMD64 service comparison remain unresolved. There is no qualified
runtime regression, but that alone does not satisfy acceptance.

## Ownership, storage and compiler costs

The eighty observed cases and four missing-free/extra-lookup controls retain
the exact expected work. At 4096 service messages, delivery/cancellation/
expiration/error remove 20,481/19,457/16,384/14,340 additional lookup and
last-owner predicate entries. HTTP removes 120 per additional request.
Pre-existing proved frees are counted in both variants and do not inflate
these savings. Ordinary native assembly separately confirms changed release
calls; inserted counters are not evidence of machine instruction counts.

Retains, decrements, allocation requests/bytes and managed live/peak storage
stay unchanged. The 4096-delivery reference makes 73,750 allocation requests
for 2,425,128 bytes, reaches 1,016,280 peak managed bytes and returns to its
initial 320 live bytes. HTTP allocation slopes also match. Ordinary process
RSS is diagnostic; this experiment does not replace the earlier fine-memory
qualification or its failures.

All sixteen compiler C-emission time/RSS comparisons qualify and pass the 5%
limit. C compilation is recorded separately. Native text remains within the
larger of 1% or 256 bytes:

| Text bytes | Reference | Candidate | Difference |
|---|---:|---:|---:|
| ARM64 service | 92,851 | 92,915 | +64 |
| AMD64 service | 99,836 | 99,836 | 0 |
| ARM64 HTTP | 1,379,058 | 1,379,266 | +208 |
| AMD64 HTTP | 1,486,643 | 1,486,571 | −72 |

The destructor-frame limit fails on ARM64. `fwp_drop65`, the nested optional
header-pair list, grows from 48 to 64 bytes; `fwp_drop37`, JSON, grows from 32
to 48 bytes. The saved ordinary assembly retains the same child-call structure
and shows new register saves: `x23` at stack offset 48 and `x21` at offset 32.
These are ordinary register-allocation decisions around the changed free call
path. A logical operation saving does not guarantee smaller frames. The
evidence does not justify special-casing these generated names or broadening
the proof to chase a timing threshold.

## Correctness and retained evidence

[Focused run 46394617565](https://github.com/e6qu/fun-with-pipes/actions/runs/46394617565),
job `141765351866`, passes the experimental type-proof controls, raw
interpreter/native agreement, O1/O2 alias/count/reuse/free-order probes, real
WASI allocator/count-table and weak/task cleanup, and twelve physical-release
suite tests. Its complete log has no unexpected diagnostics. The
[first checks](../child-cleanup-first-checks-2026-11-30/README.md) retain the
missing Asyncify tool and wrong census archive failures; both were repaired
before this measurement, without changing production code or acceptance limits.

The original ARM64 reader stopped at its first frame assertion. The repaired
reader records both frame failures and continues reconstruction; its command
still fails acceptance when regressions exist. Export verifies original native
artifact hashes and all saved records, then reconstructs a bounded text view
without executing native binaries. The retained reader requires the original
two frame failures, zero cross-host speedups and all three noisy comparisons.
Run `python3 docs/measurements/child-cleanup-rejected-2026-11-30/read.py` on GitHub.

[Export 46401082309](https://github.com/e6qu/fun-with-pipes/actions/runs/46401082309),
job `141787437112`, passes at reader source
`1e653ad5bacfde9b76e1da453b2c8557049627e4`. It runs on ordinary Linux and only
reads saved bytes; original native execution remains on the two collection
hosts. Artifact `15369997369` is 20,610,378 bytes, SHA-256
`2b34318ae455b750309d6a19bdcea0431f81dc052ff860e8f0aa52c4dd6ec758`.
Run/job/artifact metadata and summaries are retained as gzip JSON; `reports.zip`
contains the bounded text evidence and original native audit receipts.
The complete focused correctness log is retained separately.

Guarded local download verifies export size/hash/outer CRC and recorded summary
identities (0.18 s CPU, 7.59 s elapsed). Full reconstruction stays on GitHub.
The initial macOS export was cancelled while still queued; it executed no audit.
The earlier reader-only matrices were superseded, not counted as final gates.
The shipping tests restore checked-free counts, preserve the expanded alias/
release-order controls and pass focused validation `46400796594`, including
native O1/O2, actual WASI allocator/weak/task cleanup and twelve release-suite
controls. All nine final production jobs, documentation and complete-log/native
artifact audit pass. [Delivery receipts](../../development-receipts-2026-11-30.md#pr-285-delivery)
verify the user's merge and equal tested/merged trees.
