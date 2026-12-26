# kernix-core

[API reference](https://docs.rs/kernix-core/0.14.1/kernix_core/) · [Layouts and views](https://github.com/moderubias/kernix/blob/main/docs/COOKBOOK.md#layouts-and-views) · [Kernix](https://crates.io/crates/kernix)

Validated shapes, signed strides, storage and borrowed tensor views for Rust 1.86+. Use this crate directly when your program manages data layout or provides a backend. For numerical operations, start with [kernix](https://crates.io/crates/kernix).

```toml
[dependencies]
kernix-core = "0.14.1"
```

## Transpose without copying

```rust
use kernix_core::{Order, shape::Kotei, tensor::Tensor};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let shape = Kotei::<2>::new([2, 3])?;
    let a = Tensor::from_vec(vec![1, 2, 3, 4, 5, 6], shape, Order::C)?;
    let view = a.transpose()?;
    assert_eq!(*view.get(&[2, 1])?, 6);
    Ok(())
}
```

| Type | Responsibility |
|---|---|
| `Kahen` and `Kotei<N>` | Dynamic or fixed rank, validated dimensions and element counts |
| `Layout` | Origin, strides, reversal, broadcasting and view reshapes |
| `StorageBuffer` and `HostBuffer` | Opaque storage and the separate capability to borrow host elements |
| `Tensor` and `TensorView` | Owned data and logical indexing of borrowed views |

A scalar has one element and rank zero. A zero dimension gives an empty tensor. CPU storage rejects zero-sized element types.

Disable default features for `no_std` + `alloc`. The optional `serde` feature supports validated shape serialization.

## License

**[Kiyoshima Open License](https://github.com/moderubias/kernix/blob/main/docs/README-LICENSING.md)** profile · `MIT OR Apache-2.0`

Choose [MIT](https://github.com/moderubias/kernix/blob/main/crates/kernix-core/LICENSES/MIT.txt) or [Apache-2.0](https://github.com/moderubias/kernix/blob/main/crates/kernix-core/LICENSES/Apache-2.0.txt).
The [Kiyoshima License Passport](https://github.com/moderubias/kernix/blob/main/crates/kernix-core/KIYOSHIMA.json) records this choice without additional terms.
