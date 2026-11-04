# Public API freeze

The public API of `kernix`, `kernix-core` and `kernix-ops` is frozen at 0.13.0
(tag `v0.13.0`, source `7c11b2165b0cb7b523db4d938a36f1396396a138`).
Existing downstream projects must continue compiling without source edits.

Patch releases fix bugs, improve numerical accuracy and optimize internal
execution. They do not add, remove or rename public items, alter signatures,
trait requirements, feature names/defaults, serialization formats or documented
shape/stride/error contracts. Rust 1.86 and no_std remain supported. Any future
API extension/change requires an explicit separate decision by the maintainer;
it must never be bundled into a performance patch.

CI runs `python tools/check_api.py` against the fixed 0.13.0 baseline with an
explicit patch policy, for all features and no defaults, across all three crates.
Do not advance this baseline with each release: that could hide accumulated
compatibility regressions. This checks source incompatibilities, not an exact
inventory freeze or numerical equivalence. Review must additionally reject public
additions and contract changes; regression tests cover execution semantics.

Floating last bits and execution costs can change within documented tolerances.
Benchmarks must retain accuracy checks, prior-version comparisons and any losses.
