# Kernix

Kernix is a Rust library for tensors, linear algebra and neural
networks. It includes dense and sparse matrices, numerical solvers, reverse-mode
autodiff and trainable layers. The default build needs no BLAS or GPU runtime.

[API reference](https://docs.rs/kernix) · [User guide](docs/USER_GUIDE.md) ·
[Examples](docs/COOKBOOK.md) · [Pretrained MNIST](docs/PRETRAINED.md) ·
[Benchmarks](benchmarks/results/0.13.1-final/README.md)

## New in 0.14

[Choose a solver](docs/API-0.14.md) for thin SVD, symmetric eigendecomposition
and sparse conjugate gradients. Reuse CPU and [Vulkan](crates/kernix-vulkan/README.md)
output buffers. The optional GPU feature handles rank-two f32 products.
The [performance audit](docs/UX-PERFORMANCE-AUDIT.md) records the development
measurements and remaining trade-offs.

## Quick start

Add the following to `Cargo.toml` with Rust 1.86 or later.

```toml
[dependencies]
kernix = "0.14.0"
```

A linear classifier takes a batch of inputs, one row of weights per class and
a bias for each class. Apply softmax along the last axis to get probabilities.

```rust
use kernix::{argmax_axis, matrix, neural::linear, softmax, tensor};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let inputs = matrix![2.0f32, 1.0; 0.0, 3.0]?;
    let weights = matrix![1.0, 0.0; 0.0, 1.0; -1.0, -1.0]?;
    let bias = tensor![0.0, 0.5, 0.0]?;
    let logits = linear(&inputs, &weights, Some(&bias))?;
    let probabilities = softmax(&logits, -1)?;
    let classes = argmax_axis(&probabilities, -1, false)?;
    assert_eq!(classes.storage_slice(), &[0, 1]);
    Ok(())
}
```

For `no_std` with an allocator, disable the default features.

```toml
kernix = { version = "0.14.0", default-features = false }
```

See [platform setup](docs/COOKBOOK.md#platform-setup) and the [API compatibility policy](docs/API-STABILITY.md).

## Run a model

[Load pretrained weights](docs/PRETRAINED.md) to classify handwritten digits on
the CPU. The [example](crates/kernix/examples/pretrained_mnist.rs) reads six F32
tensors from a SafeTensors file and runs a three-layer MNIST network. Each model
needs its own architecture and preprocessing. Kernix has no general model importer.

| Task | Start here |
|---|---|
| Train a classifier and resume from a checkpoint | [Training example](crates/kernix/examples/train_patterns.rs) · [Differentiable operations](docs/AUTOGRAD-COVERAGE.md) |
| Carry state between observations | [Temporal example](crates/kernix/examples/temporal_state.rs) |
| Solve a system or fit observations | [Solvers](docs/USER_GUIDE.md#solve-systems-and-fit-observations) · [Numerical contracts](docs/NUMERICS.md) |
| Choose dense or sparse storage | [Matrix example](crates/kernix/examples/sparse.rs) · [CSR guide](docs/SPARSE.md) |
| Work with tensor views and strides | [Layouts and views](docs/COOKBOOK.md#layouts-and-views) |

## Historical CPU performance

The [0.13.1 report](benchmarks/results/0.13.1-final/README.md) records 51 workloads
on an Intel Core i3-1215U running Linux. Kernix had a lower median in 10 of 17
workloads shared with Candle 0.11.0 and 10 of 26 shared with faer. The counts
include near ties and describe this run only. Times below are per-call medians
in microseconds. Lower is faster.

| Workload, f64 | Kernix | Candle |
|---|---:|---:|
| Small batched MLP, inference | **7.374** | 11.632 |
| Small batched MLP, backward on a prepared graph | **10.654** | 48.207 |
| Shared variable, backward for `sum(X * X)`, 64 × 32 | 22.241 | **12.961** |
| Row softmax, 256 × 64 | 286.445 | **268.743** |

The benchmark MLP uses normalization and slicing. The MNIST example uses a
different network and F32 weights. See the [methodology](docs/BENCHMARKING.md),
[paired comparison with 0.13.0](benchmarks/results/0.13.1-paired-final/README.md)
and [archive](benchmarks/results/README.md) for measurements and limitations.

## Development

For a smaller checkout without the benchmark archive, start with a partial clone.

```sh
git clone --filter=blob:none --sparse https://github.com/moderubias/kernix.git
cd kernix
git sparse-checkout set crates docs tools
```

Run the library checks from the repository root.

```sh
cargo test --workspace --locked
cargo test --workspace --all-features --locked
cargo test -p kernix --example pretrained_mnist --locked
python tools/check_doc_examples.py
```

[CI](.github/workflows/ci.yml) · [Compatibility checks](docs/ASSURANCE.md) ·
[Release verification](docs/QA-0.14.0.md) · [Changelog](CHANGELOG.md)

Kernix is developed with OpenAI Codex under human direction and review.
Licensed under [MIT OR Apache-2.0](LICENSE) at your option.
[License texts](LICENSES) · [Kiyoshima Open profile](KIYOSHIMA.json)
