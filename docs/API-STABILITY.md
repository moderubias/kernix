# API compatibility

The compatibility floor for kernix, kernix-core and kernix-ops is 0.13.0
(tag v0.13.0, source 7c11b2165b0cb7b523db4d938a36f1396396a138).
Existing downstream code must continue compiling without source edits.
The approved 0.14 minor release adds spectral and sparse solvers and an
optional Vulkan backend. Existing features and defaults are unchanged.

Patch releases preserve every public item, signature, trait requirement,
feature, default, serialization format and documented shape, stride and
error contract. The CPU crates retain Rust 1.86 and no_std with alloc.
A public addition requires a separate minor release decision.

CI runs python tools/check_api.py with a patch compatibility policy, both
all features and no defaults. The three pre-existing crates keep their
0.13.0 baseline. kernix-vulkan first ships in 0.14.0 and cannot be compared
against 0.13. All four packages also have a separate v0.14.0 baseline.
Both baselines are checked for every patch. Source compatibility checks complement explicit
review of public additions and numerical behavior.

## Module boundaries

Use kernix-core for shape, layout, storage and device contracts. kernix-ops
implements CPU algorithms over those contracts. kernix-vulkan implements the
same device and matrix traits. kernix re-exports these capabilities and owns
the recording, training and checkpoint layers. Users can select only the
lower layers or enable the Vulkan feature explicitly.

Production Rust modules have one responsibility and a 400-line maximum.
CI checks this limit, crate dependency direction and actual default and
no-default CPU graphs. The limit is a review boundary. Code size, dependency
compilation and runtime memory are separate measurements. Moving functions
between files does not by itself make a program faster.

Floating last bits and execution costs can change within documented tolerances.
Retain accuracy checks, comparable measurements and regressions.
