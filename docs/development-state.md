# Current work

Updated 2027-01-02. **Active project: list operations on every collection (milestone 13,
third part)**, on branch `collection-operations` from main `2a71ba61`, under the
[frozen contract](measurements/collection-operations.md).

`src/fuse/reads.rs` lets loops read arrays, maps, sets and bytes by position, so the list
between them is not built. Done as well: the missing iterator functions, `array.reverse`,
`array.filter`, `map.filter` and `map.merge-with` in fwp, the peer programs
(`tests/fixtures/collection_peer.*`), the tutorial and the design notes.

Two older weak spots are repaired with it: `array.fold` and `array.map` applied a closure
to each element when the function captured a number. Both now call it directly.

The first measured head, `720178d0`, showed three problems:

| Run | Problem | Repair |
|---|---|---|
| Collection peers, 53270592834 | time against `array.fold` or a loop, limit 1.10: `sum` 1.44 and 1.17, `count` 1.15 on ARM64; `any` 1.34 in one AMD64 session | stages over an array with one number as state become one `array.fold`, whose loop looks up the array once |
| Library suite, 53270595621 | clippy: two types too complex | a named type |
| Compile cost, 53270605094 | 1–4% more time in most of the 64 comparisons, limit 2%; up to 5% more memory: every compile checked the larger library | tests of the library are checked only by `fwp test --std`; 9% less processor time for a one-line program on Apple ARM64, with the same C |

Running time (53270602146) was unchanged and WebAssembly (53270598597) passed for that
head.

**Next:** read the suites for the new head, write the results, and open the PR.

Still through a list, outside the limits: `enumerate`, `reverse`, `scan` and `take-while`
after `array.to-list`, and elements that are arrays, maps or sets themselves.

GitHub removes its Intel Macs during 2027. Two of the nine required jobs run on them.

The local guard works: the computer has more than 64 GiB free. `cargo test` exceeds its
1 GiB memory limit, but one test file at a time, compiled with `rustc --test` against the
built library, does not. Test exactly the committed files: run the formatter before.

## Delivered: deque and priority queue (#305)

