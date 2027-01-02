# Project roadmap

Build a language with simple pipes, immutable values, strong types and useful
inference. Compile ahead of time through C. Prefer direct values, moves, borrows
and storage reuse; count necessary sharing. JIT and backward compatibility are
excluded. The [design limits](docs/design-limits.md) define what we do not promise.

Milestones 1–8 reduce ownership and compiler cost. Milestones 9–20 make fwp a
language for numerical, statistical and scientific work, with charts and GPU
execution, while continuing the measured performance work. They follow the
[2026-12-20 expansion survey](docs/expansion-survey.md) and the user's scope
decisions recorded there. Peers for comparison are C, Rust, Swift and Go.

## Where we are

- #288 delivers direct stopping folds for service dispatch with all final gates
  passing. Every 4,096-message service comparison takes 53–78% less time; five
  smaller/HTTP comparisons fail qualification, so
  [combined acceptance stays open](docs/measurements/service-dispatch-2026-12-01/README.md).
- #271 delivers runtime scalar-capture map reuse with all native gates passing.
  Both largest applications use 84–94% less computation; noisy controls leave the
  [combined timing target open](docs/measurements/captured-map-repaired-2026-11-08/README.md).

- Tracing GC removal is verified on Linux, macOS and Windows, each on ARM64/AMD64.
- Known calls, selected records/arrays and scoped workspaces avoid many temporary
  allocations and ownership operations. These are bounded proofs, not a promise
  that every abstraction or every uniquely used value has no runtime cost.
- Types/effects, `let`/`fn`, infix arithmetic, macros, recursion lowering, REPL,
  notebook, debugger and Python inspection tools are implemented. Keep the syntax
  steady unless a concrete program establishes a meaningful limitation.
- PR #269 removed temporary numeric inputs. Its largest local-derivative case is
  56–59% faster than reverse AD, but still takes 4.2–5.7 times handwritten C's time.
  The helper remains experimental; three timing controls remain inconclusive.
  [Results](docs/measurements/computed-numeric-time-2026-11-07/README.md).
- Merged PR #270 shows 26–31% less large-array computation on
  ARM64, but AMD64 timing acceptance remains open. [All original limits and
  memory/compiler costs](docs/measurements/fresh-array-costs-2026-11-08/README.md)
  are retained; the candidate is not a completed milestone.
- [The new phase comparison](docs/measurements/loop-array-peers-2026-11-08/README.md)
  finds no comparable checked-loop computation gap: qualified large-loop cases
  take 18–20% less time than C on ARM64 and roughly the same on AMD64. The largest
  ARM64 local-derivative case still takes 2.47× C and 4.98× Rust. These are
  single-session peer results; most AMD64 array/derivative controls fail.

[The handoff](docs/development-state.md) records exact sources, checks and the
single next action. [Ownership](docs/ownership.md) records contracts;
[history](docs/roadmap-history.md) and [measurements](docs/measurements/README.md)
record delivered work and original observations.

## Milestones

Work through these in order, one substantial PR at a time. Later proofs and
numerical targets must be frozen against their measured starting points before
implementation; do not invent a universal language-overhead target.

