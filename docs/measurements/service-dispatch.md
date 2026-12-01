# Reduce complete queued-service dispatch work

This work must make the existing service substantially faster, not merely reduce
a counter. The user approved one substantial PR containing implementation,
correctness checks, measurements and the pending lookup evidence. The ordinary
reference is merged #287, `f1e050e84844c8ae344c039a977178ad06e7cce1`.
Freeze this protocol before changing production code. Earlier failed/noisy
comparisons remain unchanged.

## Selected work and reason

The saved service C still implements `fold-until` using a general `loop` whose
state includes the callback, accumulator and remaining list. Every step unpacks
and rebuilds nested state records and applies a curried callback. The current
4,096-message delivery makes 73,750 allocation requests and 507,952 cleanup
registrations. These totals do not attribute every operation to the fold.
The existing CPU profile identifies ownership and cleanup as major costs.

Select direct early-stopping list traversal, with known callbacks compiled as
direct calls. The public `fold-until` type and pipe usage stay unchanged. An
explicit internal primitive may implement traversal, as ordinary `fold` does;
its ownership/effect contract must be included in the primitive inventory.
This removes structural state/partial-application work across the dispatch path.
No benchmark-specific source names, constants or alternative service algorithm
may select the optimization. Unknown callbacks remain supported.

The original callback, input list and seed remain alive for their original call
lifetime. Each callback receives its state before the next list element; `Stop`
skips later callbacks but cannot undo eager input evaluation. Preserve state
aliases, first failure, effect order, weak expiration and callback captures.
Transient state and returned Step payloads need exact ownership on normal exit,
early stop, trap, handled error and task cancellation. No tracing or permanent
retention may repair a rejected lifetime.

## Correctness and cost evidence

Compare the original library definition with the direct implementation using raw
and optimized interpretation and native O1/O2. Cover empty/singleton/long lists,
first/middle/final Stop, exhaustion, scalar and resource-bearing state, shared
Step boxes, returned aliases, captured and unknown callbacks, eager argument
failure, overflow, effects and callbacks that suspend or fail. Include deliberate
missing-release controls and repeated calls returning to the same live baseline.
Preserve the existing native/WASI ownership and reuse coverage.

Use the unchanged service fixture at 64 and 4,096 messages, with 16-integer
payloads, for delivery, cancellation, expiration and handled error. Independently
check all result fields against the existing arithmetic oracle and the peers.
Separate instrumented counts from ordinary timed executables. Record allocation
requests/bytes, managed peak/final bytes, cleanup operations, generated C, native
assembly, code size and compiler stack reports. Establish which structural work
disappeared; fewer operations alone do not accept the implementation.

## Frozen performance acceptance

- Require at least **25% less complete service time in every 4,096-message mode**,
  in two sessions on each native Linux architecture. Small cases may take at
  most 2% more time. Use the existing balanced four-way reference/candidate/copy
  schedule, two warmups, sixteen rounds, reference-only 50 ms pilots, minimum
  5 ms observations and 2% identical-copy qualification. Include construction,
  dispatch, draining and cleanup; exclude process launch and output verification.
- Compile both sources with the same Rust build settings and native GCC 13.3 O2,
  GNU11, explicit `armv8-a`/`x86-64`, no LTO and no floating contraction. Record
  hardware, toolchains, exact commands and affinity. Include contemporary C,
  Rust and Swift service comparisons with their different data structures and
  synchronization clearly identified; do not infer peer parity from fwp gains.
- Managed peak must not increase; completed calls must return to the reference
  live baseline with raw buffers and resources accounted for. Ordinary process
  peak RSS has a separate 5% non-regression limit, measured as in the existing
  service protocol. Preserve failures and measurement limitations; do not replace
  RSS with allocation counts or relax thresholds after seeing results.
- Exercise the maintained HTTP application with ownership, failure/cancellation,
  slow-client and shutdown checks. Compare ordinary 64/256-request sessions under
  the existing four-way protocol: at most 2% more request-loop time. Claim an HTTP
  gain only if actually measured. Record code/stack size and process memory.
- Compare compiler emit-C time and peak RSS on the four maintained applications
  and twelve growth inputs: at most 5% increase, with the existing copy controls.
  Record C compilation separately; bound any new specialization by the existing
  worker budgets. Run all nine production gates, documentation and complete-log/
  native-artifact audit for the exact final commit before the authorized merge.

## Stop and delivery

Inspect existing evidence first. If it does not support a whole-path improvement,
or the candidate fails this benefit target, record that decision and stop this
candidate instead of lowering the target or spawning another census sequence.
Fix correctness failures; do not ship a failing optimization. Changed code may
be measured again with its own identity and all original results preserved.
The implementation, saved results, readable explanation and remaining acceptance
belong in one normal PR. Publish the previously verified lookup evidence in that
same PR; do not create a separate evidence PR.
