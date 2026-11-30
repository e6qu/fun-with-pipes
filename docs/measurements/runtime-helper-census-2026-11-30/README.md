# Weak-metadata final checks are not a useful optimization target

The service destroys its shared weak-channel metadata once per complete run;
the HTTP workload never calls this helper. Replacing its final checked free
would therefore remove one logical lookup per service case and none per HTTP
case. This bounded result does not justify changing the runtime.

Both native Linux hosts pass all thirty cases and eight controls in
[run 46459949620](https://github.com/e6qu/fun-with-pipes/actions/runs/46459949620):
ARM64 job `141993119895` and AMD64 job `141993120487`. The collector is
`a6df5fe129888dfd387c4297a4e7437ace0d6b21`, retained by tag
`roadmap/count-lookups-runtime-helper-2026-11-30`. Compiler, runtime, library and
application source match merged #285, `cf9863c4710057011672f448417a7406c5112614`.
The [observation protocol](../runtime-helper-lookups.md) was frozen at `b4ed7d0d`
before implementing the collector. No production optimization or timing run is
part of this experiment.

## What the counts mean

A weak handle owns a reference to metadata, which records whether its channel
still exists. The channel owns another metadata reference. Each helper call
consumes one reference; only the last call frees metadata. The observer separately
counts entry checks, final checked frees and confirmed physical releases. It
does not acquire or retain the target channel. The existing global slot counter
independently confirms one lookup at entry and one at each final checked free.

All service counts agree between O1/O2 and ARM64/AMD64. Each row below has exactly
one final recheck and physical release, after the target has expired.

| Population | Outcome | Helper calls / entry lookups | All logical lookups | Final recheck share |
|---|---|---:|---:|---:|
| 64 | Delivery | 193 | 13,257 | 0.007543% |
| 64 | Cancellation | 193 | 12,489 | 0.008007% |
| 64 | Expiration | 193 | 10,426 | 0.009591% |
| 64 | Error | 131 | 7,332 | 0.013639% |
| 4,096 | Delivery | 12,289 | 843,849 | 0.000119% |
| 4,096 | Cancellation | 12,289 | 794,697 | 0.000126% |
| 4,096 | Expiration | 12,289 | 663,610 | 0.000151% |
| 4,096 | Error | 8,195 | 454,884 | 0.000220% |

For example, delivery of 4,096 items makes 12,289 helper calls but only the final
call frees metadata. Removing the final check would save one of 843,849 logical
lookups, approximately 0.000119%. The shared-handle entry checks and decrements
are separate work; this census does not prove that their ownership can be omitted.

HTTP executes zero helper calls for both 64 and 256 validated requests, across
both levels and hosts. Its total logical lookups are respectively 279,913 and
1,116,841 in this run. These zero observations are explicit checked results,
not skipped tests. Generated-parent rechecks remain separate and do not imply
that weak metadata itself was released at the same frequency.

## Controls and retained evidence

The eight controls per host preserve the earlier exact-count, extra-lookup,
missing-event and missing-release checks. New helper controls use real live and
expired channels, 300 additional shared owners to exercise wide counts, null
input and repeated allocation/release. They require 2,417 calls, eight final
rechecks, eight physical frees, zero live targets at final release and restoration
of managed live storage. Application counters and peak storage reset afterward;
the known control reproduces the unperturbed service observations exactly.

Three broken helper variants add a real lookup, omit an observer event or omit
physical release. Each exits with status 82 before running the application.
Every native archive reconstructs exact generated source, command arguments,
outputs, ownership/storage observations, native executable identity and results.
Ordinary builds contain no observer counters or diagnostic storage checks.

The established read-only exporter verifies original archive hashes, native
records and the filtered text view on a GitHub runner. Bounded local retention
checks the exported artifact identity and selects ordinary-assembly excerpts;
full reconstruction stays on GitHub. The permanent `read.py` reconstructs the
saved reports on GitHub; no native workload
is rerun during documentation validation. `reports.zip` retains ordinary C and
assembly, all observed sources and raw records. Compressed metadata preserves
the original run, jobs and artifact identities, and compressed logs retain both
native jobs. `assembly-review.txt` is reconstructed from ordinary assembly.

Final production, documentation and complete-log gates remain required for
delivery. Earlier timing and RSS misses, and the rejected structural cleanup
extension, remain unchanged. This result rules out a weak-metadata final-free
optimization for these workloads; it establishes no elapsed-time benefit.
