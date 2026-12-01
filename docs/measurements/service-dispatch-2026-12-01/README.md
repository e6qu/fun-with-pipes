# Complete service dispatch measurements

This report will compare the direct stopping traversal with merged #287 under
[the frozen protocol](../service-dispatch.md). Collection and review are in
progress; no performance gain is established yet.

`runs.json` identifies every executed correctness, measurement and WebAssembly
run selected for preservation, including unsuccessful attempts. The exporter
verifies GitHub's original artifact sizes and hashes, saves complete job logs,
and stores original file bytes once when several files are identical. Its
reader restores the original paths and verifies every byte before recomputing
the decisions. Saved executable files are never executed by the reader.

Native correctness and measurement artifacts are saved in full. For the broad
WASI/browser suite, the selected files concern the new stopping-fold cases;
complete logs and original artifact metadata cover the wider suite. This
selection is not a substitute for the final native production matrix.

Large export and reconstruction run on GitHub runners. Results, hardware,
compiler settings, ratios, memory costs and remaining failures will be added
when the original observations are available. An unsuccessful comparison stays
unsuccessful; an unchanged run is not repeated to seek a passing result.
