<p align="center">
  <img src="docs/assets/kernix.svg" alt="Kernix — Linear algebra for Rust" width="100%">
</p>

<p align="center">
  <a href="https://crates.io/crates/kernix"><img alt="crates.io" src="https://img.shields.io/crates/v/kernix?color=087f76&amp;label=crates.io"></a>
  <a href="https://docs.rs/kernix"><img alt="API documentation" src="https://docs.rs/kernix/badge.svg"></a>
  <a href="https://github.com/moderubias/kernix/actions/workflows/ci.yml"><img alt="Rust CI" src="https://github.com/moderubias/kernix/actions/workflows/ci.yml/badge.svg?branch=main"></a>
  <a href="docs/API-STABILITY.md"><img alt="Minimum Rust version 1.86" src="https://img.shields.io/badge/rustc-1.86%2B-345269"></a>
  <a href="docs/README-LICENSING.md"><img alt="Kiyoshima Open License profile" src="https://img.shields.io/badge/Kiyoshima-Open%20License-087f76"></a>
  <a href="LICENSE"><img alt="MIT or Apache 2.0" src="https://img.shields.io/badge/SPDX-MIT%20or%20Apache--2.0-345269"></a>
</p>

<p align="center">
  <a href="https://docs.rs/kernix"><strong>API reference</strong></a> ·
  <a href="docs/USER_GUIDE.md">Guide</a> ·
  <a href="docs/COOKBOOK.md">Examples</a> ·
  <a href="benchmarks/README.md">Benchmarks</a> ·
  <a href="https://github.com/moderubias/kernix/releases/latest">Latest release</a>
</p>

**Kernix** provides dense and sparse linear algebra, N-dimensional tensors and reverse-mode autodiff for Rust. The default CPU build needs no system BLAS. Use `no_std` with an allocator, or opt into parallel CPU execution and Vulkan.

## Solve a linear system

Add Kernix to your project with `cargo add kernix`, or specify the version in `Cargo.toml`.

```toml
[dependencies]
kernix = "0.14.1"
```

For a symmetric positive-definite matrix, factor once and reuse the factor for each new right-hand side.

```rust
use kernix::prelude::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let a = matrix![4.0_f64, 1.0; 1.0, 3.0]?;
    let b = tensor![6.0, 7.0]?;
    let factor = Cholesky::factor(&a)?;
    let x = factor.solve(&b)?;

    // x ≈ [1, 2]
    assert!(residual_norm(&a, &x, &b)? < 1e-12);
    Ok(())
}
```

## Choose an operation

| Task | API | Example |
|---|---|---|
| Solve a square system or fit measurements | `Lu`, `Cholesky`, `Qr`, `PivotedQr` | [Solvers and least squares](docs/USER_GUIDE.md#solve-systems-and-fit-observations) |
| Find singular values or principal directions | `Svd`, `SymmetricEigen` | [Spectral decompositions](docs/API-0.14.md#spectral-decompositions) |
| Work with sparse systems | `CsrMatrix`, `solve_cg`, `matvec_into` | [Sparse matrices](docs/SPARSE.md) |
| Transpose, slice and broadcast without copying | `TensorView`, `Layout` | [Layouts and strides](docs/COOKBOOK.md#layouts-and-views) |
| Differentiate and train a model | `Tape`, `Parameter`, `Adam` | [Training loop](crates/kernix/examples/train_patterns.rs) · [Gradient support](docs/AUTOGRAD-COVERAGE.md) |
| Run a pretrained classifier | `neural::linear`, `softmax` | [MNIST with SafeTensors](docs/PRETRAINED.md) |

## Performance

[**Compare all 58 workloads →**](benchmarks/README.md) · [0.14.0 results](benchmarks/peers/0.14.0/README.md) · [Methodology](docs/BENCHMARKING.md)

Compare Kernix with **faer, nalgebra, ndarray, Candle, NumPy and SciPy** on the same host. The tables include median and tail latency, Rust allocation counts, peak requested memory and cases where another library is faster. A separate comparison measures changes since 0.14.0.

[![Selected CPU measurements with lower times to the left](benchmarks/peers/0.14.1/overview.svg)](benchmarks/README.md)

## Choose a build

| Dependency | Use it for |
|---|---|
| [`kernix`](https://crates.io/crates/kernix) | The public API, autodiff, training, checkpoints and configuration |
| [`kernix-core`](https://crates.io/crates/kernix-core) | Shapes, layouts, storage and checked views |
| [`kernix-ops`](https://crates.io/crates/kernix-ops) | CPU kernels, sparse matrices and factorizations |
| [`kernix-vulkan`](https://crates.io/crates/kernix-vulkan) | Explicit device transfers and rank-two `f32` matrix products |

The facade enables `std` and `config` by default. Use `default-features = false` for `no_std` + `alloc`. Enable `parallel` for an explicitly sized CPU pool, or `vulkan` for [device-resident products](crates/kernix-vulkan/README.md). Enabling Vulkan leaves ordinary CPU calls unchanged.

## Development

Rust 1.86 or later. See [platform setup](docs/COOKBOOK.md#platform-setup), [numerical contracts](docs/NUMERICS.md) and [compatibility checks](docs/ASSURANCE.md).

```sh
cargo test --workspace --locked
cargo test --workspace --all-features --locked
cargo run -p kernix --example sparse --locked
```

[Changelog](CHANGELOG.md) · [API policy](docs/API-STABILITY.md) · [Benchmark archive](benchmarks/results/README.md)

## License

Kernix uses the **[Kiyoshima Open License](docs/README-LICENSING.md)** profile.
Choose the [MIT License](LICENSES/MIT.txt) or the [Apache License 2.0](LICENSES/Apache-2.0.txt).

The [license passport](KIYOSHIMA.json) records `MIT OR Apache-2.0` for tools and adds no extra conditions.
See the [licensing notice](LICENSE).

Copyright © 2026 Akayo Kiyoshima.

Developed with OpenAI Codex under human direction and review.
