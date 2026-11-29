# Repaired last-owner release comparison

This comparison evaluates two changes in native value destruction: omit a
redundant count lookup when the generated destructor already proves last
ownership, and use the allocator's existing reciprocal to locate a small
allocation's count slot during physical release. The second change replaces
integer division with an exact multiply-and-shift. Allocation policy, layout,
ownership boundaries and managed storage requirements stay unchanged.

**The repaired candidate passes the frozen measurement limits on both native
architectures.** All 32 service comparisons qualify and pass. Six HTTP comparisons
qualify and pass; two remain unresolved. Compiler time/RSS, exact count/storage,
native text and destructor-frame checks pass. These measurements supplement the
required final-head production, documentation and complete-log gates; they do
not replace those gates or complete the historical memory goals.

## The failed candidate and the source repair

The [first candidate](../proved-last-owner-free-2026-11-29/README.md) had one
qualified AMD64 regression: 64 expired messages took 3.16% more time against
the original 2% maximum. That result remains failed, with its original samples,
copy controls and fourteen unqualified comparisons. It was not rerun unchanged.

Ordinary disassembly showed that the physical allocator still divided the
object's byte offset by its slot size, after count lookup had already used a
precomputed reciprocal for the same calculation. The
[repair proof and counterfactual](../reciprocal-final-free.md) were frozen at
`da337cdf`, tag `roadmap/proved-free-repair-plan-2026-11-29`, before production
code changed. With offsets below 65,536 bytes and slot sizes from 16 through
16,384 bytes, the existing reciprocal produces the exact integer quotient.
Native probes compare every byte offset in all forty actual size classes,
exercise physical release/reuse across every allocation kind, preserve wide/big
cleanup and reject a deliberately corrupted reciprocal in real heap metadata.