[PR #305](https://github.com/e6qu/fun-with-pipes/pull/305) squash-merged on 2027-01-02 as
`2a71ba61`; tested head `a5a27e4c` has the same tree. All nine production jobs (run
53239469057), the documentation audit (53239469017) and WebAssembly (53239468556) passed,
and the complete logs were searched. The checks on main (53251237369, 53251237299)
passed too. The [contract](measurements/queues.md) has the design and the limits.

The modules [`deque`](stdlib.md#deques) and [`priority-queue`](stdlib.md#priority-queues)
are written in fwp, with their tests, on the new primitive `array.truncate`.
`tests/run/queues_model.fwp` compares both with a list and a sorted `set`, and
`tests/queues.rs` checks memory, interrupted work and deliberately wrong versions.

A step requested 64 bytes in the prototype, and the limit is 0. It now requests none. Four
repairs in the compiler did this, and they help other programs too:

| Cause | Repair |
|---|---|
| `Some (x, { … })` built two records, also when it was matched at once | its fields are returned separately (`src/opt/payloads.rs`, `tests/run/variant_payloads.fwp`) |
| A loop built its result record when a field had an owner | such fields are returned separately too (`loop_result`) |
| A loop that uses an outside value kept its whole old state until that value was read, so a queue in it was copied in each step | outside values are read first (`captures_first`) |
| A type with a function inside kept all its records, because a function can hold a socket | only in programs that do this (`nested::observable`) |

Record fields are calculated in the order of their names, not as written. This was so
before; nothing documents it yet, and whether to keep it is undecided.

All limits for the modules are met: [results](measurements/queues-2027-01-02/README.md).

| Check | Run | Result |
|---|---|---|
| Against lists, sorted sets, C, Rust, Swift and Go, at `33e30feb` | 53232396067 | all limits met; 0 bytes for each step |
| Before and after, at `33e30feb` | 53232407026 | unchanged; the HTTP server 1.025 in one AMD64 session, with the same C code |
| Compile cost, at `33e30feb` | 53232410032 | **failed: the HTTP server took 10–12% longer** |
| Compile cost, at `5573e5c1` | 53238486067 | the HTTP server 0–2.0% longer, limit 2%; 58 of 64 comparisons pass, 6 on AMD64 are too noisy |
| WebAssembly; accuracy, library, ownership and golden files, at `33e30feb` | 53232404038, 53232400834 | all jobs pass |

The compile cost came from the new pass: for each type it searched the whole program for
functions that capture sockets. Each pass now finds that once (`resource::Observed`). The
generated C of the HTTP server and the queue programs stayed the same.

Main and the branch share one local build folder. Cargo can then take the library of the
other one as up to date: after building main, touch the sources before a build.

## Delivered: hash maps and sets (#304)

[PR #304](https://github.com/e6qu/fun-with-pipes/pull/304) squash-merged on 2027-01-02 as
`5489b18a`; tested head `321ff76f` has the same tree. All nine production jobs (run
53203998542), the documentation audit (53203998398) and WebAssembly (53203993301) passed,
and the complete logs were searched. The checks on main (53217545960, 53217546151)
passed too.

The modules `hash-map` and `hash-set` are written in fwp, with their tests. The function
that the contract calls `update` is `change`, because `update` is a keyword. `==`, `show`
and `hash` do not accept these maps: they would depend on the order of adding.

A first version took 1.1 times as long as `map` with 1,000 different I64 keys, on Apple
ARM64; the trial's own figure for `map` was too high. The causes were in the compiler, and
their repair helps other programs too:

| Cause | Repair |
|---|---|
| A record pattern that leaves out a field or names a plain one counted every owner up and down | such fields move as well (`src/cgen/field_transfers.rs`) |
| `fold` built a record for each step when its state owns values | the state stays in separate fields (`owned_record_fold_def`) |
| `fn { … } -> fn x -> …`, or a step with an argument such as `n % 100`, built a closure for each call | a call with plain locals as arguments moves past earlier computations (`Opt::apply`) |
| A known callback stayed an indirect call in a function above 40 nodes | such functions are inlined up to 200 nodes (`CALLBACK_INLINE_SIZE`) |

It now takes 0.55 times as long there. Loops still count arrays that they only read up
and down once; borrowing them would save about 15% more.

| Check at `53d8ed16` | Run | Result |
|---|---|---|
| Against `map`, C, Rust, Swift and Go | 53164031619 | [one limit missed: 1,000 I64 keys in one AMD64 session](measurements/hash-maps-2027-01-01/README.md) |
| Before and after | 53164039591 | 0.95–1.02 times the time; the callback service 1–5% faster |
| Compile cost | 53164043368 | unchanged; 3 of 64 comparisons too noisy |
| WebAssembly | 53164035585, 53176566681 | passes at `92ca6853`; before, ARM64 had no compiler, see below |
| Accuracy, library, ownership, loops and golden files | 53164027746 | all jobs pass, Linux ARM64 and AMD64 |

On ARM64 the WebAssembly job could not read the package list of packages.microsoft.com
(HTTP 429), from which nothing is installed. `scripts/update-apt.sh` now removes that list
first, for all three users of the strict update.

The first PR head, `92ca6853`, failed the audit (53176568472) and four of the nine jobs
(53176568484) for one reason: the new tutorial example was not a program in its folder.
It is now `counts.fwp`, and its output is tested.
The second, `bee6df9e` (53190981123, 53190981169), failed the same test: the formatter had
changed that program after the local check, and the tutorial still showed the old text.

Locally all 263 Rust test files were started. 52 fail because this computer has no OpenSSL
headers, no WebAssembly compiler or no explicit compiler setting, and ten exceed the
guard's limits; the jobs on GitHub run them. All others pass.

## Delivered: runtime ownership cost (#303)

[PR #303](https://github.com/e6qu/fun-with-pipes/pull/303) squash-merged on
2027-01-01 as `4411a298`; tested head `a96887a1` has the same tree. All nine
production jobs (run 53129093430), the documentation audit (53129093509) and WebAssembly
(53129093542) passed, and the complete logs were searched. Milestone 12 is complete, with
one limit missed.

| Check at `0365f370` | Run | Result |
|---|---|---|
| Before and after | 53113471022 | [one limit missed: large parser on AMD64](measurements/runtime-ownership-2027-01-01/README.md) |
| Accuracy, library, ownership, loops and golden files | 53113474550 | all jobs pass, Linux ARM64 and AMD64 |
| C, Rust, Swift and Go | 53113485231, 53113488865 | same checksums; trees 3.5–9.4 times C's time, JSON 1.5–2.4 |
| Compile cost | 53113478216 | [unchanged](measurements/runtime-compile-cost-2027-01-01/README.md) |
| WebAssembly | 53113481622 | pass |

On main the audit (53139668587) and all nine jobs (53139668624) passed. GitHub had no
runner for ARM64 `macos` twice; that job ran at the third attempt.

The first final head, `c8e985a0` (run 53118124230), failed in four test files; the audit
and the benchmarks passed. The compiler and the runtime did not need a change:

| Test file | Cause | Repair |
|---|---|---|
| `wide_counts`, `ownership` | expected an address inside a value to find its count, which the contract excludes | check only the start of a value, and that the byte of a later field stays 0 |
| `parser_workspace` | expected no count byte for a node inside a region block | the byte must stay 0, which means "no counted owner" |
| `autodiff_capacity_bounds` | a failing control left `main` while the exit handler still used its stack | six probes keep the scope in static storage; AddressSanitizer confirms the crash and the repair |

The eight changed or related test files pass locally.

Open: starting a process takes 1.01–1.04 times as long in four sessions that are too noisy
to decide (limit 1.02).

## Delivered: comparison of numerical methods (#302)

[PR #302](https://github.com/e6qu/fun-with-pipes/pull/302) squash-merged on
2027-01-01 as `881b359a`; tested head `ccfc14b5` has the same tree. All nine
production jobs (run 53076840610) and the documentation audit (53076840525) passed, and
the complete logs were searched. On main all nine jobs (53092436292) and the audit
(53092436261) passed. Milestone 11 is complete.

| Check | Run | Result |
|---|---|---|
| Accuracy, storage, library, ownership and golden files at `b04b973d` | 53068196354 | all 38 jobs pass, Linux ARM64 and AMD64 |
| C, Rust, Swift, Go and SciPy | 53055594788 | [same bits; 2.4–20 times C's time](measurements/numerical-peers-2027-01-01/README.md) |
| Compile cost | 53066421242 | [at most 0.5% longer](measurements/numerical-peers-compile-cost-2027-01-01/README.md); the first version missed the limit |
| WebAssembly at `8b5fa236` | 53063053412 | pass |

Open: `root.newton` requests 64 bytes for each evaluation against a limit of 0, and
`ode.stiff` 19,674 bytes for each step with 10 variables against 8,960, because calling
a function with `Dual` numbers boxes its argument and its result. A gradient takes
155–260 times as long as its function.

## Delivered: differential equations (#301)

[PR #301](https://github.com/e6qu/fun-with-pipes/pull/301) squash-merged on
2027-01-01 as `5c5ee6e7`; tested head `5cb7d1e1` has the same tree. All nine
production jobs (run 53056489966) and the documentation audit (53056489844) passed, and
the complete logs were searched. On main all nine jobs (53076814849) and the
audit (53076814867) passed.

| Check | Run | Result |
|---|---|---|
| Accuracy, storage, library, ownership and golden files | 53013940065 | all 38 jobs pass, Linux ARM64 and AMD64 |
| WebAssembly | 53035139709 | pass |
| Import time | 53035136212 | `linear` and `sparse` at most 1.009 times main; `ode` adds 169–175 ms |
| Compile cost | 53056487803 | at most 1.0% longer for the four applications |

## Delivered: roots, optimizers and curve fitting (#300)

[PR #300](https://github.com/e6qu/fun-with-pipes/pull/300) squash-merged on
2027-01-01 as `5ac3b7b5`; tested head `8024cf88` has the same tree. All nine
production jobs (run 53040101107) and the documentation audit (53040101122) passed, and
the complete logs were searched.

| Check | Run | Result |
|---|---|---|
| Accuracy, storage, library, ownership and golden files | 53013940065 | all 38 jobs pass, Linux ARM64 and AMD64 |
| WebAssembly | 53029339918 | pass |
| Compile cost at `021cf529` | 53036047915 | missed once: word frequency takes 2.004% longer in one of four sessions, against 2% |
| Compile cost at `8024cf88` | 53040326837 | at most 1.6% longer |

## Delivered: interpolation and integrals (#299)

[PR #299](https://github.com/e6qu/fun-with-pipes/pull/299) squash-merged on
2026-12-31 as `cf30e7b7`; tested head `04949d69` has the same tree. All nine
production jobs (run 53006406922) and the documentation audit (53006406955) passed, and
the complete logs were searched. The job `macos_ownership (macos-15)` passed at the
second attempt; GitHub had no ARM64 Mac for the first. On main the
audit (53035922782) passed. In run 53035922860 one Intel Mac could not reach Rust's
download server, and its tests of encryption failed without OpenSSL; its second attempt
passed.

| Check | Run | Result |
|---|---|---|
| Accuracy, storage, library, ownership and golden files at `c29265c5` | 52997638919 | all 38 jobs pass, Linux ARM64 and AMD64 |
| Compile cost at `a878c1a4` | 52984619537 | missed: HTTP takes 5.0–6.4% longer |
| Compile cost at `c29265c5` | 52997661485 | [met](measurements/numerical-compile-cost-2026-12-31/README.md): HTTP takes 22–24% less time than on main before |
| WebAssembly at `c29265c5` | 52997684686 | pass |

The module `real` has the traits and helpers that `linear`, `sparse` and `fourier`
repeated. `linear` keeps its own calculation of a vector's length, which rounds
differently from the one in `real`.

## Delivered: sparse matrices and peer comparisons (#298)

[PR #298](https://github.com/e6qu/fun-with-pipes/pull/298) squash-merged on
2026-12-31 as `7c71a737`; tested head `833b7a85` has the same tree. All nine
production jobs (run 52918233335) and the documentation audit (52918233352) passed,
and the complete logs were searched. On main all nine jobs (52933239729) and the audit
(52933239629) passed.

`lib/sparse.fwp` has products, conjugate gradients and GMRES, and the old `cg` is
deleted. The [frozen contract](measurements/linear-algebra.md#part-d-sparse) has all
results.

| Check | Run | Result |
|---|---|---|
| Accuracy, storage, workers, library, ownership and golden files at `4eb2c20e` | 52912188317 | all 36 jobs pass, Linux ARM64 and AMD64 |
| Derivatives and undefined numbers, library tests at `b3b7038b` | 52915806210 | all 36 jobs pass; 413 library tests |
| WebAssembly at `42260488` | 52914996439 | pass |
| C, Rust, Swift, Go, LAPACK and FFTW at `42260488` | 52914983259 | [same results; times and storage](measurements/linear-peers-2026-12-31/README.md) |
| Compile cost at `4eb2c20e` | 52912237777 | [within limits](measurements/sparse-compile-cost-2026-12-31/README.md) for the applications where it qualifies |

Open: `sparse.apply` takes 2.3–4.4 times as long as C, and transforms 1.6–2.9 times. In
the generated C, the loop of `sparse.apply` copies its 11 state values for every element,
also those that never change. Whether that causes the gap is not measured.

## Delivered: Fourier transforms (#297)

[PR #297](https://github.com/e6qu/fun-with-pipes/pull/297) squash-merged on
2026-12-31 as `04cd6d4a`; tested head `de0016c0` has the same tree. All nine
production jobs (run 52888403029, second attempt: GitHub had no ARM64 Mac for one job
before) and the documentation audit (52888403057) passed, and the complete logs were
searched. On main all nine jobs (52906992027) and the audit (52906991989) passed.

| Check | Run | Result |
|---|---|---|
| Accuracy, storage, library, ownership and golden files at `7e84364e` | 52881984085 | all pass, Linux ARM64 and AMD64 |
| WebAssembly at `7e84364e` | 52885947783 | pass |
| Time against C at `7e84364e` | 52885951599 | 1.93–2.64 times C; no target |
| Compile cost at `f2a540a7` | 52871813164 | [within limits](measurements/fourier-compile-cost-2026-12-31/README.md) where it qualifies; the compiler has not changed since |

## Delivered: eigenvalues and singular values (#296)

[PR #296](https://github.com/e6qu/fun-with-pipes/pull/296) squash-merged on
2026-12-31 as `56526c03`; tested head `2c5e6647` has the same tree. All nine
production jobs (run 52840987812) and the documentation audit (52840987861) passed,
and the complete logs were searched. On main all nine jobs (52867557546) and
the audit (52867557356) passed.

| Check | Run | Result |
|---|---|---|
| Accuracy, storage, library and ownership at `08d6adcd` | 52833120482 | pass, with every size in the interpreter |
| WebAssembly at `2c5e6647` | 52840984817 | pass |
| Compile cost at `08d6adcd` | 52833171493 | [one of 64 comparisons over its limit](measurements/eigenvalues-compile-cost-2026-12-30/README.md): 2.1% against 2% |
| QR time and time to import `linear` at `08d6adcd` | 52833146039 | QR as in part A; importing takes 73–77 ms |

## Delivered: matrix factorizations in fwp (#295)

[PR #295](https://github.com/e6qu/fun-with-pipes/pull/295) squash-merged on
2026-12-30 as `913126ca`; tested head `6bb7d403` has the same tree. All nine
production jobs (run 52754600601) and the documentation audit (52754600743) passed,
and the complete logs were searched. On main all nine jobs (52779849314, second
attempt: GitHub had no ARM64 Mac for two jobs before) and the audit (52779849311)
passed.

`lib/linear.fwp` has LU, Cholesky, QR, least squares and the inverse. The maintainer
decided on 2026-12-30 to delete the old `solve`, `determinant`, `inverse`, `cholesky`
and `qr` although some times miss the
[limit](measurements/linear-algebra.md#results-so-far).

| Part | State at `1e7bc73d` |
|---|---|
| LU, determinant, inverse time (run 52612009860) | within the limit, except size 8 on ARM64: 1.96, 2.19 and 1.23 times C |
| Cholesky time (same run) | within the limit at 64 and 256; size 8 takes 1.24 times C on ARM64 and 1.60 on AMD64 |
| QR time (same run) | within the limit at 256, and at 64 on ARM64 (AMD64: 1.48); size 8 takes 2.60 times C on ARM64 and 2.05 on AMD64 |
| Tests, accuracy, derivatives and storage without the old copies, at `899557a1` (run 52733321705) | all 26 jobs pass, with every size in the interpreter too; every measured quantity is within its limit |
| WebAssembly at `14c6764f` (run 52748232029) | all pass, with the same bits as a separate C program |
| Compile cost at `899557a1` (run 52733807857) | [within limits](measurements/linear-compile-cost-2026-12-30/README.md) |
| Time to import `linear` at `14c6764f` (run 52748227511) | 11–12 ms |

## Delivered: statistics and faster numeric loops (#294)

[PR #294](https://github.com/e6qu/fun-with-pipes/pull/294) squash-merged on
2026-12-29 as `cef215c5`; tested head `02fd5a96` has the same tree. It completes
milestone 9. All nine production jobs (run 52440338233, fifth attempt: GitHub had no
ARM64 Mac for the ownership job before) and the documentation audit (52440338125)
passed, and the complete logs were searched. On main all nine jobs (52469979174) and
the audit (52469979160) passed at the first attempt.

| Check at `a6cce346` | Run | Result |
|---|---|---|
| Accuracy, engine agreement, storage, golden, library, ownership and loop tests | 52435237264 | pass on Linux ARM64/AMD64 |
| Same results in WebAssembly, in Node and the playground | 52435245021 | pass on Linux ARM64/AMD64 |
| Four workloads against C, Rust, Swift and Go | 52435241030 | [same results; 1.01–2.28 times C's time](measurements/science-peers-2026-12-29/README.md) |
| Compile cost against `e5ab8778` | 52435249139 | [within limits](measurements/stats-compile-cost-2026-12-29/README.md); word counting does not qualify on AMD64 |

After `a6cce346` only documents and the position of one `mod` line changed.

Open: shuffling takes about twice C's time and normal samples 1.5–1.7 times. The
cause is not established; do not repeat the unchanged measurement.

## Delivered: special functions and distributions (#293)

[PR #293](https://github.com/e6qu/fun-with-pipes/pull/293) squash-merged on
2026-12-28 as `e5ab8778`; tested head `97ab07d5` has the same tree. All nine
production jobs (run 52343162374, seventh attempt: GitHub had no ARM64 Mac for the
ownership job before) and the documentation audit (52343162077) passed. Compile
cost is [within limits](measurements/special-compile-cost-2026-12-28/README.md).

It also repairs standard input in both engines: a program reading from a pipe that
does not block stopped at the first pause and reported success. Both now wait, and a
failed read stops the program. `tests/standard_input.rs` covers this.

On main, the documentation audit passed (52405673850). In CI run 52405673844 every job
passed except ARM64 macOS, which got no machine in two attempts; #294's run on main
covers the same job.

## Delivered: loop values without heap storage (#292)

[PR #292](https://github.com/e6qu/fun-with-pipes/pull/292) squash-merged on
2026-12-28 as `328eabe6`; tested head `4fee0589` has the same tree. All nine
production jobs (run 52248792390, third attempt: GitHub twice had no runner for one
macOS job) and the documentation audit (52248792360) passed. PRNG loops now
request 0, 8 and 8 bytes per element for summing, filling and shuffling, results
included ([design](design.md#loop-values-without-heap-records)). Compile cost is
[met](measurements/loop-storage-compile-cost-2026-12-28/README.md).

On main, the documentation audit passed (52289467069). In CI run 52289467219
every job passed except ARM64 macOS, which GitHub twice failed to start for lack of
runners. It is requested again; the same tree passed that job before the merge.

## Delivered: seeded PRNGs (#291)

[PR #291](https://github.com/e6qu/fun-with-pipes/pull/291) squash-merged as
`bcce8c2e`; tested head `f3effc02` has the same tree. It adds library modules read
only when imported, F64/F32 bit access and `lib/prng.fwp`. All nine production jobs
and the documentation audit pass at the tested head and on main (CI run
52219855270, audit 52219855233). [Compile cost](measurements/science-compile-cost-2026-12-28/README.md)
is met. The Philox4x32-10 rules were checked with a separate Python version: it
reproduces all three published Random123 vectors.

## Delivered: zero-cost foundations (#290)

[PR #290](https://github.com/e6qu/fun-with-pipes/pull/290) squash-merged on
2026-12-27 as `875585be`. Tested head `2b624c3e` and the merge have the same tree.
All nine production jobs (run 52148774562) and the documentation audit
(52148774430) passed, and the complete logs were searched. On main, the audit
passed; in CI run 52167427055 GitHub never started the ARM64 macOS ownership job
for lack of runners, so that job must be rerun.

| Change | Before | After |
|---|---|---|
| `vector.zip-with`, `add`, `sub` | two lists, a zipped list, an array | one result array |
| `dot` | three lists and an array | one loop; no allocation for inline numbers |
| `matrix.apply`, general `matmul` | lists of rows and columns | result array plus row/column slices |
| `transpose` | list of rows, transposed list, flat list | one result array |
| `maximum`, `minimum` | sort, then take an end | one pass |
| `FWP_SEED` | seeds 2 and 3 gave the same stream | each U64 seed has its own stream |
| Array runtime | three families, one of them used | one family |
| Base64 | two encoders in each engine | one in each engine |

Intended behavior changes: seeded programs print different random values;
`FWP_SEED` accepts decimal digits only; `transpose` and general `matmul` trap when
a ragged matrix has less data than its shape (they previously returned data that
did not match the shape); `matrix.dot-list` and `matrix.row-products` are gone.
Element values, evaluation order and other traps must stay the same.

No local check can run: the guard requires 64 GiB free disk and this computer has
27 GiB. The limit was not raised or bypassed. Every check runs on GitHub.

Focused checks at `d3b0fbee`, on Linux ARM64 and AMD64 unless noted:

| Suite | Run | Result |
|---|---|---|
| `language` | 52129163380 (AMD64 only) | pass; 68 tests, no compiler warning |
| `matrix-checks` | 52129163602 | pass |
| `scalar-array-checks` | 52129163341 | pass |
| `library`, with the primitive inventory | 52129163369 | pass |
| `lexical-bindings` | 52129163808 (ARM64) | array fusion passes; formatting and one golden file fail |

The two failures were source layout in `lib/numeric.fwp` and a wrongly written
expected output for `tests/run/array_zip.fwp`; both engines printed the same
text. Both are repaired. The `source-format` suite had formatted only Rust; it
now formats fwp source as well. The documentation audit then found two outdated
test counts, one per run, because it stopped at its first failure. It now runs
every check and still fails if any does; trial run 52136591785 passes all 81
steps.

Those focused golden runs used `FWP_NO_OPT=1`. The first optimized run, on Linux
AMD64 at `960e1d8a`, exposed an older bug: GCC removed `fabs` after `0.0 / 0.0`,
so native F32/F64 `abs` kept the NaN's sign bit and `maximum` skipped it, unlike
the interpreter. `abs` now clears the bit directly, as the other float formats
already did.

The new seed test then showed that no native program could use `random.u64` or
`random.f64`: they had no ownership contract, and no test built one. Both now have
one, and the inventory rejects any primitive without a contract.
No timing was measured and no speed claim is made.

The user chose this order on 2026-12-20, together with two scope decisions:
fwp's own numerical kernels with no BLAS/LAPACK binding, and WebGL/WebGPU
rendering plus WebGPU compute, which replaces the earlier GPU exclusion. Go
joins C, Rust and Swift as a peer. The earlier candidate, omitting count lookups
for values without count metadata, now belongs to milestone 12; its
[caller counts](measurements/lookup-callers-2026-11-30/README.md) do not predict
a speedup. Do not continue the five inconclusive #288 comparisons as another
micro-optimization sequence, and do not rerun unchanged timings.

## Delivered: service dispatch (#288)

The repository owner squash-merged #288 on 2026-12-01 as `69e01f81`. Tested head
`7d552db9` and the merge have the same tree; the subject is one line with no
body. All nine production jobs, documentation and the complete-log/native-artifact
audit pass at the tested head, and both post-merge runs on main pass.
[The receipts](development-receipts-2026-12-01.md#pr-288-delivery) record run,
job and artifact identities, and preserve the complete pre-delivery handoff with
its focused checks and unsuccessful runs.

The [readable result](measurements/service-dispatch-2026-12-01/README.md)
compares candidate `83e03db3` with merged #287 (`f1e050e8`) under the
[frozen protocol](measurements/service-dispatch.md):

| Comparison | Outcome |
|---|---|
| Sixteen 4,096-message service timings | All pass the 25% target: 53–76% less time on ARM64, 59–78% on AMD64 |
| Sixteen 64-message service timings | Fifteen pass; AMD64 session 2 cancellation fails copy qualification (3.15% against 2%) |
| HTTP timings | Four ARM64 comparisons fail copy qualification; no HTTP gain or ARM64 non-regression is claimed |
| Process RSS, managed storage, compiler cost | All forty RSS, all managed-storage and all 64 compiler comparisons pass |
| Full delivery against peers | 5.82–6.47× C, 5.19–5.57× Rust and 1.37–1.67× Swift time |

Combined performance acceptance therefore remains open. The five failed
qualifications stay recorded as failures; later measurements do not pass them
retroactively. Peer programs use different queue layouts and synchronization,
so the ratios are not an isolated ARC cost.

The same PR delivers the retained direct-caller evidence that
[#287](development-receipts-2026-12-01.md#merged-collector-and-remaining-acceptance)
left pending. Its documentation gate reconstructs that evidence on a runner.

## Open acceptance

Earlier results remain historical facts; no threshold is relaxed. The
[unmet comparisons](measurements/unmet-comparisons.md) keep their original
outcomes and do not require repeating old experiments.

- **Memory.** Four original process-RSS limits from #279 miss 5%. The
  [416 corrected charged-memory executions](measurements/charged-memory-2026-11-28/README.md)
  pass coarse and fail fine calibration; no service host/case qualifies for a
  fine gate. Do not keep changing that observer to seek qualification.
- **Timing.** Steps 1–3, 6 and 7 retain noisy or unmet original comparisons,
  mostly on AMD64. Step 8 adds the five #288 qualifications above.
- **Peers.** The largest ARM64 local-derivative case still takes 2.47× C and
  4.98× Rust time in its [single-session comparison](measurements/loop-array-peers-2026-11-08/README.md).

## Roadmap status

`Implemented` steps are delivered with the unmet targets listed under Remaining;
no further work on them is planned.

| Step | Status | Delivered | Remaining |
|---|---|---|---|
| 1 | Implemented | #270 docs and fresh F64 stores | Original AMD timing acceptance |
| 2 | Implemented | #271 captured maps and empty-owner transfer | Original noisy timing acceptance |
| 3 | Implemented | #272 structured gradients and known callbacks | Original AMD timing acceptance |
| 4 | Verified | #273 ownership/peer comparisons and parser cleanup; all gates | Recorded comparison limits apply |
| 5 | Verified | #274 applications, compiler reports/growth, HTTP load; all gates | Recorded observation limits apply |
| 6 | Implemented | #275 borrowed types; application speed/memory targets; all gates | Four noisy growth comparisons |
| 7 | Implemented | #276 nested lifetime borrowing, gains, diagnosis; all gates | Original noisy/RSS acceptance |
| 8 | Implemented | #279 constructed-value proof; #280–283 diagnostics; #284 last-owner release; #285 cleanup controls; #286 helper census; #287 caller attribution; #288 direct stopping folds; all gates | Four original RSS limits; five unqualified #288 small/HTTP comparisons |
| 9 | Implemented | #291 PRNGs; #292 loops without heap storage; #293 special functions and distributions; #294 statistics, peers and tutorial; all gates | Unqualified peer and word-counting comparisons |
| 10 | Implemented | #295 factorizations; #296 eigenvalues and singular values; #297 Fourier transforms; #298 sparse matrices and peers; all gates | Time limits for small matrices |
| 11 | Implemented | #299 interpolation and integrals; #300 roots and optimizers; #301 differential equations; #302 peers and tutorials; all gates | Storage of `root.newton` and `ode.stiff` |
| 12 | In progress | Frozen contract | Wider comparison; counts at a fixed place |
| 13 | Pending | Nothing | Hash collections, text, encodings, dates and exact numbers |
| 14 | Pending | Nothing | Parallel user computation with worker-independent results |
| 15 | Pending | Nothing | Bayesian models, samplers, filters and diagnostics |
| 16 | Pending | Nothing | Tree search, nearest-neighbor indexes and statistical learning |
| 17 | Pending | Nothing | Astronomy and finance kits |
| 18 | Pending | Nothing | Charts as data with SVG, PNG and canvas output |
| 19 | Pending | Nothing | WebGL/WebGPU rendering and GPU tensor kernels |
| 20 | Pending | Nothing | Language and tooling changes demonstrated by milestones 9–19 |

## Historical receipts and preservation

[The December 1 receipts](development-receipts-2026-12-01.md) preserve #287–288
delivery and the handoff that preceded this one. [November 30 receipts](development-receipts-2026-11-30.md)
retain #283–286; [November 29 receipts](development-receipts-2026-11-29.md)
retain #281–282; [November 28 receipts](development-receipts-2026-11-28.md)
retain #277–280. Old next actions are historical; this file is the live handoff.
[Delivery history](roadmap-history.md) and [measurement records](measurements/README.md)
retain original contracts and observations.

On 2026-12-27 the user had the old worktrees and stashes on their computer
removed. Local branches remain.
