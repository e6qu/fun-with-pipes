# Expansion survey, 2026-12-20

This survey supports [milestones 9–20](../PLAN.md#milestones). It records where
fwp stood on 2026-12-20, at main `69e01f81`, against C, Rust, Swift and Go: what
is slow and why, what the standard library lacks, and which language and tool
limits get in the way. It is a reading of the repository, not a new measurement.
Every number below was measured earlier, at the revision named in its report.

The user made three scope decisions from it:

| Decision | Choice |
|---|---|
| GPU | Add WebGL/WebGPU rendering **and** WebGPU compute. This replaces the earlier exclusion of GPU execution. |
| Numerical core | fwp's own kernels, in fwp and the C runtime. No BLAS/LAPACK binding. |
| First project | Science foundations: random generators, distributions, special functions and statistics. |

Go joins C, Rust and Swift as a comparison peer. No Go program exists in `bench/`
yet; each milestone adds Go peers for the workloads it measures.

## Where time goes

A ratio is fwp time divided by peer time, so 2× means twice the peer's time.

| Workload | fwp against peers | Recorded cause |
|---|---|---|
| Checked integer loops | 0.80–1.00× C, 0.95–1.05× Rust ([report](measurements/loop-array-peers-2026-11-08/README.md)) | None needed; at parity |
| Large F64 array map/fold | 0.64–0.74× C on ARM64 (same report) | Faster than the C peer; AMD64 controls fail |
| Empty arrays | 1.28× C, 1.82× Rust on ARM64 (same report) | Not established |
| Local derivatives, 129×199 | 2.47× C, 4.98× Rust on ARM64 (same report) | A new immutable array per update; peers reuse two buffers |
| Word frequency, 65,536 words | 2.49–3.04× C, 1.91–1.99× Rust ([report](measurements/wordfreq-current.md)) | Not established |
| Recursive parser | 5.7–9.4× C, 5.2–8.6× Rust ([report](measurements/parser-workspace.md)) | fwp owns token strings and a linked token list; peers borrow input slices |
| Queued service, 4,096 messages | 5.82–6.47× C, 5.19–5.57× Rust, 1.37–1.67× Swift ([report](measurements/service-dispatch-2026-12-01/README.md)) | Ownership work, with different queue layouts in each peer |
| HTTP server | No peer comparison; about one core serves 8,600–21,500 replies per second at 8–64 connections, depending on the host ([report](measurements/application-compiler-load-2026-11-10/README.md)) | Not attributed |

Three properties of the runtime, read from its source, explain most ownership cost:

- **Counts live outside objects.** `fwp_rc_slot` in `runtime/fwp_rt_heap.c`
  finds a one-byte count through a range check, a per-chunk metadata load, a type
  branch, a reciprocal multiply and a bounds check. Before #288 this lookup was
  16.5–18.6% of ARM64 and 23.7–25.4% of AMD64
  [service leaf samples](measurements/service-cpu-current-2026-11-29/README.md).
  Release and duplicate calls are 72–76% of
  [those lookups](measurements/lookup-callers-2026-11-30/README.md).
- **Maps and sets are sorted arrays.** Lookup is a binary search; insert and
  remove move the tail with `memmove` (`runtime/fwp_rt_prims.c`), so each costs
  time proportional to the map's size. There is no hash map.
- **Tasks share one OS thread.** Native tasks are green threads
  ([concurrency](concurrency.md#runtime)). Only tensor kernels under
  `CpuParallel n` use several cores.

Past work shows a pattern. Removing a whole class of operations paid off:
#276 and #288 cut qualified service time by 16–21% and 53–78%. Savings below 5%
were repeatedly lost in timing noise; the
[unmet comparisons](measurements/unmet-comparisons.md) list more than twenty
such attempts. New performance projects should therefore target a structure, not a
single call site.

Compilation has two fixed costs. The compiler front end takes 263–313 ms on the
smallest inputs because the bundled library is parsed and checked on every
start, and type checking is 57–69% of fwp time on the largest inputs
([report](measurements/application-compiler-load-2026-11-10/README.md)). The C
compiler then dominates: the HTTP application takes 23–31 s in GCC and contains
one function with a 66.8 KB stack frame, with
[no recorded cause](measurements/service-dispatch-2026-12-01/README.md#compiler-and-native-code-costs).
A larger standard library raises the first cost for every program unless library
checking is separated from user code.

Coverage gaps in the measurements themselves: no Go peer, no multi-core
workload, no HTTP peer, no isolated startup time, and no benchmark for JSON,
string building or allocation-heavy trees.

## What the standard library has and lacks

The library is 28 files and about 10,000 lines in `lib/`. Services are its
strongest area: HTTP/1.1 and HTTP/2, WebSocket, REST with OpenAPI, gRPC, MCP,
TLS, JSON and CSV. Numerical code has size-typed vectors and matrices, complex
numbers, forward and reverse differentiation, lazy tensor kernels, SIMD lanes and
float formats from F16 to F128.

| Area | Present today | Missing |
|---|---|---|
| Random numbers | Global `random.u64` and `random.f64` | Generator values with explicit seeds, independent streams, ranges, shuffle, sampling |
| Probability and statistics | None | Distributions, special functions, descriptive statistics, tests, regression |
| Linear algebra | LU, determinant, inverse, Cholesky, QR and least squares for F32, F64, F128 and derivatives; F64 conjugate gradient ([numerics](numerics.md#dense-matrices)) | Eigenvalues, SVD, sparse matrices |
| Transforms and calculus | Autodiff | FFT, interpolation, quadrature, ODE solvers, root finding, optimizers |
| Inference and search | None | Bayesian models, MCMC, filters, SAT solver, tree search, nearest-neighbor indexes |
| Collections | List, lazy iterator, array, ordered map/set, bytes | Hash map/set, deque, priority queue; many array, map and iterator operations that lists have |
| Text | UTF-8 strings indexed by scalar; ASCII-only case change; `format` with bare `{}` | String views and builders, regex, Unicode case/normalization, width/precision/radix formatting |
| Exact numbers | Integers to 128 bits | Big integers, decimals, rationals |
| Time | Monotonic and Unix clocks as `Duration` | Calendar dates, time zones, parsing and formatting, astronomical time scales |
| Encodings and digests | FNV-1a `hash`; private SHA-1, base64 and CRC32 | Public base64/hex, SHA-2, HMAC, a secure random source |
| Files and processes | Whole-file reads, directory walk, wait-and-collect process calls | Streaming reads, seek, temporary files, process pipes and signals |
| Concurrency | Tasks, deadlines, scopes, bounded and weak channels | Select over channels, parallel execution of user code |
| Graphics | None | Charts, image output, canvas, WebGL, WebGPU |

None of these gaps was recorded as a deliberate exclusion, apart from GPU
execution, which the first decision above now reverses.

## Language and tooling limits

The language already has traits with constraints, higher-kinded traits, derived
traits, row-typed records, type-level sizes, exhaustive matching, hygienic macros,
compile-time evaluation, wrapping/saturating/checked arithmetic and a C interface.
The tools include a formatter, linter, language server, REPL, notebook, interpreter
debugger, disassembler, compile-phase profile and browser playground.

Candidates for change, each to be justified by a program in a milestone before
any syntax is added:

| Candidate | Current state | Expected benefit |
|---|---|---|
| Separate library checking | Bundled library checked on every start | Shorter edit-run loop as the library grows |
| Packages and optional modules | No manifest or dependency management | Large libraries without a larger default program |
| String interpolation and format specifiers | `format "{}"` only; a count mismatch traps | Readable numeric output; mismatch found at compile time |
| Richer diagnostics | Message, span and notes; no codes, secondary labels or fixes | Faster repair of type and ownership errors |
| Test and benchmark helpers | `test "name" = Bool` only | Failure messages, property tests, timing in the language |
| Editor support | Language server; no syntax grammar or packaged extension | Highlighting and setup without manual steps |
| User-defined effects and handlers | Fixed effect set | Library-defined capabilities such as a seeded random stream |
| Dynamic dispatch | Specialization only | Heterogeneous collections such as mixed chart marks |
| Parallel user code | One OS thread | Monte Carlo, tree search and data processing on all cores |
| Unchecked or proved-in-range indexing | `array.get` returns `Option` | Inner numeric loops without a branch per element |
| Layout control | `repr(C)` only | Packed and aligned records for kernels and GPU buffers |
| Native debugging and profiling | Interpreter debugger; no sampling profiler | Finding hot paths in optimized programs |

Existing rules still apply: prefer compiler-internal ownership over new syntax,
keep pipes and single-argument functions, and exclude JIT. WebGPU compute must
therefore produce its shader source at compile time, not during execution.
