# First child-cleanup validation and setup repairs

Source `2d5bbf73e24120598936d7d76fb5a947d163bf2d`, tag
`roadmap/proved-free-measure-child-cleanup-2026-11-30`, implements the frozen
[structural/weak-metadata proof](../child-cleanup-last-owner.md).
These initial failures are retained; no timing acceptance is claimed.

[Focused run 46393221712](https://github.com/e6qu/fun-with-pipes/actions/runs/46393221712),
job `141760612849`, passes all three type-proof tests, the expanded O1/O2 native
alias/count/free-order/reuse probe, actual WASI allocator/count-table checks,
and all twelve `arc_execution` / `ad_tape_scopes` physical-release tests.
The added WASI weak/task test fails before running its fixtures because the
focused workflow lacks Asyncify: `required Asyncify toolchain unavailable`.
The repair installs Node 24 and binaryen using the same setup as production;
the required test remains mandatory.

[Comparison run 46393230205](https://github.com/e6qu/fun-with-pipes/actions/runs/46393230205),
AMD64 job `141760648170` and ARM64 job `141760648227`, builds both compilers
successfully. Both collectors stop after C emission because the reference-source
check still selects the pre-#284 census archive. The new extension correctly uses
merged #284 as its reference, so those C sources differ. The repair chooses the
new current-source census for this extension and preserves the old archive for
the historical experiment. No ordinary timing, observed case or counterfactual
runs before these assertions. Retrying the corrected collector is not repeating
unchanged timing to obtain qualification.

The three complete job logs are retained here as compressed text. Neither
repair changes production code, proof boundaries, workloads or acceptance limits.
All final exact-head production/documentation/log gates remain required.
