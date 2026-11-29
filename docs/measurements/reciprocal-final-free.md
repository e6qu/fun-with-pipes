# Repair small-object slot calculation during physical release

Freeze this extension before changing production code. The failed candidate is
`5e6b78c7f9878ff453ffdba389e70ca8e2cb9fca`; its
[retained comparison](proved-last-owner-free-2026-11-29/README.md) remains failed.
The original reference is still `b564657c2e1491dc7816099fd8b4e3f2203f09b8`.
All [last-owner acceptance limits](proved-last-owner-free.md) remain unchanged.

The saved ordinary AMD64 service binary executes `div %rcx` at `0x65c0` in
`fwp_mem_free` to locate a small allocation's count slot. This executes after
the generated last-owner guard, which already uses a multiply/shift for the
same slot. The first candidate removed a redundant count check but left this
division in every physical release. Its slower elapsed time is real under the
frozen controls; current evidence does not attribute that whole difference to
division or code placement.

Replace only the small-object free's index division with the allocator's
existing reciprocal multiplication. For slot size `s`, metadata stores
`r = ceil(2^32 / s)`. The byte offset `x` within a 64 KiB chunk satisfies
`0 <= x < 65536`; supported slot sizes are 16 through 16384. Thus
`floor(x * r / 2^32) = floor(x / s)`: the reciprocal error is less than
`65536 / 2^32 = 1/65536`, smaller than the minimum nonzero distance `1/s`
from a quotient to the next integer. Exact multiples also remain below the
next integer. Use a 64-bit product; no metadata/layout/allocation-policy or
ownership-proof change is required. Big allocations retain their existing path.

Correctness must exhaust every byte offset for all forty actual size classes,
including trailing bytes, and compare against integer division. Native probes
must release and reuse every slot across each class, preserving neighboring
counts, wide-count cleanup, live-byte accounting and uncounted reuse. A changed
reciprocal in actual heap metadata must make the probe fail. Test O1/O2 with
production compilers, plus the existing WASI and complete native memory gates.

Freeze the repaired collector source before running either host. Compare the
changed candidate against the original reference with the same service/HTTP,
two-session four-way timing, ownership/storage, compiler, text and stack limits.
Retain the first candidate's original qualified failure and all unresolved cases.
The reader must select the exact original or reciprocal source transformation
explicitly; old evidence must continue to reconstruct unchanged.

Also build the unrepaired candidate from its exact expected C as a counterfactual.
Compare it against the repaired candidate for 64 expired messages and 4,096
batches, the original failing input, in two sessions with two warmups and sixteen
rotated four-way rounds. Copies must qualify under the existing 2% rule. On
AMD64 require at least 1% less median service time in both qualified sessions;
on ARM64 require qualified non-regression within 2%. Record every sample, output,
binary/source hash and command. This measures the effect of the changed release
arithmetic, not a rerun intended to erase the failed candidate's acceptance.
Verify ordinary assembly removes the slot division on both architectures.

Do not accept an unchanged timing rerun, a relaxed limit, a noisy comparison as
a pass, or a smaller lookup count as proof of speed. If this repair does not
meet its limits, preserve its result and investigate the remaining cost before
choosing another change. Final delivery still needs nine exact-head production
jobs, documentation and complete-log audit.
