# Kernix

Rust tensors, dense and sparse linear algebra, reverse-mode autodiff and neural
network layers for the CPU. This crate re-exports the types in
[kernix-core](https://docs.rs/kernix-core) and operations in
[kernix-ops](https://docs.rs/kernix-ops).

```toml
[dependencies]
kernix = "0.14.0"
```

## Solve a linear system

```rust
use kernix::prelude::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let a = matrix![4.0f64, 1.0; 1.0, 3.0]?;
    let b = tensor![1.0, 2.0]?;
    let x = solve(&a, &b)?;
    assert!(residual_norm(&a, &x, &b)? < 1e-14);
    Ok(())
}
```

Version 0.14 adds Svd, SymmetricEigen and CsrMatrix::solve_cg.
Enable the optional vulkan feature for kernix::vulkan::Vulkan and
resident f32 matrix multiplication. See the [solver guide](https://github.com/moderubias/kernix/blob/main/docs/API-0.14.md).

Rust 1.86 or later is required. The default build runs without BLAS.
For `no_std` with an allocator, disable the default features.

```toml
kernix = { version = "0.14.0", default-features = false }
```

- [API reference](https://docs.rs/kernix) and [compatibility policy](https://github.com/moderubias/kernix/blob/main/docs/API-STABILITY.md)
- [Examples and setup](https://github.com/moderubias/kernix/blob/main/docs/COOKBOOK.md)
- [Pretrained MNIST with SafeTensors](https://github.com/moderubias/kernix/blob/main/docs/PRETRAINED.md)
- [Training, differentiation and checkpoints](https://github.com/moderubias/kernix/blob/main/docs/USER_GUIDE.md)

Licensed under MIT OR Apache-2.0 at your option.