| Step | Milestone | Concrete completion evidence |
|---|---|---|
| 1 | Shared loop/array costs and complete documentation refresh | Attribute the checked-loop and array/derivative gaps; deliver a reusable improvement selected from those costs, under the [shared-cost contract](docs/measurements/shared-loop-array-costs.md). Review all tracked docs and 24 tutorials, remove stale directions/repetition, repair navigation, and pass the final production/docs/audit gates in the same PR. |
| 2 | Broader ownership and representation coverage | Extend a common lifetime or representation proof to at least two distinct application patterns exposed by milestone 1. Cover local/escaping closures, records and shared inputs as appropriate. Preserve trap/cancellation cleanup and count necessary sharing; report time, allocations, live memory and compiler scaling. |
| 3 | Structured autodiff usable beyond one objective | Compare ordinary reverse AD, local forward AD and existing tensor operations on a neighboring-pair objective, independent per-element loss, and a dense coupled objective. Specify supported operations and effects. Add a public structured operation only with correctness, lifetime and measured-benefit evidence; preserve general `grad`, nested differentiation and F128 precision. |
| 4 | Complete ownership and peer comparisons | Complete the [buffer, returned-function, weak-registration and parser comparisons](docs/measurements/ownership-peers.md). Separate construction/work/release, ordinary runtime from instrumented counts, managed/native storage from RSS, and actual algorithm differences. Measure ARC operations only with a verified observer; otherwise mark them unmeasured. |
| 5 | Language/tooling usability and compiler cost | Follow the [application and measurement plan](docs/measurements/application-tooling.md). Exercise a numerical application, a CLI/data-processing program and a callback-based service through the documented tools. Fix demonstrated inference/diagnostic/workflow gaps. Measure parsing, typing/specialization, ownership, C emission and C compilation separately on growing inputs; keep errors useful and analysis bounded. Complete the [sustained-load measurements](docs/benchmarks.md#sustained-service-load). Add syntax only for a demonstrated need. |
| 6 | Reduce repeated compiler type-copy work | Borrow inputs while finding unresolved variables and substituting resolved types, under the [frozen contract](docs/measurements/compiler-type-walks.md). Preserve inference, diagnostics, effects and exact C; verify copy reductions on four applications and compiler growth. Require qualified ordinary-build timing and memory results, then all final delivery gates. |
| 7 | Reduce measured queued-service costs | Deliver [nested resource-owner borrowing](docs/measurements/nested-resource-owners.md), selected from verified CPU attribution, under its frozen correctness and measurement contract. Preserve delivery/cancellation/expiration/error results, verify whole-service time and working memory on both architectures, check the same mechanism in HTTP, and pass all final delivery gates. |
| 8 | Remove remaining unnecessary resource-lifetime holds | Follow the [field-cost investigation](docs/measurements/resource-field-costs.md): identify exact original holders, count executed extra holds in the service and HTTP, freeze a worthwhile improvement, prove lifetime boundaries and measure ordinary time/memory/compiler cost. Deliver the coherent change with all final gates. |
| 9 | Science foundations | Add pseudorandom number generators (PRNGs) as values with explicit seeds and independent streams; ranges, shuffling and sampling; continuous and discrete distributions with density, cumulative, quantile and sampling functions; special functions; descriptive statistics with stable summation. Freeze accuracy limits against high-precision references, and statistical checks with fixed seeds, before implementation. Require identical interpreter/native streams on every native platform and WebAssembly. Compare sampling and summary time and memory with C, Rust, Swift and Go, adding the first Go peers. Measure the compile cost the new modules add to programs that do not import them. Deliver a Monte Carlo tutorial. |
| 10 | Linear algebra and transforms | With fwp's own kernels, add symmetric and general eigenvalues, SVD, least squares, pivoted factorizations and rank/condition estimates; FFT for arbitrary lengths; sparse matrices with iterative solvers. Cover F32 and F64 and state F128 coverage per routine. Freeze residual and orthogonality limits on standard test matrices. State which routines differentiate. Report cache, SIMD and `CpuParallel` scaling; compare with handwritten peers and cite one established library as a reference, not a parity promise. |
| 11 | Numerical methods | Add interpolation and splines, quadrature, adaptive and stiff ODE solvers, root finding, and optimizers that use autodiff (quasi-Newton, nonlinear least squares, derivative-free). Tolerances and iteration limits are explicit parameters; results carry error estimates and stop reasons. Verify on problems with known solutions, compare with peers, and deliver orbit-integration and curve-fitting tutorials. |
| 12 | Runtime ownership cost | First extend benchmark coverage: Go peers for existing programs, an allocation-heavy tree, string building, JSON and isolated startup. Then select one structural change from the count-lookup evidence and freeze a whole-program target: candidates are count storage reached without a metadata walk, omitted work for values proved uncounted, and cheaper cleanup registration. Preserve failure/cancellation, exact owner and physical-free checks. Verify on the service, HTTP, parser and word-frequency programs on both architectures. |
| 13 | Core collections, text and exact numbers | Add hash maps and sets, a deque and a priority queue; give arrays, maps, sets, bytes and iterators the operations lists already have. Add string views and builders, regular expressions, Unicode case mapping and normalization, and format specifiers checked at compile time. Add public base64/hex, SHA-2, HMAC and a secure random source; calendar dates and time zones; big integers, decimals and rationals. State and measure each operation's complexity; record primitive ownership contracts; remeasure the word-frequency and parser gaps. |
| 14 | Multi-core execution | Run user computation on several cores with results independent of worker count: parallel collection operations and task-level parallelism. Define how values cross threads without tracing or unproved sharing, keeping counts non-atomic where ownership is proved thread-local. Preserve cancellation and failure cleanup. Report scaling from one core to all cores against Go, Rust, Swift and C, and reproduce a seeded Monte Carlo result across worker counts. |
| 15 | Bayesian models and inference | Express models as log densities over milestone 9 distributions with autodiff. Add conjugate updates, Markov chain Monte Carlo (random-walk and Hamiltonian with adaptation), variational approximation, Kalman and particle filters, and convergence diagnostics. Verify posterior recovery on models with analytic posteriors and published reference results under fixed seeds. Compare time and memory with handwritten peers; deliver a tutorial. |
| 16 | Search, embeddings and statistical learning | Add a satisfiability (SAT) solver, module `sat`, with conflict-driven clause learning: it gives a solution that is checked against every clause, a proof of unsatisfiability that a separate checker verifies, or says that an explicit limit was reached. Read and write the DIMACS format. Add Monte Carlo tree search over a user-supplied state type with parallel rollouts; dense embedding storage, similarity kernels, and exact and approximate nearest-neighbor indexes with measured recall; principal components, clustering, and linear and generalized regression. Verify against reference results, compare with peers, and deliver a Sudoku tutorial with the SAT solver, a game-search and a similarity-search example. |
| 17 | Astronomy and finance kits | Astronomy: time scales and Julian dates, coordinate transformations, orbital elements and propagation. Finance: day-count conventions and business calendars, cash flows and curve construction, closed-form and Monte Carlo option pricing, and risk measures, using decimals where money requires exactness. Verify against published reference values. State precision and uncovered cases explicitly. |
| 18 | Charts and graphics | Describe charts as immutable data: marks, scales, axes and layout. Render deterministic SVG and PNG on every native target and canvas in the browser; display charts in the notebook and playground. Test with golden images. Measure rendering time and memory on large series. Chart the results of milestones 9–17 in their tutorials. |
| 19 | WebGL/WebGPU rendering and GPU compute | In the browser target, render interactive 2D and 3D scenes through WebGPU and WebGL as explicitly selected peers. Give tensor kernels an explicit GPU device with no silent CPU substitution. Produce shader source at compile time; JIT stays excluded. Freeze tolerances against CPU results before implementation, since GPU arithmetic cannot keep the CPU's rounding and reduction order. Prove ownership and failure cleanup for GPU resources. Compare with the CPU kernels and a handwritten JavaScript/WGSL peer; name the browsers actually tested. |
| 20 | Language and tooling from demonstrated needs | From the survey's [candidate list](docs/expansion-survey.md#language-and-tooling-limits), deliver the changes that programs in milestones 9–19 demonstrate. Expected first: library checking separate from user code, packages with optional modules, string interpolation, diagnostics with codes and secondary locations, test and benchmark helpers, and an editor grammar. Each addition needs a failing or awkward program first, unchanged pipe semantics, and measured edit-run time. |

Each milestone preserves earlier behavior and coverage. A smaller executable or
fewer requested operations is evidence, but does not by itself finish a runtime
performance milestone. Working-memory gains and runtime tradeoffs must be explicit.

Rules for the library milestones:

- **Contract first.** Freeze each milestone's scope, accuracy limits, peers and
  measurements in a protocol document before implementation, as for step 8.
- **Same language rules.** New functions are curried and data-last, track their
  effects, take tolerances, seeds and devices as explicit parameters, and agree
  between interpreter and native execution.
- **Measured against four peers.** Report time and working memory against C,
  Rust, Swift and Go for equivalent work, and name any difference in algorithm.
- **No cost for non-users.** If a new module slows compilation or enlarges
  programs that do not import it, fix that in the same PR or bring forward the
  library separation from milestone 20.
- **Order follows dependencies.** A later milestone may move earlier only by an
  explicit decision recorded in the handoff.

## Current work: core collections, text and exact numbers (milestone 13)

First part: hash maps and sets, written in fwp on ordinary arrays, under their
[frozen contract](docs/measurements/hash-maps.md). `map` and `set` stay for sorted keys.
Counting 100,000 keys takes [0.01–0.45 times as long as with `map`](docs/measurements/hash-maps-2027-01-01/README.md);
one limit is missed in one session, 0.69 against 0.60. Delivered in #304.

Second part: a deque and a priority queue, under their own
[frozen contract](docs/measurements/queues.md). Steps request no memory, and take
[0.003–0.01 times as long](docs/measurements/queues-2027-01-02/README.md) as with a list
or a sorted `set` of 1,000 numbers. Delivered in #305.

Third part, in progress: list operations on arrays, maps, sets and bytes without building a
list, and the missing iterator operations, under their
[frozen contract](docs/measurements/collection-operations.md).

**Delivered in #303: runtime ownership cost (milestone 12).** Reference counts at a fixed
place and a smaller temporary tree for JSON, under their own
[contract](docs/measurements/runtime-ownership.md). Most programs take
[3–31% less time](docs/measurements/runtime-ownership-2027-01-01/README.md). One limit is
missed: a large parser on AMD64 takes 0.90–0.91 times as long, and the limit is 0.87.
Numbers that carry derivatives are still stored separately when an unknown function
receives them; this causes two missed storage limits of milestone 11.

**Delivered in #299–302: numerical methods (milestone 11).** Interpolation, integrals,
root finding, optimizers and solvers for differential equations, under their own
[contract](docs/measurements/numerical-methods.md), with [a comparison with other
languages](docs/measurements/numerical-peers-2027-01-01/README.md): 2.4–20 times C's time.

**Delivered in #295–298: linear algebra and transforms (milestone 10).** Factorizations,
eigenvalues, singular values, Fourier transforms and sparse matrices, written once in
fwp, under their own [contract](docs/measurements/linear-algebra.md). The separate Rust
and C copies are deleted, by decision, although small matrices miss the time limit.
Sparse products take 2.3–4.4 times as long as C; the cause is open.

**Delivered in #291–294: science foundations (milestone 9).** PRNGs, special
functions, distributions and statistics, under their own
[contract](docs/measurements/science-foundations.md).

**Delivered in #290: zero-cost foundations.** Vector and matrix functions use
`array.zip-with` without lists; `maximum` and `minimum` take one pass; every seed
starts its own stream; duplicate array and base64 code is gone; native programs
can use random numbers. No timing was measured.

**Delivered in #288: [direct stopping traversal for service dispatch](docs/measurements/service-dispatch.md).**
The user selected one substantial project with a 25% whole-service time target.
Generated code showed repeated structural state and callback construction around
early-stopping list traversal.
The [measured direct traversal](docs/measurements/service-dispatch-2026-12-01/README.md)
passes every large-service benefit comparison with 53–78% less total time.
Five smaller/HTTP comparisons remain noisy; combined performance acceptance is
open, with all original failures preserved. Corrected WASI/browser checks, the
evidence export and [all final gates pass](docs/development-receipts-2026-12-01.md#pr-288-delivery).
Do not turn those inconclusive comparisons into another sequence of
micro-optimization investigations.

#270–272 deliver fresh-array stores, captured-map ownership and known callbacks;
original noisy or unmet milestone 1–3 timing acceptance remains open. #273 and
#274 complete the ownership comparisons and application/tool/compiler-load work.
#275 removes 29–32% of compiler type copies: complete applications compile 8–14%
faster, with essentially unchanged peak memory. Four noisy growth comparisons
remain open. [Delivery history](docs/roadmap-history.md) links their final gates.

#276 delivers nested resource-owner borrowing with [all final gates passing](docs/measurements/nested-resource-final-gates-2026-11-10/README.md).
Qualified whole-service cases take 16–21% less time; large-case cleanup
registrations fall 29.7–36.9% and actual count updates 4.85–5.34%, with unchanged
managed heap use. [The original results](docs/measurements/nested-resource-time-2026-11-10/README.md)
retain one noisy runtime comparison, one noisy compiler comparison and four ARM64
RSS misses. The separate memory diagnostic does not explain or replace those misses.
All 34 HTTP load trials pass; they are capacity evidence, not an HTTP speedup.

**Delivered in #279: preserve enclosing resource protection through constructed values.**
The [investigation](docs/measurements/resource-field-costs.md) first matches exact
compiler contexts to unchanged generated C, then counts executed holds in the
queued service and HTTP endpoint. [Both native static censuses pass](docs/measurements/resource-field-census-2026-11-10/README.md),
identifying five service slots and twenty HTTP slots. [Executed service counts](docs/measurements/resource-field-holds-2026-11-10/README.md)
attribute only 1.35–1.70% of successful retains to those plain fields. The new
[native HTTP/callable/frame attribution](docs/measurements/resource-field-costs.md#selected-extension-carry-enclosing-lifetime-protection-through-values)
passes on both architectures: whole original frames account for 21.6% of service
and 24.3% of HTTP cleanup registrations, while plain HTTP fields contribute only
0.09% of successful retains. A field-only optimization remains rejected.
The selected extension carries surviving owner provenance through new records,
known partial captures and returned aliases. Its correctness, count, ordinary
timing, memory and compiler-cost targets were frozen before implementation.
The [measured extension](docs/measurements/resource-value-costs-2026-11-27/README.md)
passes all 32 service timing comparisons (5–16% less large-case time), all 64
repaired compiler-cost comparisons and focused lifetime/count/HTTP checks.
Four original process-RSS limits miss 5%; page walks do not explain those misses
or replace their acceptance. All final delivery gates pass; keep step 8 open.
Original disposal timing and ordinary argument ownership remain intact.

**Delivered in #280: [same-process executable RSS accounting](docs/measurements/executable-rss-accounting.md).**
Compare GNU time's own child with its fork/exec/exit counters and mappings,
with native transient/exec/failure controls and ordinary untraced executions.
Preserve the original four misses; this diagnostic is not a timing rerun or
a replacement memory acceptance result.
The [completed diagnostic](docs/measurements/executable-rss-2026-11-28/README.md)
reconstructs 512 service executions: GNU time is below actual terminal residency
in 254/256 traced processes, and ordinary identical copies differ by over 5% in
42/128 pairs. All final production, documentation and complete-log gates pass.

**Delivered in #281: [qualify prospective charged-memory peaks](docs/measurements/charged-memory-protocol.md).**
Test isolated cgroup lifecycle accounting, known increments and identical copies
on both native Linux architectures. Keep charged peaks distinct from RSS and
managed storage. The fixed fine/coarse resolution and service-copy controls
determine which future budgets this metric supports; do not change historical
acceptance or repeat completed runs to obtain qualification.
The [completed experiment](docs/measurements/charged-memory-2026-11-28/README.md)
reconstructs all 416 corrected executions: both hosts pass coarse and fail fine
calibration, and none of the sixteen service host/cases qualifies for a fine gate.
The 175 initial executions retain their release-counter failures and fine misses.
All final production, documentation and complete-log gates pass. Do not continue
changing the memory observer to force a fine-memory qualification.

**Current evidence: [executed-cost attribution after #276/#279](docs/measurements/service-cpu-current-2026-11-29/README.md).**
All 64 correctness cases and 32 profiles reconstruct on native Linux ARM64/AMD64.
Count lookup accounts for 16.5–18.6% and 23.7–25.4% of leaf samples respectively.
Unknown work and erased phase boundaries remain explicit. The failed aggregate
export is repaired by streaming original-byte verification; no measurement was
repeated. PR #282 passes all final production, documentation and complete-log
gates and is merged.

**Current diagnosis: [native last-owner lookup census](docs/measurements/reference-count-lookups-2026-11-29/README.md).**
All 60 service/HTTP cases and eight controls reconstruct. Repeated typed checks
are 6.67–8.33% of large-service logical lookups and 5.54% of HTTP lookups;
representative ordinary assembly retains the repeated work on both hosts.
Counts do not predict a speedup. The user merged this census in #283.

**Delivered in #284: [repaired last-owner release](docs/measurements/proved-last-owner-repaired-2026-11-29/README.md).**
The generated destructor omits a repeated count lookup only after proving last
ownership without intervening child calls. Physical small-object release now
uses the allocator's exact stored reciprocal instead of integer division.
All 32 service comparisons and six HTTP comparisons qualify and pass the frozen
limits on both native hosts; two HTTP comparisons remain unresolved. The isolated
repair takes 1.08–1.33% less time than the unrepaired candidate on AMD64 and
0.36–0.37% less on ARM64. Exact count/storage and compiler/text/frame limits pass.
The [first failed comparison](docs/measurements/proved-last-owner-free-2026-11-29/README.md)
remains retained, including its qualified 3.16% regression and fourteen noisy
comparisons. All nine exact-head production jobs, documentation and the complete-log
audit pass; [delivery receipts](docs/development-receipts-2026-11-30.md) verify the merge.
These measurements do not complete earlier memory or peer goals.

The [child-cleanup experiment](docs/measurements/child-cleanup-last-owner.md)
is delivered as retained evidence and expanded cleanup regression coverage in
#285, with [all final gates verified](docs/development-receipts-2026-11-30.md#pr-285-delivery).
The [current native census](docs/measurements/child-cleanup-census-2026-11-30/README.md)
identifies ordinary structural and weak-metadata children whose cleanup preserves
last ownership. Focused native/WASI checks pass, but two ARM64 HTTP frames grow
and no input meets the required cross-host benefit. The unaccepted optimization
is removed and all original results remain recorded.

**Delivered in #286: the [bounded runtime-helper census](docs/measurements/runtime-helper-census-2026-11-30/README.md).**
Both native hosts pass all sixty cases and sixteen controls. Each service case
has one final weak-metadata recheck; HTTP has none. This does not justify a
weak-metadata final-free optimization. Existing parent-destructor counters did
not establish helper-internal event counts. The negative result, ordinary
assembly and source/fault controls are retained.
[All final gates pass](docs/development-receipts-2026-11-30.md#pr-286-delivery).

**Delivered in #287 and #288: [complete direct-caller attribution](docs/measurements/lookup-callers-2026-11-30/README.md).**
The protocol was frozen before implementation. Sixty native cases and eighteen
controls pass; all caller totals reconcile with the global observer. Release and
duplicate calls account for 72.52–75.93% of large-service logical lookups and
75.79% in the 256-request HTTP case. Their no-slot outcomes account for 5.41–7.41%
and 24.55% of all lookups respectively. Ordinary O2 code retains actual slot calls
in the service and inline metadata checks in HTTP. PR #287 is merged with all
nine production jobs, documentation and complete-log/native-artifact audit
passing; #288 delivers the retained evidence. A later proof must distinguish
immediates, static values and storage without count metadata before selecting
safe call-site omissions. No new optimization is selected.
Unchanged timing reruns and relaxed limits are not new work.

The pre-#284 4,096-message full-delivery service takes 13.26–15.73 times C's
time and 4.00–4.78 times Swift's; after #288 it takes 5.82–6.47 times C's and
1.37–1.67 times Swift's. Different representations and synchronization matter;
the entire gap is not an ARC cost. Preserve explicit profile limitations and do
not repeat unchanged timings to obtain qualification. Keep the experimental
local-pair helper and public gradient API unchanged without representative evidence.

## Earlier contracts

The [shared loop/array contract](docs/measurements/shared-loop-array-costs.md) and
[captured-map contract](docs/measurements/captured-array-maps.md) retain original
limits and evidence. Their completed implementation tasks are not an active queue.
[Results](docs/measurements/README.md) distinguish verified delivery from timing
acceptance. Remaining loop-state boxes and payload retains are measured costs,
not a mandate to optimize them before the next representative workload.

## Maintained guarantees and evidence

Keep GC absence, weak expiration/reuse, alias preservation, resource cleanup,
failure/cancellation, arithmetic/rounding order, inference/effects and native
packaging coverage. Restricted self/mutual tail calls do not imply constant stack
for arbitrary recursion. Unique storage can be on the heap; no-count is not no-heap.

[Earlier missed comparisons](docs/measurements/unmet-comparisons.md) preserve their
original outcomes. They do not require repeating old experiments or completing
abandoned hypotheses. The [Intel compiler abort](docs/measurements/compiler-abort.md)
has no established cause; preserve and diagnose any recurrence rather than treating
successful reruns as a repair.
