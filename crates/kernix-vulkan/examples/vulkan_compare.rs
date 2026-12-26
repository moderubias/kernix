//! Compare resident, end-to-end and single-thread CPU matrix multiplication.
use kernix_core::{device::Device, tensor::Tensor};
use kernix_ops::execution::MatmulDevice;
use kernix_vulkan::Vulkan;
use std::{hint::black_box, time::Instant};

fn measure<T>(mut f: impl FnMut() -> T) -> [u128; 21] {
    for _ in 0..3 {
        drop(black_box(f()));
    }
    std::array::from_fn(|_| {
        let start = Instant::now();
        let value = black_box(f());
        let ns = start.elapsed().as_nanos();
        drop(value);
        ns
    })
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let gpu = Vulkan::new()?;
    eprintln!("{}", gpu.name());
    println!("n,mode,max_abs_error,ns");
    for n in [64, 128, 256, 512, 1024] {
        let values = |seed: usize| {
            (0..n * n)
                .map(|p| ((p * seed + 13) % 101) as f32 / 101.0 - 0.5)
                .collect::<Vec<_>>()
        };
        let a = Tensor::from_values([n, n], values(19))?;
        let b = Tensor::from_values([n, n], values(37))?;
        let upload = |x: &Tensor<f32>| gpu.matrix([n, n], x.storage_slice().to_vec());
        let left = upload(&a)?;
        let right = upload(&b)?;
        let resident = || gpu.matmul(&left, &right).unwrap();
        let full = || {
            let product = gpu
                .matmul(&upload(&a).unwrap(), &upload(&b).unwrap())
                .unwrap();
            gpu.download(product.storage().buffer()).unwrap()
        };
        let cpu = || kernix_ops::matmul(&a, &b).unwrap();
        let reference = kernix_ops::matmul_reference(&a, &b)?;
        let error = |v: &[f32]| {
            assert_eq!(v.len(), n * n);
            v.iter()
                .zip(reference.storage_slice())
                .fold(0.0f32, |max, (&x, &y)| {
                    let err = (x - y).abs();
                    assert!(err.is_finite() && err <= 1e-4);
                    max.max(err)
                })
        };
        let mut output = resident();
        gpu.matmul_into(&left, &right, &mut output)?;
        let errors = [
            error(cpu().storage_slice()),
            error(&gpu.download(resident().storage().buffer())?),
            error(&gpu.download(output.storage().buffer())?),
            error(&full()),
        ];
        for ((mode, times), err) in [
            ("cpu", measure(cpu)),
            ("resident", measure(resident)),
            (
                "reuse",
                measure(|| gpu.matmul_into(&left, &right, &mut output).unwrap()),
            ),
            ("full", measure(full)),
        ]
        .into_iter()
        .zip(errors)
        {
            for ns in times {
                println!("{n},{mode},{err},{ns}");
            }
        }
    }
    Ok(())
}
