# kernix-ops

[API reference](https://docs.rs/kernix-ops/0.14.1/kernix_ops/) · [Solver guide](https://github.com/moderubias/kernix/blob/main/docs/API-0.14.md) · [Benchmarks](https://github.com/moderubias/kernix/tree/main/benchmarks)

CPU kernels for [kernix-core](https://crates.io/crates/kernix-core) tensors. Use [kernix](https://crates.io/crates/kernix) for the full facade, including autodiff, training and checkpoints.

```toml
[dependencies]
kernix-core = "0.14.1"
kernix-ops = "0.14.1"
```

## Reuse a sparse output vector

```rust
use kernix_ops::CsrMatrix;

fn main() -> Result<(), kernix_ops::SparseError> {
    let a = CsrMatrix::from_triplets(
        [2, 2],
        vec![(0, 0, 4.0_f64), (0, 1, 1.0), (1, 0, 1.0), (1, 1, 3.0)],
    )?;
    let mut y = [0.0; 2];
    a.matvec_into(&[1.0, 2.0], &mut y)?;
    assert_eq!(y, [6.0, 7.0]);
    Ok(())
}
```

## Numerical choices

- **Dense systems** use LU or Cholesky. QR and pivoted QR handle least squares and rank-sensitive solutions.
- **Spectral methods** include thin SVD and real symmetric eigendecomposition. Left singular vectors and eigenvectors are stored in column-major order.
- **Sparse systems** support CSR products, explicit fill-in limits and conjugate gradients with residual verification.
- **Matrix multiplication** selects CPU kernels at runtime. Use `matmul_reference` or ordered execution when accumulation order matters. Reusing an output can still require packing scratch.

Rust 1.86+. Disable default features for `no_std` + `alloc`. The default CPU path needs no BLAS or GPU runtime. See the [numerical contracts](https://github.com/moderubias/kernix/blob/main/docs/NUMERICS.md) for validation, precision and layout details.

## License

**[Kiyoshima Open License](https://github.com/moderubias/kernix/blob/main/docs/README-LICENSING.md)** profile · `MIT OR Apache-2.0`

Choose [MIT](https://github.com/moderubias/kernix/blob/main/crates/kernix-ops/LICENSES/MIT.txt) or [Apache-2.0](https://github.com/moderubias/kernix/blob/main/crates/kernix-ops/LICENSES/Apache-2.0.txt).
The [Kiyoshima License Passport](https://github.com/moderubias/kernix/blob/main/crates/kernix-ops/KIYOSHIMA.json) records this choice without additional terms.
