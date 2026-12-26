//! SIMD probe.
use kernix_ops::MatmulElement;
use std::{hint::black_box, time::Instant};
fn main() {
    macro_rules! run {
        ($t:ty) => {{
            for n in [16, 32] {
                let a: Vec<$t> = (0..n * n)
                    .map(|p| ((p * 7 % 29) as $t - 14.0) / 8.0)
                    .collect();
                let b: Vec<$t> = (0..n * n)
                    .map(|p| ((p * 11 % 37) as $t - 18.0) / 16.0)
                    .collect();
                let mut c = vec![0.0 as $t; n * n];
                for rep in 0..22 {
                    let start = Instant::now();
                    for _ in 0..500 {
                        assert!(<$t>::try_dense_matmul(
                            black_box(&a),
                            black_box(&b),
                            black_box(&mut c),
                            n,
                            n,
                            n
                        ));
                    }
                    if rep > 0 {
                        println!(
                            "{},{},{}",
                            stringify!($t),
                            n,
                            start.elapsed().as_nanos() / 500
                        );
                    }
                }
                for i in 0..n {
                    for j in 0..n {
                        let truth = (0..n).map(|k| a[i * n + k] * b[k * n + j]).sum::<$t>();
                        assert_eq!(c[i * n + j], truth);
                    }
                }
            }
        }};
    }
    run!(f64);
    run!(f32);
}
