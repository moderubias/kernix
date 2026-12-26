![Kernix — Linear algebra for Rust](https://raw.githubusercontent.com/moderubias/kernix/main/docs/assets/kernix.svg)

[API reference](https://docs.rs/kernix/0.14.1/kernix/) · [Guide](https://github.com/moderubias/kernix/blob/main/docs/USER_GUIDE.md) · [Examples](https://github.com/moderubias/kernix/blob/main/docs/COOKBOOK.md) · [Benchmarks](https://github.com/moderubias/kernix/tree/main/benchmarks)

**Kernix** provides dense and sparse linear algebra, N-dimensional tensors and reverse-mode autodiff for Rust 1.86 and later. The default CPU build needs no system BLAS.

## Get started

```toml
[dependencies]
kernix = "0.14.1"
```

Solve a symmetric positive-definite system. Reuse the factor when only the right-hand side changes.

```rust
use kernix::prelude::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let a = matrix![4.0_f64, 1.0; 1.0, 3.0]?;
    let b = tensor![6.0, 7.0]?;
    let factor = Cholesky::factor(&a)?;
    let x = factor.solve(&b)?;
    assert!(residual_norm(&a, &x, &b)? < 1e-12);
    Ok(())
}
```

## Where to start

| Task | API |
|---|---|
| Dense solves and least squares | [Lu, Cholesky, Qr and PivotedQr](https://docs.rs/kernix/0.14.1/kernix/linalg/) |
| Thin SVD and real symmetric eigensystems | [Spectral guide](https://github.com/moderubias/kernix/blob/main/docs/API-0.14.md) |
| Sparse systems and reusable output | [CsrMatrix](https://docs.rs/kernix/0.14.1/kernix/struct.CsrMatrix.html) |
| Model training and differentiation | [Tape](https://docs.rs/kernix/0.14.1/kernix/autograd/struct.Tape.html) · [Gradient coverage](https://github.com/moderubias/kernix/blob/main/docs/AUTOGRAD-COVERAGE.md) |
| Keep matrices on the GPU | [Vulkan setup](https://crates.io/crates/kernix-vulkan) |

## Features

The defaults are `std` and `config`. Disable them for `no_std` with an allocator.

```toml
kernix = { version = "0.14.1", default-features = false }
```

Enable `parallel` to configure a CPU thread pool or `vulkan` for explicit GPU execution. Enabling Vulkan leaves ordinary CPU calls unchanged.

## License

**[Kiyoshima Open License](https://github.com/moderubias/kernix/blob/main/docs/README-LICENSING.md)** profile · `MIT OR Apache-2.0`

Choose [MIT](https://github.com/moderubias/kernix/blob/main/crates/kernix/LICENSES/MIT.txt) or [Apache-2.0](https://github.com/moderubias/kernix/blob/main/crates/kernix/LICENSES/Apache-2.0.txt).
The [Kiyoshima License Passport](https://github.com/moderubias/kernix/blob/main/crates/kernix/KIYOSHIMA.json) records this choice without additional terms.
