# Kernix 0.14.0 verification

Selected library source: [81ec5ea](https://github.com/moderubias/kernix/commit/81ec5eac3f445e0fcc52c879c7368f11df0a5bdf).
A later documentation commit retains the evidence. See the [API guide](API-0.14.md),
[compatibility policy](API-STABILITY.md) and [release measurements](../benchmarks/release-0.14.0/README.md).

## Scope

The three CPU packages retain their original public paths, trait bounds and
default features. kernix-vulkan is a separate package behind the optional
kernix/vulkan feature. The module check inspects the actual normal dependency
graphs for default and no-default builds. It also checks dependency direction
and a 400-line maximum for Rust production modules. No source split alone
is counted as a speed improvement.

The spectral API includes thin one-sided Jacobi SVD and real symmetric
eigendecomposition. The selected symmetric implementation uses a Householder
reduction with implicit shifted QL for ordinary inputs of size three and up.
Tiny and extreme-range cases retain the cyclic path. The solver tests cover
zero columns, repeated values, scale extremes, strided views, reconstruction,
orthogonality and independent nalgebra comparisons. Sparse CG verifies a true
residual before reporting convergence and exposes iteration-limit results.
The API guide documents layout, memory and domain restrictions.

## Pre-publication checks

| Check | Result |
|---|---|
| Locked stable Linux workspace tests, including doctests | 604 passed |
| Locked stable all features, including doctests | 610 passed |
| New downstream documentation examples plus existing examples | 22 passed |
| No-default ordered solves, contractions, CG and spectral suite | 15 passed |
| Harness and serial allocation-counting tests | 14 and 9 passed |
| Python tool and benchmark suites | 9 and 40 passed |
| rustfmt, Clippy with warnings denied, rustdoc with warnings denied | Passed |
| Rust 1.86 workspace and downstream consumer | Passed |
| CPU no-default compile and ergonomics checks | wasm32, i686 and aarch64 Linux targets passed |
| Vulkan-enabled cross-checks | Apple Silicon, Windows x64 MSVC and aarch64 Linux passed |
| Vulkan device checks | Intel ADL GT2 hardware and Mesa software adapter passed |
| Miri | 119 core tests and 4 bounded native-wrapper tests passed |
| AddressSanitizer | 85 tests passed, including solver and gradient tests |
| LLVM coverage | 9,837 of 11,306 library lines, 87.01%, floor 85% |
| cargo-semver-checks 0.51.0 against v0.13.0 | All three existing packages passed in both feature modes |
| cargo-audit | No vulnerabilities in either lockfile. The upstream paste maintenance warning remains |
| Packaging | Dry-run verification of all four packages. An external Rust 1.86 project used unpacked .crate files for CPU and Vulkan-enabled checks |

Counts describe checks on Linux and separate Intel GPU testing. A cross-check
does not exercise another operating system's runtime. Neither passing tests nor
a clean vulnerability scan guarantees the absence of defects.

## Performance

[All paired results](../benchmarks/release-0.14.0/comparison.tsv) include
regressions. [Bootstrap intervals](../benchmarks/release-0.14.0/intervals.tsv)
resample paired processes. Results from the shared Linux host should not be
treated as portable dispatch thresholds.

The new spectral probes used fewer allocations and lower peak requested
memory than nalgebra on the 24-square fixture. nalgebra was faster. CSR
matvec_into required no allocations on a 2048-square tridiagonal matrix.
GPU results depend on transfer and synchronization costs. The default CPU
path never changes devices implicitly.

For the selected source, 23 of the 51 paired intervals favored Kernix 0.14
over 0.13.1. The 256-square f64 product and 256×64 f64 softmax were slower in
the primary comparison. [Follow-up intervals](../benchmarks/release-0.14.0/confirm.tsv)
on a different logical core crossed one. There were no increases in the
measured Rust allocation count or peak additional requested bytes.

| f64 workload | Median change in paired time | Peak bytes before → after |
|---|---:|---:|
| Thin QR 256×64 | −36.9% | 426496 → 295424 |
| Pivoted QR 256×64 | −40.2% | 559104 → 296960 |
| LU solve, prepared 256×256 factor, 64 RHS | −62.9% | 262144 → 131072 |
| Shared backward 64×32 | −68.5% | 49768 → 33384 |
| Contraction 16×32×8 by 32×8×16 | −67.9% | 2166 → 2166 |
