# Remaining final-owner checks after #284

Both native hosts pass all thirty cases and four fault/count controls in
[run 46389243824](https://github.com/e6qu/fun-with-pipes/actions/runs/46389243824).
The compiler/runtime/library match merged #284. Pure structural cleanup accounts
for only 0.61–0.97% of service lookup entries. Including cleanup of weak-channel
metadata raises the selected service share to 2.42–3.15%; HTTP's share is
2.74–2.75%. These are logical observed operations, not elapsed-time savings.
The [frozen extension](../child-cleanup-last-owner.md#selected-extension-and-frozen-acceptance)
must still demonstrate ordinary runtime benefit and preserved ownership.

## Source and native checks

Collector `4f59b1227b9078e3a8edba2faddb20b50145b840`, tag
`roadmap/count-lookups-child-cleanup-2026-11-30`, uses compiler/runtime baseline
`5d29fd7b78df4dbe4d3783a823ea5d17f555968a`. The inherited source-equality check
named nonexistent `std/`; it is corrected to `lib/`. A separate guarded
`git diff --exit-code` verifies that the frozen collector's actual `src`,
`runtime`, `lib`, Cargo/build inputs and both application inputs equal the
baseline (0.00 s CPU, 0.01 s elapsed). No collection was repeated.

| Host | Hardware and kernel | Native job |
|---|---|---|
| ARM64 Ubuntu 24.04 | Four Neoverse-N2 CPUs, Linux 7.0.0-1020-azure | `141747276351` |
| AMD64 Ubuntu 24.04 | Four Intel Xeon 6975P-C CPUs, Linux 7.0.0-1018-aws | `141747275913` |

Rust 1.99.1 builds the unchanged compiler at O1 with debug/overflow assertions.
GCC 13.3.0 uses GNU11, explicit `armv8-a`/`x86-64`, no LTO, and disabled floating
contraction. Ordinary O2 programs have no observer or diagnostic caller; observed
O1/O2 programs retain ownership and physical-live checks. Service inputs contain
64/4096 messages with 16-integer payloads, delivered/cancelled/expired/error,
one batch. HTTP validates every response in 64/256 sequential requests over one
persistent connection, followed by graceful shutdown. Observer controls execute
one extra lookup, exactly six known lookups, an omitted event and omitted release.

## Executed work and proof boundary

A closed structural destructor calls only other ordinary generated destructors,
transitively. The separate weak-metadata classification additionally checks the
exact emitted weak wrapper and runtime helper: it releases a metadata reference
and possibly its storage, without reading, upgrading or destroying its target.
Closures and strong resources remain excluded. A recursive type is allowed only
when every reachable cleanup edge stays within this set.

The following O2 counts agree across both hosts and with O1. Equality of these
HTTP counts is an observation, not a general scheduling guarantee.

| Input | All lookups | Pure structural rechecks | With weak metadata |
|---|---:|---:|---:|
| Service 64 delivered | 13,257 | 129 | 321 |
| Service 64 cancelled | 12,489 | 113 | 305 |
| Service 64 expired | 10,426 | 64 | 256 |
| Service 64 error | 7,332 | 67 | 228 |
| Service 4096 delivered | 843,849 | 8,193 | 20,481 |
| Service 4096 cancelled | 794,697 | 7,169 | 19,457 |
| Service 4096 expired | 663,610 | 4,096 | 16,384 |
| Service 4096 error | 454,884 | 4,099 | 14,340 |
| HTTP 64 requests | 279,913 | 7,683 | 7,683 |
| HTTP 256 requests | 1,116,841 | 30,723 | 30,723 |

Service candidates include state/step records, weak-handle/payload records and
their lists. HTTP candidates include string lists, header pairs, optional parsed
fields and JSON. Callback captures, strong channels and response/connection
records with opaque cleanup remain checked. The two HTTP inputs differ by 23,040
selected rechecks: 120 per additional request.

Ordinary O2 service `fwp_drop3` performs its entry count lookup, weak/array child
cleanup, then reaches `fwp_rc_free_arr`, whose body calls `fwp_rc_slot` again on
both architectures. GCC folds equivalent obj/arr helpers. HTTP `fwp_drop7`
(`List[String]`) drops its string child and calls that checked helper, whose
inlined lookup and byte-count test remain present on both hosts. The full
disassembly and exact source are retained; instrumentation is not the evidence
that these machine checks survive.

## Retention and reconstruction

[Export 46390411444](https://github.com/e6qu/fun-with-pipes/actions/runs/46390411444),
job `141751170490`, reconstructs both original native artifacts, verifies all
bytes and exports bounded text without native binaries. Artifact `15362367824`
is 12,959,824 bytes, SHA-256
`2b2aa39d53bbeb77054719a6cfdadb1c8cc5cf700fdab2ae8010959608dbc7e6`.
The guarded local receipt check verifies size/hash/outer CRC and selected source
and summary hashes (0.30 s CPU, 5.49 s elapsed). Selected assembly inspection
passes under the guard (0.47 s CPU, 0.94 s elapsed; helper inspection 0.46 s CPU,
0.93 s elapsed). Full reconstruction stays on GitHub.

Run `python3 docs/measurements/child-cleanup-census-2026-11-30/read.py` on a GitHub
runner. It checks all retained hashes, native audit receipts, exact observer
sources, ordinary flags, results/counts and both structural classifications.
The additional weak-metadata classification is saved separately from the
original native audit result; it adds no counter or measurement execution.
Eight focused observer controls include recursive opaque-edge rejection and a
changed weak cleanup helper (0.10 s CPU, 0.24 s elapsed).
