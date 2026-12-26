# kernix-vulkan

[API reference](https://docs.rs/kernix-vulkan/0.14.1/kernix_vulkan/) · [Hardware example](https://github.com/moderubias/kernix/blob/main/crates/kernix-vulkan/examples/vulkan_compare.rs) · [Benchmarks](https://github.com/moderubias/kernix/tree/main/benchmarks)

Hardware matrix multiplication for rank-two `f32` tensors through `Device<f32>` and `MatmulDevice<f32>`.
Enable it through the facade with Rust 1.86 or later.

```toml
[dependencies]
kernix = { version = "0.14.1", features = ["vulkan"] }
```

Use a 64-bit little-endian host with a Vulkan loader and a compute-capable
hardware driver. The adapter must satisfy wgpu's default limits. The first
integrated or discrete Vulkan GPU is selected. Software adapters are excluded.
The implementation is synchronous and intended for one caller per context.

## Keep intermediate results on the GPU

```rust,no_run
use kernix::{Device, MatmulDevice};
use kernix::vulkan::Vulkan;

fn main() -> std::io::Result<()> {
    let gpu = Vulkan::new()?;
    let a = gpu.matrix([2, 2], vec![1., 2., 3., 4.])?;
    let square = gpu.matmul(&a, &a)?;
    let mut cube = gpu.matrix([2, 2], vec![0.0; 4])?;
    gpu.matmul_into(&square, &a, &mut cube)?;
    assert_eq!(gpu.download(cube.storage().buffer())?, [37., 54., 81., 118.]);
    Ok(())
}
```

## Measure transfer and execution costs

From this directory, run the hardware test and comparison with

```sh
cargo test --locked --release --lib -- --ignored --nocapture
cargo run --locked --release --example vulkan_compare > samples.csv
```

The example checks every result against ordered CPU multiplication before
timing, rejects nonfinite errors and reports 21 samples after three warmups.
It uses fixed, bounded inputs. The absolute threshold is specific to those
fixtures. CPU and GPU can differ in rounding. No exact equivalence is promised
for arbitrary inputs, subnormals, infinities or NaNs.

* **cpu** measures one serial Kernix call.
* **resident** includes result allocation, bindings, submission and a wait.
  Input buffers and the pipeline already exist on the device.
* **reuse** writes to an existing GPU result using matmul_into.
* **full** includes two input copies from host slices into owned vectors,
  upload, multiplication and CPU readback. Device creation and shader
  compilation are outside all samples. These are elapsed times on the host.

Only rank-two C-contiguous matrices at origin zero are accepted. Dimensions,
ownership, device storage limits and grid lengths are checked. Zero inner
dimension returns zeros. There is no implicit CPU retry. A buffer retains its
device and can feed another multiplication. Drop intermediates promptly.
There is no GPU implementation of autograd, decompositions, f64 or batching.

The [WGSL kernel](https://github.com/moderubias/kernix/blob/main/crates/kernix-vulkan/src/matmul.wgsl) uses 256 invocations per workgroup,
4096 bytes of workgroup arrays and a 2×2 register tile per invocation.
Partial tiles are zero-padded and all lanes reach both barriers. On integrated
GPUs supporting [mappable primary buffers](https://docs.rs/wgpu/25.0.2/wgpu/struct.Features.html#associatedconstant.MAPPABLE_PRIMARY_BUFFERS)
the backend maps storage directly. Other GPUs use staging. At 1024² the three
f32 matrices alone require 12 MiB. Driver allocations, uniforms, host copies
and staging are extra. Direct mapping does not guarantee zero-copy execution.
The tests cover Intel hardware and a software Vulkan adapter selected only by the test harness. Production never falls back to software.

## License

**[Kiyoshima Open License](https://github.com/moderubias/kernix/blob/main/docs/README-LICENSING.md)** profile · `MIT OR Apache-2.0`

Choose [MIT](https://github.com/moderubias/kernix/blob/main/crates/kernix-vulkan/LICENSES/MIT.txt) or [Apache-2.0](https://github.com/moderubias/kernix/blob/main/crates/kernix-vulkan/LICENSES/Apache-2.0.txt).
The [Kiyoshima License Passport](https://github.com/moderubias/kernix/blob/main/crates/kernix-vulkan/KIYOSHIMA.json) records this choice without additional terms.
