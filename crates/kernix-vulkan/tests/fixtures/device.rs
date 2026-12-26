//! Device-only integration checks for hardware Vulkan.
use super::{Matrix, Vulkan};
use kernix_core::{
    device::Device,
    layout::{Layout, Order},
    shape::Kahen,
};
use kernix_ops::execution::MatmulDevice;

#[test]
#[ignore = "requires hardware Vulkan"]
fn tiled_product_and_errors() -> Result<(), Box<dyn std::error::Error>> {
    exercise(Vulkan::new)
}

#[test]
fn explicit_software_adapter_for_ci() -> Result<(), Box<dyn std::error::Error>> {
    if std::env::var_os("KERNIX_TEST_SOFTWARE_VULKAN").is_none() {
        return Ok(());
    }
    exercise(|| Vulkan::open(|kind| kind == wgpu::DeviceType::Cpu))
}

fn exercise(open: impl Fn() -> std::io::Result<Vulkan>) -> Result<(), Box<dyn std::error::Error>> {
    let gpu = open()?;
    eprintln!("Vulkan device: {}", gpu.name());
    for (m, k, n) in [
        (1, 1, 1),
        (3, 5, 7),
        (32, 16, 32),
        (33, 17, 65),
        (65, 63, 31),
        (0, 3, 7),
        (2, 0, 4),
        (2, 5, 0),
    ] {
        let a: Vec<_> = (0..m * k).map(|i| (i % 13) as f32 - 6.).collect();
        let b: Vec<_> = (0..k * n).map(|i| (i % 11) as f32 - 5.).collect();
        let x = gpu.matrix([m, k], a.clone())?;
        let y = gpu.matrix([k, n], b.clone())?;
        let c = gpu.matmul(&x, &y)?;
        assert_eq!(c.shape().dims(), [m, n]);
        let result = gpu.download(c.storage().buffer())?;
        assert_eq!(result.len(), m * n);
        for i in 0..m {
            for j in 0..n {
                let expected: f32 = (0..k).map(|p| a[i * k + p] * b[p * n + j]).sum();
                assert_eq!(result[i * n + j], expected);
            }
        }
    }
    let a = gpu.matrix([2, 2], vec![1., 2., 3., 4.])?;
    let b = gpu.matmul(&a, &a)?;
    let c = gpu.matmul(&b, &a)?;
    assert_eq!(gpu.download(c.storage().buffer())?, [37., 54., 81., 118.]);
    let other = open()?;
    let mut out = gpu.matrix([2, 2], vec![3.; 4])?;
    gpu.matmul_into(&a, &a, &mut out)?;
    assert_eq!(gpu.download(out.storage().buffer())?, [7., 10., 15., 22.]);
    let mut wrong = gpu.matrix([1, 4], vec![8.; 4])?;
    assert!(gpu.matmul_into(&a, &a, &mut wrong).is_err());
    assert_eq!(gpu.download(wrong.storage().buffer())?, [8.; 4]);
    let mut foreign = other.matrix([2, 2], vec![1.; 4])?;
    assert!(gpu.matmul_into(&a, &a, &mut foreign).is_err());
    gpu.matmul_into(
        &gpu.matrix([2, 0], vec![])?,
        &gpu.matrix([0, 2], vec![])?,
        &mut out,
    )?;
    assert_eq!(gpu.download(out.storage().buffer())?, [0.; 4]);
    let mut empty = gpu.matrix([0, 2], vec![])?;
    gpu.matmul_into(&gpu.matrix([0, 2], vec![])?, &a, &mut empty)?;
    assert!(gpu.download(empty.storage().buffer())?.is_empty());
    assert_eq!(gpu.download(a.storage().buffer())?, [1., 2., 3., 4.]);
    assert!(other.download(a.storage().buffer()).is_err());
    assert!(other.matmul(&a, &b).is_err());
    assert!(gpu.matrix([1, 1], vec![]).is_err());
    assert!(gpu.matmul(&a, &gpu.matrix([3, 1], vec![1.; 3])?).is_err());
    for shape in [vec![2, 2], vec![4]] {
        let f = Matrix::from_buffer(
            gpu.upload(vec![1.; 4])?,
            Layout::contiguous(Kahen::new(shape)?, Order::F)?,
        )?;
        assert!(gpu.matmul(&f, &a).is_err());
    }
    Ok(())
}
