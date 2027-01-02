# Compiler architecture

This guide maps implementation responsibilities and the rules an optimization
must preserve. Learn syntax through the [tutorials](tutorials/README.md).
[Compiler stages and parser theory](compiler-pipeline.md) explain parsing,
desugaring, macro expansion and lowering. [Ownership](ownership.md) owns memory
contracts; [numerics](numerics.md) owns derivative and numerical semantics.
Performance claims need [measurements](benchmarks.md), not an implementation label.
The [accepted memory direction](gc-removal-design.md) guides upcoming ownership
changes; the pipeline below describes current implementation responsibilities.

## Pipeline

| Responsibility | Source | Main invariant |
|---|---|---|
| Tokens, layout and syntax trees | `src/lexer.rs`, `src/parser.rs` | Fixed grammar and precedence; no type-driven parsing |
| Macro expansion | `src/macros.rs`, `src/syntax.rs` | Check and run macro implementations before checking their expanded program |
| Types, traits and effects | `src/env.rs`, `src/types.rs`, `src/infer.rs`, `src/solve.rs` | Preserve constraints and effect-handler relationships |
| Specialization and typed IR | `src/mono.rs`, `src/ir.rs` | Resolve concrete generic uses and evaluate allowed `comptime` expressions |
| Original resource lifetimes | `src/resource.rs` | Preserve disposal timing before transformations change call structure |
| Simplification and fusion | `src/opt.rs`, `src/fuse.rs` | Preserve values, effects, termination and first failure |
| Tail-frame reuse | `src/tailrec.rs` | Next arguments survive old-frame cleanup |
| Lifetime admission | `src/arc.rs`, `src/arc_scope.rs` | Prove supported scope/capture lifetimes; reject unknown retention |
| Ownership operations | `src/ownership.rs`, `src/rc.rs`, `src/rc/borrows.rs` | Borrow/consume/retain/result contracts agree |
| Representation and C emission | `src/escape.rs`, `src/cgen.rs`, `src/cgen_wide.rs` | Layout, aliasing and child ownership remain valid |
| Execution | `src/interp.rs`, `runtime/` | Interpreter and native language behavior agree |

The stage guide describes actual ordering; this table groups responsibilities.
Both ordinary interpretation and native compilation normally optimize. Compare
an optimization against `FWP_NO_OPT=1 fwp run --interp program.fwp` or the original
typed IR, not only against another optimized backend. Check stdout, stderr,
exit status and effect/trap order.

## Syntax

Each function takes one argument and may return another function. `f x y` is
`(f x) y`; `(A, B) -> C` takes a tuple, while `A -> B -> C` takes successive
arguments. `curry` and `uncurry` convert explicitly. Optimizing the native calling
convention does not change this source model.

`x | f` applies a function; `f | g` composes functions. If the left type is still
unknown when the binding is solved, inference selects application. Values do not
implicitly become functions: `const x` constructs one explicitly. Selectors are
functions and tuple positions start at zero. Fixed-precedence infix arithmetic
and prefix calls coexist. See [parser rules](compiler-pipeline.md) and the
[reference](reference.md) for layout, patterns and exact precedence.

