# Kernix 0.14.1 verification

[Measured source e1f2575](https://github.com/moderubias/kernix/commit/e1f2575e9021de6048a68dfe7bc0bb6703e65268) · [Peer results](../benchmarks/README.md) · [Compatibility policy](API-STABILITY.md)

## Audit findings

The 0.14.0 build reproduced three failures before the numerical changes.

- A rank-one matrix with entries `(i + 1) * (j + 1)` at 6 × 6 could return a Jacobi rotation underflow. When a tiny rotation cannot be represented, the update now works in the smaller column's own scale. A stalled subnormal residual can be completed through the null-space basis. The [tests](../crates/kernix-ops/tests/spectral.rs) check reconstruction, orthogonality and independent tiny directions separately.
- CG on a diagonal matrix with two 1e308 entries overflowed its curvature. A single 1e−310 diagonal entry produced an unrepresentable step. Both systems have unit solutions for a matching RHS. The [solver](../crates/kernix-ops/src/sparse/cg.rs) retries only when the ordinary step cannot be represented. Convergence is still verified against the original system.
- The dense softmax path previously specialized only the final axis. Interior axes now traverse flat storage in logical group order. Strided softmax reuses its output to avoid computing each exponential twice. [Group tests](../crates/kernix-ops/tests/softmax_groups.rs) cover underflow, axis order and nonfinite coordinates.

Vulkan initialization also checks whether the target has a compiled Vulkan backend before requesting an instance. A missing backend is reported through the existing error channel.

## Measurements

Both the 0.14.0 tag and the patch were tested against six external libraries, with 58 workloads and 208 observations per version. The [51-workload paired comparison](../benchmarks/peers/0.14.1/versions.md) did not establish a general latency improvement or regression. All exploratory intervals crossed parity. Those workloads include only final-axis softmax.

The separate [interior-axis experiment](../benchmarks/peers/0.14.1/axis/README.md) measured lower latency and one allocation instead of four on the two contiguous fixtures. The result is specific to that shape, layout and host. Every released report includes a CSV and raw samples.

## Local and remote checks before publication

| Check | Result |
|---|---|
| Rust stable on Linux x86-64, workspace | 611 tests passed |
| All features, workspace | 617 tests passed |
| No-default targeted regressions | 22 tests passed |
| External documentation examples | 25 passed, including compile-only GPU setup |
| Harness suites | 14 ordinary and 9 allocation-counting tests passed |
| Python tooling and benchmarks | 10 and 45 tests passed, including all five license passports |
| Formatting, Clippy and rustdoc | Passed, including the two new benchmark examples |
| Rust 1.86 | Workspace and downstream checks passed |
| CPU no-default compile checks | Wasm, i686 Linux and AArch64 Linux passed |
| Vulkan-enabled compile checks | Apple Silicon, Windows x64 MSVC and AArch64 Linux passed |
| Vulkan device checks | Physical Intel ADL GT2 and software Mesa adapter passed |
| Miri | 119 core and 4 bounded wrapper tests passed |
| AddressSanitizer | 92 tests passed |
| Coverage | 9,982 / 11,442 lines, 87.24%, floor 85% |
| Two bounded fuzz targets | Layout and factorization completed 181 seconds apiece without a crash |
| Public compatibility | Existing CPU packages against 0.13.0 and all four against 0.14.0, both feature modes |
| Dependency audit | No known vulnerabilities in either lockfile. Upstream maintenance warnings remain |
| Publication rehearsal | All four packages verified with Cargo's dry-run mode |

Cross-compilation exercises the build only. The Linux timing VM was shared. CPU-only dependency graphs and the production module-size limit are checked by [the modularity guard](../tools/check_modularity.py).