Repair and collector source: `0f021149c821e3294c2ffac65a511656c1897920`, tag
`roadmap/proved-free-measure-repair-2026-11-29`. The original reference remains
`b564657c2e1491dc7816099fd8b4e3f2203f09b8` (#283). The
[original last-owner proof and numerical limits](../proved-last-owner-free.md)
are unchanged. The changed compiler/runtime were measured once per host in
[run 46305528950](https://github.com/e6qu/fun-with-pipes/actions/runs/46305528950):
ARM64 job `141479883370` and AMD64 job `141479883707`. Both independent audits pass.

| Architecture | Hardware / kernel |
|---|---|
| ARM64 | Four Neoverse-N2 CPUs; Linux 7.0.0-1020-azure |
| AMD64 | Four Intel Xeon 6975P-C CPUs; Linux 7.0.0-1018-aws |

The first AMD64 experiment used AMD EPYC 9V74 hardware. Compare implementations
within each experiment; historical absolute times are not directly comparable.
The new counterfactual runs both source variants on the same Xeon host and does
not establish the repair's benefit on the earlier EPYC host.

## Equivalent work and timing scope

Both implementations run the same service program: deliver, cancel, expire or
reject 64/4096 messages with 16-integer payloads. Reference-only pilots select
the batch count before each comparison. Timing covers the reported complete
service work, with the process pinned to one available CPU. HTTP compares the
same API server and 64/256 validated requests over one persistent connection.
Its timing covers the request loop, separately from startup/shutdown;
client/server scheduling remains shared.

Ordinary native programs use GCC 13.3.0 at O2, GNU11, explicit `armv8-a` / `x86-64`,
`-fno-lto` and `-ffp-contract=off`. Observed count/storage builds use O1 and O2.
Both fwp compilers use Rust 1.99.1 with the same O1 build profile and enabled
debug/overflow checks. Exact commands, hardware/kernel identity, code and stack
records are retained. Observer builds are separate from ordinary timed binaries.

Each ordinary comparison rotates reference, its identical copy, candidate and
its identical copy through two warmups and sixteen rounds, in two sessions on
each host. Copy medians must differ by at most 2%, and measured durations must
reach 5 ms. A qualified candidate/reference ratio must not exceed 1.02.

All service comparisons qualify: the repaired candidate takes 1.09–1.58% less
time on ARM64 and 0.44–1.83% less on AMD64. Four inputs meet the additional
cross-host speedup rule of at least 1% less time in both sessions on both hosts:
64 expired messages, and 4096 delivered, expired or error messages. This is a
comparison between two fwp implementations, not evidence of parity with C.

The formerly failing 64-expiration input takes 1.54% and 1.32% less time than
the original reference in the repaired AMD64 sessions. Those sessions select
1024 batches. The separate comparison below retains the original failing
experiment's 4096-batch input to isolate the source repair.

HTTP has a measured tradeoff: ARM64's qualified 64-request comparisons take
1.41% and 1.62% more time, within the original 2% limit. Its session-2 256-request
case takes 1.11% less time; session 1 at 256 requests is unqualified. AMD64's
qualified HTTP ratios range from 0.9880 to 0.9977; session 2 at 64 requests is
unqualified. Neither HTTP input meets the cross-host speedup rule. All ratios
and copy controls remain in [the reconstructed summary](summary.json).

## Isolating the reciprocal repair

The counterfactual rebuilds the exact failed candidate's C and compares it with
the repaired candidate at 64 expired messages, 16-integer payloads and 4096
batches. The unrepaired service C is byte-identical to the first experiment on
both hosts: SHA-256
`ae065ff5f646ab9ce77ae975792b97692b2a17ed9b9a9a5724670870feda9e7a`.
This is a separate two-session, four-way comparison with the same warmups,
rounds and copy limits. Its prospective AMD64 target requires at least 1%
less time in both qualified sessions; ARM64 requires qualified non-regression.

| Host / session | Unrepaired median | Repaired median | Repaired / unrepaired |
|---|---:|---:|---:|
| ARM64 / 1 | 223.548342 ms | 222.7356195 ms | 0.996364 |
| ARM64 / 2 | 223.5260605 ms | 222.7027305 ms | 0.996317 |
| AMD64 / 1 | 187.403588 ms | 185.3758795 ms | 0.989180 |
| AMD64 / 2 | 187.389499 ms | 184.9022405 ms | 0.986727 |

All four comparisons qualify and meet their frozen limits. The source repair
takes 0.36–0.37% less time on ARM64 and 1.08–1.33% less on AMD64. Native ordinary
assembly contains no integer division in the physical-free implementation.
This establishes benefit for the source change; it does not separate instruction
latency from code-placement effects or attribute the entire historical 3.16%
slowdown to one instruction. The original failure remains retained.

## Storage, compiler and representation costs

All 80 observed cases and four deliberate missing-free/extra-lookup controls
reconstruct. Eligible last-owner lookup savings remain exact at O1/O2 on both
hosts. For 4096 delivered/cancelled/expired/error messages, the candidate saves
16,388 / 15,364 / 12,290 / 12,294 logical lookups. HTTP saves 63 per additional
request. The reciprocal repair changes arithmetic inside physical release;
it does not change these logical helper-entry counts.

Service ownership operations, allocation requests/bytes and managed live/peak
bytes match the reference. The 4096-delivery case makes 73,750 requests totaling
2,425,128 bytes, peaks at 1,016,280 managed bytes, and returns to its initial
320 live bytes. HTTP's additional-request allocation slope remains 341 requests
and 8,925 requested bytes per request, with terminal live storage at baseline.
Ordinary process RSS remains diagnostic and does not replace the four historical
memory misses or the failed fine charged-memory qualification.

All sixteen compiler time/RSS comparisons qualify and pass the 5% limit.
C-emission time ratios range from 0.9963 to 1.0042, and peak RSS ratios from
0.9995 to 1.0019. They use two sessions, the four-way copy design, two warmups,
sixteen rounds and the frozen 5% compiler-copy bound. C compilation is recorded
separately and is not included in those C-emission time ratios.

| Native text bytes | Reference | Repaired candidate | Difference |
|---|---:|---:|---:|
| ARM64 service | 92,867 | 92,851 | −16 |
| AMD64 service | 99,852 | 99,836 | −16 |
| ARM64 HTTP | 1,375,194 | 1,379,058 | +3,864 (0.28%) |
| AMD64 HTTP | 1,486,923 | 1,486,643 | −280 |

All text sizes remain within the larger of 1% or 256 bytes. Generated destructor
frames are unchanged and no emitted frame requires an unresolved alias mapping.

## Correctness and retained reconstruction

[Focused run 46305503147](https://github.com/e6qu/fun-with-pipes/actions/runs/46305503147),
job `141479798424`, passes raw-interpreter/native comparisons, expanded O1/O2
native probes, real WASI storage/count checks and all twelve physical-release
fault-control suite tests at the measured source. Its complete log contains
no compiler warnings or failing tests. Documentation `46305488178` also passes,
including reconstruction of the original failed experiment with the extended
reader. Platform delivery remains subject to the final PR head's complete gates.

The first repair export, `46308209108`, verified both native and filtered records
but stopped at 100,754,035 AMD64 text bytes against the unchanged 100,663,296-byte
bound. The corrected exporter shares exact C prefixes/suffixes with one retained
source, storing differing bytes only when that saves space. Original source
paths still resolve to their original SHA-256. Responses remain losslessly
deduplicated. No acceptance or resource limit changed; no timing was repeated.

[Export 46312140114](https://github.com/e6qu/fun-with-pipes/actions/runs/46312140114),
job `141500709235`, passes at `c24620b7`, tag
`roadmap/proved-free-export-macos-2026-11-29`. Earlier retries `46309249163` and
`46310874636` were cancelled while queued without starting; all attempts remain
visible. The successful export runs on macOS solely to hash and reconstruct the
saved Linux bytes. It does not execute Linux binaries or claim platform coverage.

[reports.zip](reports.zip) is 22,564,443 bytes. Its retained text totals
90,408,516 ARM64 bytes and 98,515,586 AMD64 bytes, each below the unchanged
96 MiB limit. The combined text remains below 192 MiB and the compressed archive
below 32 MiB. Original artifact digests, manifests, source bytes, commands,
samples, response bodies and native identity receipts remain reconstructible.
[summary.json](summary.json) exactly matches both original native job audits.

The [download receipt](export-artifact.json) records artifact `15330312980`,
21,098,628 bytes, SHA-256
`7861e43938d161ce4a528f90ef33d4824cf2f8ee2ba6c847f9b824635c186ecb`.
Guarded download, exact size/SHA-256 and outer ZIP CRC checks pass locally
(0.18 s CPU, 6.60 s elapsed). Full reconstruction runs on GitHub:

```sh
python3 scripts/read-proved-last-owner-free.py \
  --input docs/measurements/proved-last-owner-repaired-2026-11-29 \
  --source 0f021149c821e3294c2ffac65a511656c1897920
```

The reader reconstructs the original observations and their qualification; it
runs no benchmark and does not treat native identity receipts as local execution.