Local `let` values are strict and monomorphic. Pattern bindings have identities
separate from their spelling, so shadowing does not confuse captures or uses.
`fn` and named `match` arms lower to functions with explicit capture parameters.
The initializer stays at its original position; optimization must prove any
removal or movement, even when the local name is unused. Local aliases do not
change resource duplication or lifetime rules. See the [local binding contract](reference.md#local-bindings-and-named-functions).

A known curried callback can return another known partial function. Higher-order
specialization exposes both argument stages to the ordinary simplifier; it keeps
the original resource frames and computation order. Direct entries that already
accept the required arguments need no additional specialization. A single-use
local generated array can rejoin its immediate map/fold chain before fusion,
provided every argument crossed has no effects or traps.

The fusion proof decides whether interleaving element work is valid. The eight
[named/tacit cost pairs](functional-costs.md#local-names-candidate-coverage) pass
on Linux ARM64/AMD64 and macOS ARM64; #236 subsequently passed the full
[delivery matrix](roadmap-history.md#local-names-and-allocation-optimizations-pr-236).

A call stage is the group of inputs one internal function accepts before it
executes. A function constructor executes a stage and returns another function.
The compiler may group consecutive `fn` inputs only while no computation or
observable owner release lies between them.

A `let` calculation ends that group. A top-level `let` is a cached value entry, even when it returns
a function; a `match` entry takes one input before evaluating its selected arm.
Applications subtract supplied inputs from the constructor's current stage,
following checked aliases and the selected trait implementation.

Runtime primitives use their declared stage: substituting a function for a generic result does not
add inputs to that stage. For example:

```fwp
offset : I64 -> I64 -> I64
offset = fn x -> let y = 10 / x in fn z -> y + z
```

`offset 2` computes `y = 5` and returns a function that adds five. `offset 0`
must fail before a later input is evaluated. The returned function's type
cannot justify delaying that division. A composed
pipe likewise takes its input before evaluating any returned function's next input.

Known array callbacks use the same bounded function-specialization machinery as
scoped derivatives. A private worker can be copied with its first closed function
argument known (a function with no runtime captures); the array call retains its other arguments in their original
order. Removing that closed function parameter cannot release captured owners:
it has none. Resource-local indices are remapped after removing its anchor.
Unknown or captured function arguments and oversized workers remain unchanged.
Only original workers are visited; copies do not recursively expand the pass.
The [active proof and measurement contract](measurements/structured-autodiff.md#selected-change-known-array-callbacks)
records its original acceptance limits. [PR #272 passes all delivery gates](measurements/structured-callback-delivery-2026-11-09/README.md);
the original noisy timing targets remain open.

The optimizer may combine constructor stages only after proving that construction
merely captures values: no executed calls, possible traps, observable owners or
resource frames. It preserves typed local bindings and changes known callers
together; the source type alone supplies no such proof.

This bounded check runs before constructors are inlined, including cached
function values whose captures are constants.
`simd.splat` repeats one number across a vector's lanes. Small literal F64 splats
can become constant vectors within the existing inlining-size budget; their
signed-zero and NaN bits are copied unchanged.

Other computed captures retain their original evaluation point. Unknown
applications remain successive calls; combining them could run a later argument
before a first-stage failure. REPL results use cached
value entries even when their type is a function, so their construction runs once
and later redefinitions cannot replace their saved code or captures.

The IR marks these cached entries explicitly; constructor-stage optimization
must leave them at zero arguments. Session linking remaps that marker with the
function IDs, and the IR validator checks the entry contract.

CLI, REST, MCP, gRPC and C library argument lists come from the complete public
function type, not an internal entry's current stage. CLI, gRPC and C libraries
lower a complete invocation to an entry that follows those stages; the ordinary
lifetime proof checks it.
An entry that already accepts all those arguments needs no adapter. REST and MCP
generate the corresponding source application as before.

The lifetime proof distinguishes calls that construct function values by their
outer construction site. Nested constructors retain that one source position;
the proof does not accumulate a call stack. Returned partial functions keep the
same identity when supplied more inputs. This prevents two `iter.each` values
from mixing a State callback with an unrelated unscoped callback. Handler
requirements still apply where the callback is invoked: removing `run-state`
must reject the State call. Scaling and startup budgets cover this analysis.

## Eager computations in partial applications

`add (calculate ())` evaluates `calculate ()` when the partial function is made.
Calling that function later must not repeat the calculation, move it past an
effect or delay its failure. For a known partial function used once, the optimizer
binds computed captures at their original point, then substitutes the remaining
function value. Existing specialization can then expose a direct call.

Only known unsaturated applications take this path. Unknown calls and fully
applied functions returning closures keep their binding. Observable resource
captures reject the transformation; rejection discards every prepared temporary.
Original resource anchors, evaluation order and inlining limits remain unchanged.
The [eager-capture experiment](measurements/eager-captures.md) supplies operation
order tests and measured costs; it is not a promise that all closures allocate
nothing.

## Types and effects

Type inference solves constraints from uses, so ordinary expressions need few
annotations. An explicit signature supplies named input types before their bodies
are checked. This keeps a pure callback parameter separate from IO performed
while its caller evaluates an argument. A **row** describes fields or effects, possibly with an unknown
remainder. This lets `.name` work with different records that contain `name`.
Named records remain distinct types. Tuples are records with numeric labels;
unit `()` is the empty record.

Effects describe actions a function may perform, such as IO or failure. Every
function arrow has an effect row. A call may use a larger surrounding effect
context, but cannot silently widen the effects accepted by a nested callback.
The inference code must preserve required effects when unifying fields and
payloads.

Handlers such as `attempt` and `run-state` remove the effect they handle.
When a handler accepts a callback with `{Error[x] | e}` and returns a function
with `e`, the two uses of `e` must stay related. For example,
`attempt (apply ())` takes a function, calls it with unit and catches its error;
the result must not still require that handled error.

Adding `Error` only to a
temporary callback type would lose this relationship when the callback's input
is itself a function. Argument checking preserves these shared rows, including
handlers returned inside records. Returning a function produces a value;
accepting one consumes a value.

The check follows that direction through record
and variant fields, rather than treating every occurrence of the same effect
variable as a returned effect. It still rejects unrelated required effects,
such as IO under an error handler. The [runnable regression](../tests/fixtures/handled_callbacks.fwp)
covers these cases.

Only the last arrow of a binding may have effects, so partial application does
not run that action early. Non-function top-level values must be pure, except
program/test entry points.

Type-level sizes make `Vector[F64, 3]` distinct from `Vector[F64, 4]`. Known size
expressions are solved at compile time. A size learned at runtime, such as the
length returned by `vector.from-list`, is abstract: each call introduces its own
size identity. Helpers such as `vector.same-size` check these sizes at runtime
and return an `Option` proving agreement. Static sizes remove those particular
checks; they do not make all vector operations free.

`Dup` means a value may be used more than once. Resource types such as `File`
lack that permission. Integer arithmetic checks overflow and division by zero;
wrapping, saturating, overflowing and checked-result operations are explicit
alternatives. Numeric conversions are explicit.

Generated C must also avoid overflowing an intermediate before the language's
check runs. For example, multiplying two `U32` values uses an unsigned 64-bit
intermediate: `4294967295 * 4294967295` fits there, but exceeds signed 64-bit
range. The compiler then checks the result against `U32`'s maximum and traps.
Dynamic-input tests compare the unoptimized interpreter with native execution;
C's undefined-behavior sanitizer checks the emitted multiplication, with the
former signed intermediate as a control that must fail.

For signed 64-bit multiplication (I64 and ISize), generated C keeps the overflow
check and returns the safe `x*y` expression afterward. This exposes operand
bounds that GCC can lose through the overflow builtin's output variable. Both
operands are already evaluated; no source effects repeat. The expression is
reached only when its product fits. The [checked-product measurements](measurements/checked-products.md)
show the O2 benefit, the extra product emitted at O0/O1, correctness controls and
remaining C/Rust gaps. This is not a promise of improvement for every program.

## Generics

A definition is generic only when its signature declares type variables. For
example, `swap : (a, b) -> (b, a)` works for pairs of different types; its body
`both .1 .0` exchanges the fields. Without a signature, `inc = add 1` has the
concrete type `I64 -> I64`. An otherwise unresolved generic definition is an
error with a suggested signature.

Specialization creates code for the concrete types used by the program. Trait
methods are selected during compilation, without passing a runtime table of
methods. This removes generic dispatch costs, but can increase compile time and
code size. It does not eliminate every heap object: generic entry points,
closures and containers can still use boxed values. A **box** is separate storage
holding a value that does not fit its immediate representation.

Recursion that would require infinitely many type specializations is rejected.
Effect variables can be generalized without an explicit signature because effects
are checked and erased before code generation.

A selector immediately constrains its input's fields, so callback effects remain
available during inference. Its input stays linked through a type variable. When
a signature or call supplies a named record, unification checks the fields and
preserves that name for other uses of the same variable.

Thus
`if (.value | lt 0) neg id` can select the named input's `Neg` implementation.
Anonymous records still use structural rows. Refinement checks for infinite types,
including parameters absent from a record's fields; it adds no runtime conversion.
This inference repair passes all nine production jobs and both analysis hosts
in [PR #226](roadmap-history.md#derivative-allocation-and-accuracy-pr-226).

## Runtime representation and C safety

Generic entries pass 64-bit `V` words holding immediate values, tags or addresses.
The type determines which bits represent an owner; a number resembling an address
must not be counted as a pointer. Specialized workers use concrete C fields or
scalars. Whole-value uses can still need boxes. [Memory layouts](ownership.md#accepted-numeric-representation)
describe packed arrays, views and wide values.

Concrete stack/static structures and their runtime views need a valid C aliasing
contract. The object, closure, string, array and map view types use the supported
GCC/Clang `__may_alias__` annotation; ordinary strict alias analysis stays enabled
elsewhere. Byte reinterpretation and packed loads use `memcpy`. Matching offsets
alone do not make casts between unrelated C structure types safe.

Native errors use `setjmp`/`longjmp` after releasing pending owners. Use `setjmp`
directly as the `if` condition (or compare it with zero); initializing a variable
from its return value is not a permitted C context. See
[C §7.13.1.1](https://www.open-std.org/jtc1/sc22/wg14/www/docs/n1570.pdf). Changed
non-volatile automatic objects have indeterminate values after such a jump, so
error/type fields and changing task-scope child metadata are volatile where needed.

Unchanged links need not be. An empty callback argument slice may be null; cleanup
must not offset it, and partial application must not pass it to `memcpy`, even
with a zero byte count. Tests must exercise the actual cleanup path at the
production compiler settings; one compiler's success does not verify another.

POSIX executable startup requires successful thread-attribute initialization and
stack configuration. It releases the attributes after thread creation and reports
setup failure before language code instead of switching to the process stack.
Alternate-stack and signal-handler registration are also required. Static numerical
workers check their stack attributes; a partial startup joins every started worker
before reporting failure. O0/O2 fault controls pass on native Linux and macOS, on ARM64 and AMD64,
including a deliberately omitted stack-error check that must fail the test.
The complete platform matrix passed in
[PR #225](roadmap-history.md#decimal-counting-and-current-derivative-baselines-pr-225).

## Ownership implementation

`src/ownership.rs` defines primitive contracts. `src/rc/borrows.rs` proves eligible
borrowed parameters through known nonrecursive calls. Insertion, verification and
C generation share `Program.borrowed_parameters`. Later argument evaluation must
not consume an owner needed by an earlier borrowed argument.

Returning/storing a counted argument, unknown calls, resource scopes, escaping
function values and external entries prevent ordinary borrowing selection. Every
live caller must keep the relevant owner for a later use; another field's use
is insufficient. Temporary aliases can forward that same borrow through bindings
and matches. Generic entries still protect and consume their ordinary arguments
when calling a specialized borrowing worker. An owning entry releases only the
arguments its worker borrows; a consuming worker releases or transfers its own
arguments. C generation uses the shared direct-call ownership contract for this
decision, including region and numeric-array workers. Dropping both would free a
caller's surviving alias ([regression and verification](measurements/parser-entry-cleanup-2026-11-09/README.md)).

Original resource frames have a separate native proof in
`src/cgen/resource_borrows.rs`. It records the oldest active original frame that
protects all observable resources in a value. Exact aliases, immutable projections,
new records and known unsaturated functions can preserve that protection. A partial
function is checked through its actual supplied captures, never through its arrow
type. Returned values carry only protection from frames that survive the return;
branch results must all have surviving protection. A newly initialized binding
may establish an owner, but an empty future slot cannot.

The scan omits only proved inner parameter anchors. Ordinary argument owners,
binding anchors, interpreter metadata and evaluation order remain unchanged.
Scoped rollback separates branches. Unknown/saturated factories, updated records,
opaque constructors, repeated local IDs and loop/tail-call rebinding prevent
selection. Two expression traversals check freshness and propagate protection.
Plain-data classification runs only when the scan asks about a local. It caches
per-local answers and per-type results within that scan, avoiding unused types
and repeated type hashing at later uses of the same local.
[The lifetime example](ownership.md#keeping-a-resource-alive-through-nested-calls)
and [current measurement contract](measurements/resource-field-costs.md) distinguish
implementation, focused verification and final performance/delivery acceptance.

The last-owner release path omits a repeated final count check when its entry
check stays valid through cleanup. The delivered #284 proof covers bodies without
child calls; its [measurements and platform gates](development-receipts-2026-11-30.md)
pass. The [child-cleanup experiment](measurements/child-cleanup-last-owner.md)
extended that proof through ordinary structural children and weak-channel
metadata. Its focused native/WASI correctness checks pass, but it fails the
frozen stack and cross-host benefit limits. The extension is removed from the
shipping compiler; the immutable experiment retains its implementation and
measurements. Child-calling and wrapped cleanup keeps checked final frees.
Expanded probes cover aliases, views, maps/sets, wrapped recursion, weak expiry
and deliberately broken cleanup order without changing ownership syntax.

The [gradient-storage group](measurements/gradient-call-storage.md) adds a
private direct entry for known `ad.scope` callbacks returning arrays. It keeps
read-only list inputs borrowed only when every caller retains the input beyond
the scope. Ordinary exported/function-value entries still own their arguments.
Focused native checks cover trap/cancellation cleanup on Linux ARM64/AMD64 and
macOS ARM64. Allocation and compiler-cost audits pass; runtime results retain timing misses.
[All final production gates pass](roadmap-history.md#gradient-call-storage-pr-259).

The implemented [recording lookup change](measurements/recording-lookups.md) saves
repeated tape lookup inside a proved numeric worker. A tape stores the parent
indices and derivative weights needed for the backward pass. For example, the
Rosenbrock pair worker records six operations directly. It can validate their
shared tape once while still checking every parent index and every append's
capacity. Its stack-local ID and pointer own no storage and disappear on return
or failure. Unknown calls, tape creation/retirement, recovery, wide weights and
programs with task/service entry checks prevent this selection. Focused safety and
[memory/work audits](measurements/recording-lookup-census-2026-11-06/README.md) pass:
lookups fall from eight to three per pair/update, with unchanged allocation and
live-storage costs. [Runtime measurements](measurements/recording-lookup-time-2026-11-06/README.md)
miss all 32 long-case speed targets; AMD64 current-result cases slow by 1.13–3.90%.
[Final platform verification and complete audits pass](measurements/recording-lookup-delivery-2026-11-06/README.md).
Fewer checks alone establish no speedup.

The delivered [scalar append inlining change](measurements/recording-inline.md)
requests that native compilers place the same checked body at its call sites.
It adds no lifetime proof or unchecked path. Known arguments can then be simplified by the C compiler.
[Three-host correctness](measurements/recording-inline-checks-2026-11-06/README.md)
and [memory/work audits](measurements/recording-inline-census-2026-11-06/README.md)
pass. Allocation and validation counts are unchanged; largest-frame growth is
at most 16 bytes. [Compiler costs](measurements/recording-inline-analysis-2026-11-06/README.md)
have one inconclusive copy control. [Runtime results](measurements/recording-inline-time-2026-11-06/README.md)
show 2.26–8.12% less elapsed time for long cases; 19/32 miss the 5% target.
[Native inlining reports](measurements/recording-inline-images-2026-11-06/README.md)
reproduce all 48 measured images. [Final platform delivery is verified](measurements/recording-inline-delivery-2026-11-06/README.md).

The [capacity-call change](measurements/recording-capacity.md) keeps the
checked no-growth path inline and shares the unchanged buffer-growth body.
The request bound is checked before the capacity shortcut. Typed growth retains
its old offsets/capacity until all allocations succeed, so failure recovery stays
valid. [Focused checks and full audits](measurements/recording-capacity-checks-2026-11-06/README.md)
pass. [Memory/work counts](measurements/recording-capacity-census-2026-11-06/README.md)
and largest reported frames are unchanged; all compiler-cost limits pass.
[Runtime](measurements/recording-capacity-time-2026-11-06/README.md) improves
1.86–14.02%, with 15/32 long speed targets and one copy control still open.
[Native verification](measurements/recording-capacity-images-2026-11-06/README.md)
reproduces all 48 measured images and confirms capacity inlining.
[Final platform gates and complete audits pass](measurements/recording-capacity-delivery-2026-11-06/README.md).

The [numeric call/loop change](measurements/recording-context-scopes.md) extends
this local lookup proof across eligible direct calls and separate packed map/fold
loops. [Focused native checks and the complete artifact audit pass](measurements/recording-context-checks-2026-11-06/README.md);
all four runtime sessions are complete, with thirty of 32 long-case 5% targets
unmet, two AMD small-case regressions and one inconclusive AMD copy control.
[Census](measurements/recording-context-census-2026-11-06/README.md)
confirms two lookups per positive update with unchanged allocation/peak storage.
[Runtime audits](measurements/recording-context-time-2026-11-06/README.md) preserve
all misses and host rejections. The approved EPYC 7763/9V74/9V45 policy permits
matched AMD sessions. All 48 original measured images reproduce exactly;
[the compiler change's final platform gates and complete audit pass](measurements/recording-context-delivery-2026-11-06/README.md).
The later measurement-only #266 merge also passes all nine production jobs and docs. Tape-ID changes, task
switches, reentry and retirement remain explicit lifetime boundaries.

Channel borrowing preserves hidden native contexts as well as payload storage.
It does not prove the queued graph acyclic: capture/cycle checks remain separate.
The caller keeps the borrowed owner alive and releases it on failure.
See [the ownership contracts](ownership.md#ownership-boundaries)
for examples, restrictions and tests.

An exactly saturated borrowed callback with only plain parameters can enter its
typed consuming function without retaining the closure. Saturation means that
the saved and newly supplied arguments exactly fill that entry. The generator's
argument-destructor metadata covers the complete arrow spine: a null destructor
proves no parameter owns storage.

Copy scalar captures before entry, keep the
caller's closure intact, and return the entry's owned result. This rule applies
only to the initial borrowed callable. A function returned during overapplication
is owned and must still be consumed. Owned captures, partial calls and extra
arguments keep their existing ownership handling.

The
[callable comparison](measurements/returned-callables.md) records verified native correctness and the still-open timing/size limits;
correctness alone does not establish performance acceptance.

### Known numeric array callbacks

A callback is a function passed to another function. A captured value is saved
for that function to use later. Here, the callback saves `offset`:

```fwp
shifted = fn offset -> fn count -> array.generate count (add offset)
```

`shifted 7 3` produces `array[7, 8, 9]`: add 7 to indices 0, 1 and 2.
The generator can call a known callback
directly when its saved values use ordinary C integer/floating representations
and its result is also scalar. Selection checks existing local types; it adds
no whole-program inference pass or language syntax.

For an inline callback expression such as `(add offset)`, evaluation and ownership
still follow the existing sequence:

1. Evaluate the count expression, then the captured values.
2. Check the count and allocate the array; protect its partial contents.
3. Call the known function for each index and store the result.
4. Return the array on success; unwind its storage on failure or cancellation.

An already-bound callback keeps the values captured when it was defined; the
generator does not evaluate its capture expressions again. The compiler must keep
a closure when other uses store or call that function.
Direct dispatch at one known generator call does not permit discarding those
uses. [Safety checks](measurements/scalar-array-safety-2026-11-02/README.md) verify
these cases on GCC ARM64/AMD64 and Clang ARM64. [Paired timings](measurements/scalar-array-captures-2026-11-02/README.md)
record ARM64 gains, unchanged storage and the still-open AMD64 timing limits.

Native `array.map` can also call an explicitly known, closed scalar function
directly. For example, mapping `fn x -> x * 0.25` over `array[2.0, 4.0]` produces
an independent `array[0.5, 1.0]`. The input stays borrowed; the existing typed-array
builder cleans partial output on failure. This selection accepts ordinary
integer/F32/F64 arguments and results, with no saved arguments. On this borrowed
input path, dynamic functions, captures, wide values and reference-bearing elements
keep their ordinary calls. The consuming path below admits scalar captures.
The [native checks](measurements/direct-array-callbacks-2026-11-03/README.md) cover
selection, effects, traps and partial-output cleanup. [Compiler-cost measurements](measurements/direct-array-analysis-2026-11-03/README.md)
bound compilation overhead; they do not measure generated-program speed. The
[contract](measurements/direct-array-callbacks.md) defines separate runtime and
whole-solve memory requirements.

### Consuming numeric storage

Fresh-output generation specializes known F64 `array.generate` results.
The array is newly allocated, so stores need no view check; F64 elements need no
destructor, so partial cleanup needs no initialized-element counter. The existing
cleanup scope still frees the allocation on failure or cancellation. Other element
types keep their existing stores. The [selection and measurements](measurements/shared-loop-array-costs.md#selected-production-scope)
retain the unresolved timing targets; [platform delivery passes](measurements/fresh-array-delivery-2026-11-08/README.md).

**[Focused native verification](measurements/owned-numeric-checks-2026-11-05/README.md)
and the [exact allocation census](measurements/owned-numeric-census-2026-11-05/README.md)
pass. [Compiler costs pass](measurements/owned-numeric-analysis-2026-11-05/README.md);
[runtime results are audited](measurements/owned-numeric-time-2026-11-05/README.md)
with four AMD64 speed targets open. [Final platform delivery is verified](roadmap-history.md#consumed-numeric-storage-pr-258).**
For a dead array input, a private same-type scalar map can take its owner and
overwrite exclusive storage. A nonempty shared array or view receives independent output.
The empty-input repair forwards an ordinary empty array's owner unchanged,
including shared arrays; there is no element to write. Empty views still produce
independent output so the result cannot retain a large backing allocation.
Expanded GCC/Clang ownership and identity checks pass for this path.
The current extension also admits known callbacks with plain scalar captures,
for example `array.map (add offset)` when `offset` is supplied at runtime. It
passes the saved numbers directly and consumes only the final array argument.
Capture expressions still run once, in order, before mapping starts. Reference
captures, unknown callbacks and wide scalars remain excluded. [The contract](measurements/captured-array-maps.md)
records the passing native checks and
[repaired runtime/memory results](measurements/captured-map-repaired-2026-11-08/README.md).
Four measurement sessions pass their audits; noise leaves combined timing
acceptance open. [All delivery gates pass](measurements/captured-map-delivery-2026-11-08/README.md).

For an array/list zip, a private entry can consume the list and reuse only its
exclusive prefix. Encountering one shared node excludes its entire suffix from
reuse, including descendants whose own reference counts are one.

```text
Finish callbacks → allocate required suffix → update exclusive prefix → return
                                             shared aliases stay unchanged
```

`src/cgen/owned_numeric.rs` selects direct-local last uses and owned array results
from fully applied calls. Its reverse walk includes owned record/variant fields
before borrow inference and ARC insertion. It excludes ordinary call arguments and
resource-anchored bodies. Private operation metadata specifies exactly which
argument transfers; public map/zip contracts remain borrowed. Both callbacks and
elements must satisfy the existing machine-sized scalar type checks.

List construction keeps the original input protected while building any required
fresh suffix. Only after fallible work ends does it transfer prefix links; the
unused old tail and new result then have distinct cleanup owners. Array mapping
protects either its reused input or fresh partial result through callback failure.
Both use the mutation-uniqueness check, including disabled-reuse controls.
The [contract](measurements/owned-numeric-updates.md) defines exclusions, examples,
failure tests and measurement limits. The census verifies the predicted counts;
reduced allocation alone does not demonstrate a speedup.

### Proving a local array has one owner

`src/rc/unique.rs` checks the ownership-lowered body after a candidate allocation.
It follows sequential evaluation and match branches, allowing only nonescaping
borrows until exactly one destruction on each normal path. An earlier borrowed
argument must remain live while later arguments are evaluated. Alias creation,
returns, captures and unknown calls prevent selection. Generated call-liveness
cleanup handles exceptional exits separately.

The current check walks the remaining expression tree once per candidate: for
M candidates and N expression nodes, its worst-case work is O(MN). It adds no
whole-program inference or runtime uniqueness test. Measure compiler cost on
functions with multiple candidate arrays before expanding this selection; the
existing lifetime-analysis budgets remain required. The
[storage report](measurements/unique-array-storage.md) defines the narrow supported
shape, allocation layout, negative controls and verified acceptance evidence.

### Scalar fields and known sort keys

For a pure scalar projection such as `(word, count) | .1`, the generic function
entry reads the field from its boxed argument before releasing that argument.
It does not acquire temporary owners for unrelated fields. Direct calls retain
the existing separate-field worker. Resource-bearing records and borrowed-worker
contracts are excluded from this selection; ordinary entry cleanup handles a
failure before the read. String-valued results still require an independent owner
when their source record remains shared.

Known partial applications passed to `sort-by` use the same specialization pass
as `map` and `fold`. For `sort-by (both (.1 | neg) .0)`, the compiler can see the
whole key calculation and avoid duplicating a pair just to call its selectors.
Captures are evaluated once in their original order; callbacks still run in the
sort primitive's original order. Runtime-selected callbacks keep ordinary calls.
The [measurement protocol](measurements/sort-key-ownership.md) separates these
verified changes from their exact count targets and measurement limits.

The verified sort-key path stores known `(I64, String)` keys in an aligned field buffer
and calls the existing worker directly on `(String, I64)` inputs. Its initialized
prefix owns the saved Strings; merge scratch borrows them. Other callback shapes
retain ordinary calls and key records. [The protocol](measurements/inline-sort-keys.md)
defines selection, cleanup, exact budgets and completed validation.

### Numeric record fold accumulators

Implemented in #240–#241 and fully verified in
[PR #242](roadmap-history.md#numeric-callbacks-and-inline-cleanup-pr-242):
a known left fold can keep its accumulator's numeric fields in local variables.
An accumulator is the running result passed to the next iteration. `.0` selects
the first tuple field and `.1` the second. For example:

```fwp
step : (I64, F64) -> (I64, F64) -> (I64, F64)
step = fn acc -> fn item ->
    ((acc | .0) + (item | .0), (acc | .1) + (item | .1))
```

`[(1, 1.5), (2, 2.5)] | fold step (0, 0.5)` computes `(3, 4.5)`:

```text
seed (0, 0.5) → add (1, 1.5) → (1, 2.0) → add (2, 2.5) → (3, 4.5)
                                   ↑ local numeric fields           ↑ final box
```

- Read and release the seed box once; allocate only the final record.
- Borrow element fields while the caller keeps the input list alive.
- Return the original seed for an empty list. Preserve any aliases.
- Use the existing direct worker, which accepts/returns separate numeric fields.
- Exclude managed/nested fields, boxed wide numbers, captured or runtime-selected
  callbacks and right folds. Keep callback effects and evaluation order.

The delivered gradient-storage group also carries a packed fold's seed and result
as fields across its call boundary. For a proved constant `(0.0, -1)` seed, no
cached record is needed. Empty input returns those exact bits. Constant proof is
bounded to literals, acyclic nullary definitions and concrete scalar zero/one;
arbitrary user code still runs normally. Stored/escaping results still need
an owned record. [Native checks and all final gates pass](roadmap-history.md#gradient-call-storage-pr-259).

The [requirements and measurement protocol](measurements/derivative-record-folds.md)
cover alias preservation, allocation failure, traps, cancellation and exact counts.
This does not remove records that must remain stored in a list. Selection depends
on the generated worker, not just the source type. Known calls remain direct
through local field bindings, so this equivalent spelling can use the same
numeric worker:

```fwp
step = fn (count, total) -> fn (n, amount) -> (count + n, total + amount)
```

The proof accepts only valid reads of local flat records with fields that need no
reference counting. Bindings remain before later argument evaluation. Managed or
nested fields retain their existing path; escaping partial functions keep their
original constructor stages. [The prepared scope](measurements/numeric-callback-bindings.md)
records the implementation and verification requirements. Focused GCC/Clang
checks and #242's full platform matrix pass, including the cleanup repairs below.

Inline collection loops, mapped arrays and state updates need the same caller
cleanup as an ordinary function call. Install that cleanup before their first
allocation or callback: installing it around the final result is too late when
a callback fails. [The repair evidence](measurements/numeric-callback-bindings.md#cleanup-repair-found-by-full-ci)
records the exposed leak and its regression checks.

Known partial callbacks passed to `attempt` now use the same specialization pass
as other synchronous handlers (implemented in #241, verified in #242). For
`attempt (fold step seed) values`, the pass exposes the fold inside the callback.
It evaluates `seed` before entering the handler; failures during the callback are
caught by `attempt`. The handler itself remains in place.

### Temporary mapped numeric records

The compiler extends the storage choice to a mapped list used only
by one known left fold. For example, mapping `(x, x*x)` over `[1, 2]` produces
`[(1, 1), (2, 4)]`; summing both fields gives `(3, 5)`. The compiler can keep those
four numbers consecutively in one buffer:

```text
Before: list cell → record (1, 1); list cell → record (2, 4)
After:  one owned buffer [1, 1, 2, 4] → fold → final record (3, 5)
Order:  map all inputs → evaluate the original seed expression → fold
```

The seed stays at its actual source position; the diagram shows a seed written
after the map. This is a storage change, not interleaving map and fold callbacks.
That distinction matters when callbacks print, fail or record derivative work.

- Prove a sole use along straight-line bindings. Shared or escaping lists are
  not selected, even if their elements have numeric fields.
- Require known callbacks without captured values, flat machine-sized numeric
  results, and a fold worker that accepts separate numeric fields.
- Check buffer size before allocating. Its numeric bits own no child values.
- Keep input owners and the buffer protected through callbacks; release the
  buffer on ordinary return, traps, cancellation and allocation failure.
- Insert the representation change after region analysis and before ownership
  insertion. The internal `Array[I64]` holds numeric bits, not public array values.

Native Linux GCC/Clang O1/O2 controls and exact allocation counts pass. All four
timing sessions are audited; one AMD64 zero-update limit remains unmet. All nine
final production jobs and documentation pass for PR #248. See the
[measurement report](measurements/derivative-temporary-storage-2026-11-02/README.md)
for selection limits, deliberate missing-destruction tests and open timing goals.

### Temporary scalar map inputs to zip

A private mapped list used only by one `zip-with` can keep its numbers in one
buffer. For example, scaling `[1.0, 2.0]` by `0.1`, then subtracting those results
from `[10.0, 20.0]`, still produces `[9.9, 19.8]`:

```text
map every input → buffer [0.1, 0.2] → zip with [10.0, 20.0] → list [9.9, 19.8]
```

The map still finishes first, even if the other list is empty or shorter.
`src/cgen/scalar_map_zip.rs` proves one use through local aliases, requires known
scalar callbacks and keeps both calls at their original positions. Shared or
escaping results and values with child owners retain their ordinary storage.
The buffer and zip's output scratch remain protected during callbacks; neither
source list is mutated.

The [first native run](measurements/temporary-list-storage-2026-11-03/README.md)
verifies behavior, cleanup and exact allocation savings on GCC/Clang ARM64/AMD64.
Corrected unit, all-target lint, compiler-cost checks and all nine production
jobs pass. Runtime timings have recorded misses. The [frozen contract](measurements/temporary-list-storage.md#selected-storage-change)
and [starting census](measurements/temporary-list-census-2026-11-03/README.md)
define the comparison.

### Exact scalar constants

[PR #261 is verified and merged](measurements/scalar-constant-delivery-2026-11-05/README.md).
[The contract](measurements/scalar-constant-lowering.md) defines the scope. Consider:

```fwp
unit-weight : F64
unit-weight = one
```

`unit-weight` is another name for `one` specialized to F64: exactly `1.0f64`.
A lazy cache normally computes a value on its first read, stores it, and returns
that stored result on later reads. Here the bits are already known, so the new
native pass can replace those reads directly:

```text
unit-weight → One[F64].one → prim.one → exact F64 bits
                                         ↓
                                read without a lazy cache
```

- Reuse the packed-fold constant proof: at most 256 expression nodes per request,
  with remembered results and cycle rejection. Never execute arbitrary user code.
- Accept immediate fixed-width integers through 64 bits and F32/F64 literals,
  primitive zero/one and aliases. Preserve signed zero and NaN payloads.
- Keep arbitrary calls, effects, traps, traced/resource bodies, pointer-width
  aliases, owned numbers and aggregate caches outside this general replacement.
- Replacing a scalar does not remove a surrounding aggregate's owner. The earlier
  packed-fold seed rule keeps its separate storage proof.

This changes neither syntax nor tape validation. Fewer generated cache reads are
a structural claim. [Measured long solves](measurements/scalar-constant-time-2026-11-05/README.md)
improve by 1.7–6.3%, while 27 of 32 comparisons miss the required 5%. The
[plan](../PLAN.md) keeps those timing targets open.

### Private array results consumed by zip

The gradient-array batch passed focused and full-platform checks and merged in
[PR #252](roadmap-history.md#private-gradient-arrays-pr-252). Its original timing
targets remain open; verified allocation savings do not establish a speedup.
A gradient is one derivative per input. For `x*x + y*y` at `[1.0, 2.0]`, it is
`[2.0, 4.0]`. Scaling by `0.25` and subtracting from the inputs gives `[0.5, 1.0]`.
The selected storage path is:

```text
backward traversal → owned derivative array → close derivative scope
                   → map every derivative → zip with inputs → result list
```

- Internal backward operations return independent arrays; public `grad`,
  `value-and-grad` and `vjp` still return their documented list results.
- Before list fusion, `src/fuse/array_zip.rs` recognizes an array-to-list result
  used only by one zip, optionally through one known scalar map. It removes that
  private list conversion while keeping every map callback before zip starts.
- Straight-line aliases and both zip positions are supported. Shared lists,
  unknown/captured callbacks, branch-crossing uses and values with child owners
  retain ordinary list storage. Array aliases remain immutable.
- Native accessors read packed elements and views correctly. Partial arrays,
  the zip scratch and the final list require ordinary and exceptional cleanup.

The [contract](measurements/gradient-array-storage.md) fixes the ownership,
compiler-cost and allocation requirements. Passing the focused C ownership probe
alone does not establish that the complete compiler selects or safely runs this path.

### Private index ranges consumed by zip

The range consumer delivered in [PR #251](roadmap-history.md#direct-private-range-indices-pr-251)
keeps two I64 bounds instead of a
private index list. For example, zip indices `0, 1` with `[10, 20]` to produce
`[(0, 10), (1, 20)]`; the index list and its scratch copy need not exist.

- Accept a direct range argument or a sole-use named range. Evaluate bounds once
  at their original position. Generate indices at the sole
  zip consumer; shared/escaping ranges keep ordinary list storage.
- Require a known callback with scalar captures/inputs and scalar or flat
  one/two-field numeric results. Borrow its closure and the other list.
- Protect completed results, scratch storage and a partially built output list
  through traps, cancellation and allocation failure.
- Use unsigned distance/index arithmetic to avoid signed overflow across I64
  extremes. The other list limits how many indices are generated.

This internal change adds no syntax or public API. See the [frozen contract](measurements/range-zip-storage.md)
for exact allocation predictions and acceptance checks. Focused GCC/Clang
checks and all 96 count observations pass on Linux ARM64/AMD64. Compiler-cost
limits pass; four runtime sessions show larger solves taking 7.1–10.0% less time,
with small-case timing goals still open. All final platform gates passed;
the linked delivery history retains their exact identities and logs.

### Numeric callback inputs

A record such as `(value, operation-id)` contains two numbers but can still have
a heap box. When a callback merely forwards two such records to an internal
function, the compiler can pass their four numeric fields instead:

```text
Lists own two records → read four numbers → call the numeric worker
                     → keep the lists alive until mapping ends
```

`src/cgen/numeric_parameters.rs` proves all uses and callers before changing the
internal parameter. It allows two record levels and two-to-eight machine-sized
numeric leaves. Repeated, reordered and unused leaf reads are safe; whole-record
uses, function-value references, entry points, recursion, resources and deeper
records exclude selection.

Computed numeric constructors follow the same input rule: bind each
input once, in original left-to-right order, then pass its numeric fields.
An input may bind ordinary data, such as the `Option[F64]` from checked array
access, before returning its numeric fields. The complete expression keeps its
original scope; possible resource owners, channels and functions remain excluded. Each
input keeps its original expression and local scopes. Existing field-only native
locals can avoid constructing the intermediate record boxes. No functions are
cloned. [Focused native checks](measurements/computed-numeric-inputs-2026-11-07/README.md)
and [allocation measurements](measurements/computed-numeric-time-2026-11-07/README.md)
verify this reduction. All nine production jobs and documentation passed for
[PR #269](https://github.com/e6qu/fun-with-pipes/pull/269); the
[contract](measurements/direct-numeric-workers.md) retains the inconclusive
timing controls rather than claiming complete acceptance.

For example, a `Dual` stores a value and its derivative. In
`edge (dual.var (x + 1.0), dual.const (y * y))`, the two records carry derivative
seeds 1 and 0. The compiler evaluates the left input, then the right input, and
passes their four numeric fields directly. It does not repeat either calculation
or move an input's failure past the call.

Call-graph analysis visits functions and edges a bounded number of times. The
pass reuses the packed-lowering program rather than cloning the whole program
again. Ownership insertion follows the typed-IR check. Numeric bits own no child
values; mixed callbacks still prepare the boxed argument they require.

This rule preserves source types, curried pipes, callback order and cancellation
checks. It introduces no source syntax or runtime ownership guess.
[Evidence](measurements/derivative-owner-transfers.md) records count savings,
source/native controls, verified compiler-cost limits and remaining runtime
timing goals.

## Numerical specialization

### Private derivative input records

**Verified delivery in [PR #257](roadmap-history.md#packed-derivative-inputs-pr-257);
three AMD64 timing limits remain open.**
The compiler can store selected input records together instead of allocating
one record box and one list cell per input. For three two-number records:

```text
Input buffer:  [value₀, id₀ | value₁, id₁ | value₂, id₂]
Pair reads:    [record₀, record₁], then [record₁, record₂]
Stages:        finish all inputs → finish all pair results → fold results
```

Here an `id` identifies an operation in the derivative tape, the recording used
to calculate gradients. It is a number, not a pointer into the buffer. The middle
record is borrowed twice; neither read needs another owner or a copied record.

- Expose a known objective within its existing scope; keep scope entry and traps
  in order. Unknown objectives continue through the ordinary call path.
- Select only private one/two-field numeric records and their sole neighboring
  pair consumer. Additional uses, escapes and resource anchors exclude selection.
- The pair helper consumes the input-buffer owner. When output widths differ,
  protect both allocations during callbacks and release the input afterwards.
  Equal-width reuse is described below.
- Preserve ordinary lists at public and escaping boundaries. This adds no syntax.

See the [pass order](compiler-pipeline.md), [ownership/measurement contract](measurements/packed-derivative-inputs.md)
and [native correctness evidence](measurements/packed-input-checks-2026-11-04/README.md).
[Compiler measurements](measurements/packed-input-analysis-2026-11-04/README.md)
bound the observed compilation-time and peak-memory overhead.
[Runtime results](measurements/packed-input-time-2026-11-04/README.md) verify
lower allocation/retain counts and live managed storage, with three AMD64 timing
misses preserved. Process RAM does not consistently decrease.
Passing source selection or saving allocations alone does not prove a speedup.

### Reusing private pair storage

**[PR #260 is verified and merged](measurements/packed-pair-delivery-2026-11-05/README.md).**
Focused, stack/allocation, compiler-cost and final platform checks pass.
The [missed runtime speed targets](measurements/packed-pair-cleanup-time-2026-11-05/README.md)
remain open.
For equal-width numeric records, each pair result can overwrite the earlier input
record after both inputs have been read. For three records:

```text
Read A and B → compute P → [P, B, C]
Read B and C → compute Q → [P, Q, C]
Return two records      → [P, Q]     (capacity still holds three)
```

The unused final slot remains part of the allocation until release. Logical
length and allocated capacity differ; freeing by logical length would undercount
storage. The allocator's metadata supplies the physical charge.

The existing proof excludes aliases and other consumers. No runtime reference
count query is needed. Finish all input callbacks before mapping pairs, and all
pair callbacks before folding. Keep the owner protected through callbacks so
failure or cancellation releases it exactly once. Different-width results and
the explicit no-reuse control allocate separate output. See the
[ownership contract](measurements/packed-pair-storage.md) and
[repaired-source stack and allocation costs](measurements/packed-pair-cleanup-census-2026-11-05/README.md).

### Other selected transformations

The optimizer removes work only when doing so preserves observable behavior:

| Optimization | Work it can remove | Important limit |
|---|---|---|
| Scalar replacement | Building a record that is only read field by field | A whole-value use may still need the record |
| F64 identity conversion map | A replacement array and its element traversal | Only the exact known `float.convert : F64 -> F64` primitive qualifies |
| Direct numeric workers | Boxing and generic word conversion at suitable calls | Closures and other generic boundaries keep conversion code |
| Final iteration value | An unused numeric history and its reverse copy | Only exact, single-use `iterate` → `last`; shared histories remain |
| List/array fusion | Intermediate collections between eligible map/filter/consumer stages | Interleaving must preserve effects, termination and which trap occurs first |
| Positional reads | The list between a collection and the loop that uses it | The list has no other use; elements hold no array, map, set, function or resource |
| Iterator specialization | Tail closures and indirect calls for known producers/consumers | Early stopping and successor lookahead remain observable |
| Flat loop state | Rebuilding state tuples on each iteration | Unsupported shapes keep ordinary state representation |
| Variant returns | Building `Some`/`Ok` only to immediately inspect it | Unknown whole-value consumers may require a box |
| Blocked matrix multiplication | Poor locality and generic loop overhead | Preserve multiplication/addition order and shape semantics |

For the identity conversion map, `src/opt.rs` returns the original input
expression before ownership insertion. It checks the existing concrete types,
primitive identity and arity; it does not analyze arbitrary callbacks. The input
is evaluated once, and ordinary ownership insertion determines a move or shared
result owner. Returning a slice can prolong its backing array's lifetime.
[The contract](measurements/scalar-array-identities.md) and
[verification/storage report](measurements/scalar-array-identities-2026-11-03/README.md)
distinguish that cost from the saved allocation.

The [final-iteration implementation](measurements/final-iteration-storage.md)
also recognizes `0 | iterate 3 (add 1) | last`, whose result is `Some 2`:

```text
Ordinary history: 0 → 1 → 2 → list [0, 1, 2] → last → Some 2
Selected path:   0 → 1 → 2 → Some 2
```

`src/fuse.rs` checks primitive identities and existing types before ownership
insertion. The runtime moves each current numeric state into the next callback;
only the final state survives. Numeric lists and arrays also qualify. Resource
states and histories used elsewhere keep their ordinary storage. Callback order,
input evaluation and count errors stay unchanged. Three-host focused native
checks pass. [Measured results](measurements/final-iteration-time-2026-11-04/README.md)
show lower peak storage and ARC traffic, with explicit timing misses.
[PR #255](roadmap-history.md#final-iteration-values-without-histories-pr-255)
passed every final platform gate and merged with the tested tree.

The [optional-field change](measurements/matched-option-fields.md) is
verified by focused GCC ARM64/AMD64 and Clang ARM64 checks.
[Runtime and compiler limits pass](measurements/matched-option-time-2026-11-04/README.md);
[all final platform gates pass and PR #256 is merged](roadmap-history.md#matched-optional-results-pr-256).
When `last`, `nth` or the internal final-iteration operation feeds a selected
match, C generation can return a tag and payload directly:

```text
Before: final value → allocate Some(value) → match → value
After:  final value → tag + owned payload  → match → value
```

List reads retain the borrowed element; iteration transfers its existing owner.
`None` owns no payload. Existing match-use checks, resource-frame holders and
unwind protection govern the fields. Whole-value uses still get an owned box,
with its payload protected during allocation. This changes representation,
not `Option` syntax or semantics. The history-form solve saves one allocation
and one retain; peak storage is unchanged and some larger cases are slightly slower.

A temporary tuple or record can disappear only when its uses and child lifetimes
permit it. Ignored fields still evaluate in their original order. Known tuple
matches can expose direct callbacks, but multiple tested fields, whole-value uses
and protected resources retain their required representation. A compiler-generated
loop is not permission to interleave two trapping eager stages.

Zip/map fusion also selects flat records of immediate numeric fields. For
example, `Rev[F64]` contains an F64 value and an I64 tape index. In
`values | zip (drop 1 values) | map pair-calculation`, the generated loop can
read one element from each input and call `pair-calculation` directly, without
building the intermediate list of pairs. Both input lists remain alive until
the loop finishes; the shorter input determines the output length. Record fields
containing strings, nested records, functions, resources or boxed wide numbers
do not qualify. The [candidate protocol](measurements/derivative-forward-costs.md#candidate-acceptance-frozen-before-compiler-edits)
records passing native correctness/ownership checks and unmet timing limits.
[PR #239](roadmap-history.md#numeric-record-zipmap-fusion-pr-239) passed full
production verification; the user approved retaining the allocation savings
while leaving those timing limits open.

The generated-array transformation, verified in [PR #232](roadmap-history.md#generated-array-elimination-pr-232),
extends this rule to `flip array.generate id | array.fold add 0`. With input
`4`, the generator produces indices `0, 1, 2, 3`, and the fold adds them to get
`6`. The reference builds an array first; the transformation generates and adds
each index in one loop.

It requires known, terminating callbacks without effects,
inline numeric elements/accumulator/captures, and at most one possible trap
message across the stages. It preserves the original count check and argument
evaluation even for empty arrays. Reused arrays, resources, F128 values and
unknown callbacks do not qualify.

The [allocation acceptance requirements](measurements/generated-array-folds.md)
separate correctness, cleanup, allocation, code/stack costs and timing; the
implementation alone establishes none of those results.

The [State range candidate](measurements/state-range-folds.md) crosses one
specific handler boundary: `range 0 | run-state 0 (each (add | modify)) | .1`.
For input `4`, it adds `0, 1, 2, 3` to the scoped State and returns `6`.
It keeps the handler but specializes its known, single-use I64 list consumer to
accept bounds and iterate directly.

Effects still run once per index in order;
there is no eager mapping stage to reorder. Scalar captures must already be
evaluated in the original order. Shared lists, unknown consumers, resources and
wider element types do not qualify. This is a separate proof from pure eager
pipeline fusion, whose requirements are unchanged. Full production verification
passes in [PR #233](roadmap-history.md#state-range-elimination-pr-233).

When a worker returns record fields separately, every `match` arm must produce
that same representation. An arm may unpack a dynamically returned record; an
error arm may not return at all. Neither permits another arm to read the boxed
local of a record whose box was eliminated earlier.

Specialized loop state uses C struct members. F32/F64 members keep their floating
types between iterations; other members keep their ordinary value words. Reads
and writes at generic expression boundaries use bit-preserving conversions, not
numeric casts. The next state is completed before replacing the current state;
only counted fields participate in owner cleanup. This representation is under
[test](measurements/timing-variation.md#compiler-reports-and-typed-state-experiment);
its performance is not yet accepted.

The F64 matrix path uses blocks of 32 over contiguous arrays and accumulates in
ascending inner-index order. Multiply and add remain separate. Shape validation
precedes the specialized work; malformed cast shapes retain their specified
library behavior. Wider arithmetic and floating formats keep their own contracts.

The implemented loop computes two adjacent columns together, then one scalar
column if the tile width is odd. It preserves each cell's arithmetic order and
uses fixed-size byte copies, including for overlapping read-only input views.
Both GCC targets vectorize the pair; focused GCC/Clang safety checks pass.
[The matrix results](measurements/matrix-calculation-costs.md#results-november-2-2026)
show about 33% less calculation time on ARM64 and 31% less for large AMD64
products, with unchanged managed storage. Small AMD64 timings remain inconclusive.
[PR #244](roadmap-history.md#paired-matrix-columns-pr-244) passed all nine
production jobs and documentation; those timing goals remain separate.

A numeric derivative tape records two parents and local derivative weights per
operation. Its backward workspace need only reach the last requested output;
later forward work and failures still run. Numeric operations use one 24-byte
record containing two I32 parent indices and two F64 derivative weights.
For `z = x * y`, that record holds `(x-index, y-index, y-value, x-value)`.
One allocation stores these records; growth preserves each record without
shifting columns. Typed operations use 8-byte parent pairs and separately owned
language-value weights. Only allocation base pointers own raw storage.
Recording receives four curried arguments: parent A, weight A, parent B, weight B.
Native typed recording consumes both weight owners. It protects them during
validation and growth, then stores them before publishing the node. Inactive
recording releases both; caller aliases keep their separately acquired owners.
The [transfer protocol](measurements/derivative-recording-moves.md) defines the
checks required before treating this implementation as verified support.

Growth must
preserve initialized entries and cleanup. A detached numeric workspace cache is
bounded at 512 KiB; the active-tape table is separate. Nested differentiation
records typed derivative values. Typed adjoint slots borrow the tape-owned zero
by exact identity; distinct values remain owned.

Final input owners move into
result cells with an unwind guard until allocation succeeds.
[Typed-owner checks](measurements/typed-derivative-owners.md) cover aliasing and
failed transfers. See [reverse mode](numerics.md#reverse-mode).

## Loop values without heap records

A loop step returns `Again state` or `Stop result`. Six passes keep the small
records in that exchange out of the heap, after specialization and fusion:

| Pass | Before | After |
|---|---|---|
| Expose the step (`src/opt.rs`) | A large step stays a call and returns a record | Its body is placed in the loop once, at any size |
| Close over captures (`src/opt/captures.rs`) | A step using outside values runs in the generic loop | Those values become leading state fields, up to 16 in all. They may be functions, unless the program uses sockets or weak channels, whose release is observable. A branch that ends in `prim.trap` counts as `Stop` |
| Flatten states (`src/fuse/states.rs`) | A state `(i, xs, (sum, rest))` builds its inner records or counts references to `xs` in every iteration | `(i, xs, sum, rest)`, up to eight fields; `xs` moves on uncounted. A wider state keeps one flat record of up to eight numbers per field. `Stop` rebuilds the original value once |
| Split matched payloads (`src/opt/payloads.rs`) | `queue \| pop \| match … Some (x, rest) -> …` allocates the pair and the record `rest` | A worker returns a private variant `Some x f0 f1`; `pop` itself builds the original value for other callers. Only records that every result builds are split, so none is built twice |
| Split nested records (`src/opt/nested.rs`) | `(value, (a, b))` allocates `(a, b)` in every branch | One flat `(value, a, b)`; the inner record is rebuilt only where it is used whole |
| Return fields (`src/cgen.rs`) | `Stop (a, b)` allocates its record | The loop returns a C struct of up to eight fields |

A loop owns the outside values in its state, so cancellation releases them with
the rest of it. When the state has a record with owners, such as a queue, those
outside values are read first. Reading one later would keep the whole old state,
and the queue would be copied when it changes. The caller takes over the owners in
returned fields, as it does for a function. Records holding resources or channels
keep their layout, because their release is observable.

`xs | array.fold step seed` uses the same path when its state is a record of
numbers, or of such records: `src/fuse.rs` writes it as a loop over the positions
of `xs`. A nested state is one flat record of up to eight numbers inside the loop.
For example, a running sum with its rounding error needs no allocation per
element. A state with an owner, a callback with effects and a callback that may
not end keep the ordinary fold.

When the state is one number, all stages become one function and `array.fold` calls it:

```text
xs | array.to-list | filter (lt k) | length
becomes: xs | array.fold (fn n -> fn x -> if x < k then n + 1 else n) 0
```

Its loop in the generated C looks up the array's length and address once. The function may
capture numbers, as `k` here. `array.map` with captured numbers is called directly in the
same way, and still writes into the input array when nothing else holds it.

### Loops that read a collection

`array.to-list`, `map.to-list`, `map.keys`, `map.values`, `set.to-list` and `bytes.to-list`
make a list. All these collections store their elements in one ordered block, so a loop over
that list can read them by position instead (`src/fuse/reads.rs`):

```text
m | map.values | filter f | sum
state: position, the map, the sum
step:  position < size ? value at position → filter → add : stop
```

| After the conversion | The loop |
|---|---|
| `fold`, `length`, `find`, `index-of` and what is written with them, such as `any` and `contains` | starts from position 0 |
| `match … Cons first rest -> fold f first rest`, as in `maximum` | reads the first element, then starts from position 1 |
| `array.from-list`, with only `map` between | fills an array of the same size |
| `array.from-list`, with a `filter` | adds to an array that grows |

An answer that is only tested, as by `any`, is a Bool instead of an Option.

The usual rules decide whether stages may be joined. One callback alone may also have
effects, since it runs in the same order either way. The list is still built when it is
used twice, when a callback is not known, and for two kinds of elements. An element that
holds a file or a function would be released later than before. An array, map or set inside
the collection would have a second owner, so changing it in place would become a copy.

`map.filter` and `map.merge-with` are written in fwp on the same reads. `map._push` adds an
entry after all others without a search.

## Measuring integer text without building it

`show | string.length` asks how many characters an integer's decimal display
would contain. For example, applying it to `-17` returns `3`: the minus sign and
two digits. Native lowering can count those characters directly, without owning
a temporary String. The same rule handles concatenations of integer displays
and literal text: `show | concat "é🙂" | string.length` returns `5` for `-17`.
Literal lengths count Unicode scalar values, as ordinary `string.length` does.

`src/cgen/scalar_text.rs` performs this rewrite before ownership lowering adds
temporary locals. It handles signed and unsigned integers up to 64 bits and
preserves the order of integer-producing expressions, including their effects
and traps. A static bound proves that combining the lengths fits I64; the
generated sum still uses ordinary checked addition.

Shared strings, unknown
string producers, floating-point displays and wider integers keep their storage.
The private integer-length operation has no source-language declaration.
The current [decimal-count experiment](measurements/decimal-count.md) uses a
balanced tree of exact power-of-ten comparisons, with at most five comparisons
and no lookup table.

Two selected sessions per architecture meet the frozen
timing limits, and #225 passed the complete production matrix. The
preceding bit-length/table experiment passed correctness but failed the two-host
timing acceptance rule; its complete results remain in the report.
Signed values use unsigned magnitude and add one for the minus sign, so I64's
minimum does not require overflowing signed negation.

Ordinary inline hints let
the C compiler combine counting with its caller; they do not force inlining.
[Earlier controlled comparisons](measurements/integer-counting.md) retain the
previous grouped-division algorithm and its recorded call/size tradeoffs.
The [Linux measurements](measurements/integer-text.md) record zero managed leaf
allocations in the probe, actual machine code and comparison with direct
character counting in C/Rust.

## Constructing integer range sets directly

`range -2 3 | set.from-list` produces `set{-2, -1, 0, 1, 2}`. Its integers
are already ordered and distinct. For an immediately consumed range of inline
integers (I8 through I64, U8 through U64, ISize and USize), the compiler writes
the keys directly into one owned set buffer. It avoids the temporary list and sorting buffers.
This internal operation is called `set._range`; it is not a new library API.

Both bounds retain their original evaluation order. Equal or descending bounds
return the static empty set. Wide intermediate arithmetic checks the complete
container size before converting to a target-sized integer, including on 32-bit
WASI. Once allocation succeeds, filling inline keys cannot call user code,
allocate or fail. Boxed I128/U128 keys keep ordinary construction. Aliased lists
also keep their storage; the transformation requires an immediate range input.
`FWP_MAP_BUILD=0` disables this transformation for controlled comparisons.

## Moving list elements and sorting an owned array

`array.from-list` consumes a list reference. An unshared prefix transfers its
values into array slots and releases its nodes. Once a shared node is reached,
the remaining tail stays owned until conversion finishes, and copied elements
are retained. Descendants can have counts of one yet remain reachable through a
shared ancestor; conversion must not resume moving within that tail. Inline
128-bit elements copy their bits and release the old scalar boxes. Input and
partially filled result owners handle interrupted allocation or retention.

Array sorting consumes one array reference. If it is the only owner,
sorting may reuse the storage; a shared array or view needs a copy so earlier
values remain unchanged. Empty and singleton arrays transfer their reference.
Input, result and temporary buffers have cleanup owners throughout the operation.

For ordinary elements, sort keys hold their values. A 128-bit key points into its
original array slot. Reusing that array therefore applies the sorted permutation
in cycles, with one sixteen-byte temporary, rather than overwriting slots whose
values have not moved yet. [The protocol](measurements/array-sort-ownership.md)
records alias, bit-pattern, interruption and cost checks. All production gates
passed in [#212](roadmap-history.md#array-moves-and-the-gc-removal-checklist-pr-212).

## Compile-time values in static storage

A value produced by `comptime` is already known when C is generated. For example,
`table = comptime ([1i8, 2i8] | array.from-list)` needs storage for two bytes and
an array header, but does not need to allocate that storage on the heap at startup.

The compiler places compound constants, wide numeric literals and closures
with constant captures in static program storage. Strings already use this model.
Compile-time evaluation may read files, but its result cannot contain an open
file or another runtime handle. Such handles belong to the compiler process;
return file contents or other ordinary data instead. Nested containers and
captures follow the same rule, checked before embedding constants.

Records and variants keep their tag/count headers. Arrays preserve the selected
packed or word layout; F128 elements keep all 128 bits. Maps keep their sorted
interleaved keys and values. Signed and unsigned 128-bit scalar globals have the
alignment of their C types. Pointer fields are filled during existing constant
initialization, which also works on wasm32 without widening pointers in C static
initializers. Every child of these graphs is itself a compile-time value.

These objects have no heap ownership count and cannot be uniquely reused.
Updating a constant array or map creates owned storage and leaves the constant
unchanged. Program data size and initialization stores remain costs; this is not
zero memory use or a claim that all cached values avoid allocation. Values computed
at runtime retain their existing ownership rules.

## Tail calls and recursion

A tail call returns the called function's result without further work. Reusing
the caller's execution frame can make a chain of these calls use constant call
stack space. It does not eliminate result storage, derivative tapes, necessary
owners or arithmetic work, and it does not change an algorithm's time complexity.

For nonnegative input, this recursive function counts down and returns zero:

```fwp
rec down = match
    0 -> 0
    _ -> sub 1 | down
```

The recursive branch returns `down`'s result directly. Adding `| add 1` after
`down` leaves an addition to perform after the recursive call returns, so that
version is not tail recursive. Turning arbitrary recursion into an accumulator
loop is a separate transformation: it must preserve checked-overflow, floating
rounding, effects and failure order rather than assume arithmetic is associative.

### Implemented lowering and its limits

After simplification, callback specialization and fusion, `src/tailrec.rs`
marks eligible direct self-tail calls. It keeps their expressions intact so
native representation selection can still pass records, variants and wide
numbers as direct fields. The interpreter replaces a proved tail call with the
next set of parameter values.

Generated C prepares those values, retires unused
storage-reuse tokens and jumps to the function's entry check. Existing wide
numeric workers retain their own native loop. Each backend therefore keeps
bounded call-stack space for the recurrence, including native O0 builds.
Eligibility requires at least one direct self call in tail position and the
frame's types to describe plain immutable data.

A function may also contain
ordinary recursive calls: calls used to compute arguments, bindings, match
scrutinees or a later calculation keep their own frames. Only a chain of eligible
tail transfers has bounded stack use; other recursion can still grow the stack.

For example, [lesson 22](tutorials/22-recursion-and-sharing/README.md) mixes a
tail countdown with a branch that performs one addition after a recursive call.

Weak channel handles own expiration metadata, not the channel or its queued
values. The current extension allows these handles in a reused frame, including
handles whose payload type names a callback or task. Upgrading a handle creates
a strong owner; keeping that owner in a local still prevents frame reuse.
Swapping two weak handles first prepares both next arguments and only then
releases the old locals. This avoids dropping metadata that the next iteration
still needs. O0/O2 stack, cleanup and cancellation controls pass on the native platform matrix.

A known function with no supplied arguments owns no captures. A partial
application of a known function owns exactly its supplied arguments; the compiler
can remove its cleanup boundary when each argument contains only plain values
or weak metadata. This proof does not apply to unknown function values, cached
closures or a fully applied call returning a closure. The existing evaluation
and trap-order checks still apply. No whole-program capture search is added.

Closures with unknown captures and resource/task/strong-channel owners still
prevent frame reuse. Remaining resource regions and debugger frames cannot be
discarded. Tail analysis checks all parameters and every remaining local binding
or use; an unused type-table slot left by inlining owns no value.

Function
parameters are prepared in their original order before becoming next-iteration
state, including swaps and multiple curried arguments. This adds no source
syntax or intermediate `Step` values. Native record/variant arguments keep their
existing field layout; the interpreter keeps its ordinary value objects.

Native
frames selected for reuse do not allocate local stack objects that could become
next-iteration state. Direct fields remain available without such objects. This
restriction can leave heap allocations that a non-reused frame could place on
the stack; broader eligibility is not by itself proof of lower total cost.

`FWP_DUMP_IR=1 fwp run --interp program.fwp` reports each direct-self-recursion
lowering decision. A rejection states what prevents the proof; it does not say
that the program is unsafe. `FWP_NO_OPT=1` disables this pass with the other
optimizations and remains the small-case semantic reference. The source debugger
also retains original recursive frames. Deep recursion in those modes can still
reach the stack limit. Calls made inside an iteration have their own stack costs,
and a loop can still retain growing data.

The accepted mutual-recursion pass groups a pair with matching scalar signatures into
one internal loop. A small integer chooses which original body runs next. The
original entries select that integer; only direct tail calls change it. Calls
whose results require further work keep ordinary frames.

The pass admits
only I64, Bool and unit locals, rejects dynamic calls and observable cleanup or
debugger frames, and scans each candidate once. It does not promise constant
stack space for arbitrary groups or foreign calls. [The measured decision](functional-costs.md#accepted-longer-comparison)
compares O0/O2 ordinary calls, grouped recursion and an explicit fwp loop. The
restricted transformation passes its fixed limits and the full platform gates.

The existing `loop step state` API remains available when the source program
needs explicit iteration. `FnGen::tail_tokens` also releases unused storage-reuse
tokens before eligible ordinary calls; this separate cleanup optimization does
not promise portable tail transfer for every function. Long-chain destruction
and function-call recursion are separate stack concerns.

### Remaining work

Broader resource-frame reuse would need a new lifetime proof and measured benefit
beyond the [verified recursion cases](functional-costs.md). Next arguments
must be prepared before releasing anything they borrow. Pending destructors,
handlers, state/derivative scopes and callback registrations cannot be discarded
or run early. Unknown/foreign calls have separate ABI and lifetime constraints;
no universal constant-stack promise is made.

## Tasks and interpreter lifetimes

Native tasks share an event loop and switch stacks at suspension/safe points.
Function-entry budgeting lets ready tasks run; inlining changes entry counts.
Use a channel or await for ordering, not wall-clock assumptions. CPU numeric
parallel workers are a separate mechanism. The interpreter uses host threads
that take turns evaluating language values; WebAssembly uses supported host fibers.
[Concurrency](concurrency.md) describes the platform behavior.

Every public interpreter evaluation enters through `call_root` or `apply_root`.
It joins ordinary children, closes connection pools and cancels/joins background
workers before returning or propagating a Rust panic. Shutdown also drains workers
or connections registered while it waits. Low-level evaluation/transfer is internal.
Shared `Send` writers use `Arc<Mutex<...>>`, replacing raw borrowed writer pointers.
A panic during cleanup itself aborts: returning could let borrowed tasks escape.
This boundary also covers macros, commands and REPL cells. An unfinished remote
stream cannot keep reading across cells; completed ordinary values remain usable.

## Builds

`run`, `exec`, `test`, `serve` and `pipe` compile/cache native code unless
`--interp` is explicit. A missing C compiler is an error, not an implicit switch
to interpretation. The front end still produces current diagnostics on cache hits.
Native-only build settings are rejected by interpreted commands. Memory ownership
is part of the language contract, not a selectable execution mode.

The executable cache fingerprints source, target, C compiler version and header
search environment. Linked C/preprocessed assembly contributes expanded source,
so changed or missing headers invalidate a cached build. Exact-float builds also
track their C++ compiler; integer-only generated programs need no C++ compiler.
Concurrent builds use private files and briefly lock publication; they do not
replace an executable another process may be running. Timestamp updates use the
platform's metadata access without opening executable data for writing.

Native packages contain one compiler per OS/architecture. `--fat` selects among
x86-64 instruction levels at startup; it is not a macOS universal binary.
Compiler-build and generated-program toolchains can differ; configure them
explicitly as described in [Contributing](../CONTRIBUTING.md#setting-up).

## Memory coverage and limits

| Implemented mechanism | Scope and limit |
|---|---|
| [Count-free arrays](measurements/unique-array-storage.md) | Selected local arrays have one proved owner; arbitrary shared arrays still need ownership operations. |
| [Parser regions](parser-workspace.md) | One call owns aligned blocks; internal links have no counts, escaped trees keep ordinary ownership. Implemented in `src/cgen/regions.rs` and `runtime/fwp_rt_region.c`. |
| [Weak channels](weak-channels.md), [retained C callbacks](retained-callbacks.md) | Explicit acquisition/registration lifetimes; no silent weakening of captures. |
| [Tracing removal](roadmap-history.md#tracing-gc-removal-pr-217) | Verified collector-free native delivery; this does not remove every allocation or count. |

The model rejects unproved owning cycles and preserves escaping functions.
General strong-cycle reclamation by ordinary ARC is not a goal.
[PLAN.md](../PLAN.md) selects further proofs from measured costs.
JIT compilation is excluded, not deferred. The interpreter prepares foreign-call
bridges before language execution; CPU kernel interpretation generates no machine
code. A replacement backend and distributed execution are outside this roadmap.
GPU execution is not implemented. [Milestone 19](../PLAN.md#milestones) plans
WebGL/WebGPU rendering and WebGPU compute for the browser target, with shader
source produced at compile time.

Darwin cross-compilation and Clang profile-guided optimization are unsupported.
WebAssembly hosts have explicit capability limits. HTTP/3 and WebSocket over
HTTP/2 are not implemented; networking guides define supported protocols.
