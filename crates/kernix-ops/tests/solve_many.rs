//! Multi-RHS substitution must match the narrow, ordered solve bit for bit.
use kernix_core::{Order, shape::Kahen, tensor::Tensor};
use kernix_ops::linalg::{Cholesky, LinalgError, Lu};

macro_rules! compare {
    ($name:ident,$ty:ty) => {
        #[test]
        fn $name() {
            let n = 13;
            let coefficient = |r: usize, c: usize| {
                if r == c {
                    20.0 as $ty
                } else {
                    ((r + c) % 7) as $ty / 19.0 - 0.15
                }
            };
            let spd = Tensor::from_values(
                [n, n],
                (0..n * n).map(|p| coefficient(p / n, p % n)).collect(),
            )
            .unwrap();
            let permuted = Tensor::from_values(
                [n, n],
                (0..n * n)
                    .map(|p| coefficient((p / n + 3) % n, p % n))
                    .collect(),
            )
            .unwrap();
            let chol = Cholesky::factor(&spd).unwrap();
            let lu = Lu::factor(&permuted).unwrap();
            assert_ne!(lu.permutation()[0], 0);
            for width in [0, 1, 4, 5, 7, 15, 16, 17, 31, 32, 63, 64, 65, 128] {
                let value = |i: usize, j: usize| ((i * 11 + j * 7) % 29) as $ty / 13.0 - 0.99;
                let b = Tensor::from_values(
                    [n, width],
                    (0..n * width)
                        .map(|p| value(p / width, p % width))
                        .collect(),
                )
                .unwrap();
                let f = Tensor::from_vec(
                    (0..n * width).map(|p| value(p % n, p / n)).collect(),
                    Kahen::new([n, width]).unwrap(),
                    Order::F,
                )
                .unwrap();
                let results = [lu.solve(&b).unwrap(), chol.solve(&b).unwrap()];
                assert_eq!(
                    results[0].storage_slice(),
                    lu.solve(&f).unwrap().storage_slice()
                );
                assert_eq!(
                    results[1].storage_slice(),
                    chol.solve(&f).unwrap().storage_slice()
                );
                for j in 0..width {
                    let col =
                        Tensor::from_values([n], (0..n).map(|i| value(i, j)).collect()).unwrap();
                    for (many, one) in results
                        .iter()
                        .zip([lu.solve(&col).unwrap(), chol.solve(&col).unwrap()])
                    {
                        for i in 0..n {
                            let got = many.storage_slice()[i * width + j];
                            assert!(got.is_finite());
                            assert_eq!(got.to_bits(), one.storage_slice()[i].to_bits());
                        }
                    }
                }
            }
            let mut bad = Tensor::<$ty>::zeros([n, 17]).unwrap();
            bad.storage_slice_mut()[n * 17 - 1] = <$ty>::NAN;
            assert!(matches!(lu.solve(&bad), Err(LinalgError::NonFinite)));
            assert!(matches!(chol.solve(&bad), Err(LinalgError::NonFinite)));
        }
    };
}
compare!(ordered_f32, f32);
compare!(ordered_f64, f64);
