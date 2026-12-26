//! Independent coordinate oracles for the spectral decompositions.
use kernix_core::{Order, shape::Kahen, tensor::Tensor};
use kernix_ops::{Svd, SymmetricEigen, linalg::LinalgError};
use nalgebra::DMatrix;

fn orthogonal(q: &Tensor<f64>, rows: bool) {
    let shape = q.shape().dims();
    let (n, m) = if rows {
        (shape[0], shape[1])
    } else {
        (shape[1], shape[0])
    };
    let get = |i, k| *q.get(&if rows { [i, k] } else { [k, i] }).unwrap();
    for i in 0..n {
        for j in 0..n {
            let v: f64 = (0..m).map(|k| get(i, k) * get(j, k)).sum();
            assert!(
                (v - f64::from(i == j)).abs() < 2e-11,
                "orthogonality {i}/{j}: {v}"
            );
        }
    }
}

fn svd(a: &Tensor<f64>, scale: f64) {
    let &[m, n] = a.shape().dims() else { panic!() };
    let rank = m.min(n);
    let factor = Svd::factor(a).unwrap();
    let (u, d, vt) = (factor.u(), factor.singular_values(), factor.vt());
    assert_eq!(u.shape().dims(), [m, rank]);
    assert_eq!(vt.shape().dims(), [rank, n]);
    assert_eq!(d.shape().dims(), [rank]);
    orthogonal(u, false);
    orthogonal(vt, true);
    let sigma = d.storage_slice();
    assert!(sigma.iter().all(|&s| s >= 0.0 && s.is_finite()));
    assert!(sigma.windows(2).all(|s| s[0] >= s[1]));
    for i in 0..m {
        for j in 0..n {
            let x: f64 = (0..rank)
                .map(|k| *u.get(&[i, k]).unwrap() * (sigma[k] / scale) * *vt.get(&[k, j]).unwrap())
                .sum();
            let y = a.get(&[i, j]).unwrap() / scale;
            assert!((x - y).abs() < 3e-11, "{m}×{n} at {i}/{j}: {x} != {y}");
        }
    }
    if rank > 0 {
        let reference =
            DMatrix::from_fn(m, n, |i, j| *a.get(&[i, j]).unwrap() / scale).svd(false, false);
        for (&s, &expected) in sigma.iter().zip(reference.singular_values.iter()) {
            assert!((s / scale - expected).abs() < 3e-11);
        }
    }
}

#[test]
fn thin_svd_rectangular_strides_and_scale() {
    for (m, n) in [
        (0, 0),
        (0, 5),
        (5, 0),
        (1, 8),
        (9, 1),
        (3, 3),
        (8, 5),
        (5, 8),
        (31, 12),
        (32, 32),
    ] {
        for scale in [1.0, 1e180, 1e-180] {
            let mut a = Tensor::from_vec(
                (0..m * n)
                    .map(|i| {
                        ((i * 11 % 41) as f64 / 19. - 1. + if i % m == i / m { 2. } else { 0. })
                            * scale
                    })
                    .collect(),
                Kahen::new([m, n]).unwrap(),
                Order::F,
            )
            .unwrap();
            svd(&a, scale);
            a.reverse_axis_in_place(1).unwrap();
            svd(&a, scale);
        }
    }
}
#[test]
fn zero_repeated_and_deficient_singular_vectors() {
    for values in [
        [0., 0., 0., 0., 0., 0., 0., 0., 0.],
        [1., 2., 3., 1., 2., 3., 1., 2., 3.],
        [1., 0., 0., 0., 0., 0., 0., 0., 1.],
        [1., 1., 0., 2., 2., 0., 3., 3., 0.],
    ] {
        svd(&Tensor::from_values([3, 3], values.to_vec()).unwrap(), 1.);
    }
    let a = Tensor::from_rows([[1e200f64, 0.], [0., 1e-200]]).unwrap();
    let s = Svd::factor(&a).unwrap();
    assert_eq!(s.singular_values().storage_slice(), [1e200, 1e-200]);
}

#[test]
fn symmetric_eigen_reconstructs_real_indefinite_input() {
    for n in [0, 1, 2, 7, 17, 32] {
        let original = DMatrix::from_fn(n, n, |i, j| {
            ((i + j * 3 + i * j + 2 * i) % 17) as f64 / 8. - 1.
        });
        for scale in [1., 1e160, 1e-160] {
            let a =
                Tensor::from_values([n, n], original.iter().map(|x| x * scale).collect()).unwrap();
            let factor = SymmetricEigen::factor(&a).unwrap();
            let d = factor.values().storage_slice();
            let v = factor.vectors();
            assert!(d.windows(2).all(|pair| pair[0] <= pair[1]));
            orthogonal(v, false);
            if n > 0 {
                let mut reference = original.clone().symmetric_eigen().eigenvalues;
                reference.as_mut_slice().sort_by(f64::total_cmp);
                for (&got, &want) in d.iter().zip(reference.iter()) {
                    assert!((got / scale - want).abs() < 2e-11);
                }
            }
            for i in 0..n {
                for j in 0..n {
                    let x: f64 = (0..n)
                        .map(|k| {
                            *v.get(&[i, k]).unwrap() * (d[k] / scale) * *v.get(&[j, k]).unwrap()
                        })
                        .sum();
                    assert!((x - original[(i, j)]).abs() < 2e-11);
                }
            }
        }
    }
}

#[test]
fn spectral_f32_and_rejections() {
    let a = Tensor::from_rows([[3f32, 1.], [1., 3.]]).unwrap();
    let s = Svd::factor(&a).unwrap();
    let e = SymmetricEigen::factor(&a).unwrap();
    for i in 0..2 {
        assert!((s.singular_values().storage_slice()[i] - [4., 2.][i]).abs() < 1e-5);
        assert!((e.values().storage_slice()[i] - [2., 4.][i]).abs() < 1e-5);
    }
    for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        let a = Tensor::from_rows([[bad, 0.], [0., 1.]]).unwrap();
        assert!(matches!(Svd::factor(&a), Err(LinalgError::NonFinite)));
        assert!(matches!(
            SymmetricEigen::factor(&a),
            Err(LinalgError::NonFinite)
        ));
    }
    let a = Tensor::from_rows([[1.0, 2.], [3., 4.]]).unwrap();
    assert!(matches!(
        SymmetricEigen::factor(&a),
        Err(LinalgError::NotSymmetric { .. })
    ));
    assert!(SymmetricEigen::factor(&Tensor::<f32>::zeros([2, 3]).unwrap()).is_err());
    assert!(Svd::factor(&Tensor::<f32>::zeros([3]).unwrap()).is_err());
    let a = Tensor::from_rows([[f64::MAX; 2]; 2]).unwrap();
    assert!(SymmetricEigen::factor(&a).is_err());
    assert!(Svd::factor(&a).is_err());
}

#[test]
fn tridiagonal_handles_zero_panels_repeated_roots_and_f32() {
    for values in [
        [0., 0., 0., 0., 0., 0., 0., 0., 0.],
        [2., 0., 0., 0., 2., 0., 0., 0., -1.],
        [4., -1., 0., -1., 4., -1., 0., -1., 4.],
        [1., 1., 1., 1., 1., 1., 1., 1., 1.],
    ] {
        for scale in [1.0f32, 1e18, 1e-18] {
            let a =
                Tensor::from_values([3, 3], values.iter().map(|&v| v * scale).collect()).unwrap();
            let e = SymmetricEigen::factor(&a).unwrap();
            let v = e.vectors();
            let d = e.values().storage_slice();
            for i in 0..3 {
                for j in 0..3 {
                    let recovered: f32 = (0..3)
                        .map(|k| {
                            *v.get(&[i, k]).unwrap() * (d[k] / scale) * *v.get(&[j, k]).unwrap()
                        })
                        .sum();
                    assert!((recovered - values[i * 3 + j]).abs() < 5e-5);
                }
            }
        }
    }
}

#[test]
fn singular_values_preserve_uniform_subnormal_columns() {
    let tiny = f64::from_bits(4);
    let a = Tensor::from_rows([[tiny, tiny], [tiny, -tiny]]).unwrap();
    let f = Svd::factor(&a).unwrap();
    orthogonal(f.u(), false);
    orthogonal(f.vt(), true);
    for &s in f.singular_values().storage_slice() {
        assert_eq!(s.to_bits(), 6);
    }
}

#[test]
fn rank_one_svd_completes_an_orthogonal_basis_after_underflow() {
    for (m, n) in [(6, 6), (8, 6), (6, 8), (10, 9), (9, 10), (15, 13)] {
        let a = Tensor::from_values(
            [m, n],
            (0..m * n)
                .map(|p| ((p / n + 1) * (p % n + 1)) as f64)
                .collect(),
        )
        .unwrap();
        let factor = Svd::factor(&a).unwrap();
        orthogonal(factor.u(), false);
        orthogonal(factor.vt(), true);
        let d = factor.singular_values().storage_slice();
        for i in 0..m {
            for j in 0..n {
                let value: f64 = d
                    .iter()
                    .enumerate()
                    .map(|(k, &s)| {
                        s * *factor.u().get(&[i, k]).unwrap() * *factor.vt().get(&[k, j]).unwrap()
                    })
                    .sum();
                assert!((value - a.get(&[i, j]).unwrap()).abs() < 1e-10);
            }
        }
    }
}

#[test]
fn mixed_scale_svd_does_not_discard_independent_tiny_directions() {
    for a in [
        [[1e200f64, 1e-200], [0., 1e-200]],
        [[1e-200, 1e200], [1e-200, 0.]],
    ] {
        let f = Svd::factor(&Tensor::from_rows(a).unwrap()).unwrap();
        orthogonal(f.u(), false);
        orthogonal(f.vt(), true);
        let values = f.singular_values().storage_slice();
        assert!((values[0] / 1e200 - 1.).abs() < 1e-12);
        assert!((values[1] / 1e-200 - 1.).abs() < 1e-12);
    }
}

#[test]
fn nearly_dependent_f32_columns_preserve_reconstruction() {
    for n in [3, 6, 8, 12] {
        let a = Tensor::from_values(
            [n, n],
            (0..n * n)
                .map(|p| ((p / n + 1) * (p % n + 1)) as f32)
                .collect(),
        )
        .unwrap();
        let f = Svd::factor(&a).unwrap();
        for i in 0..n {
            for j in 0..n {
                let value: f32 = (0..n)
                    .map(|k| {
                        *f.u().get(&[i, k]).unwrap()
                            * f.singular_values().storage_slice()[k]
                            * *f.vt().get(&[k, j]).unwrap()
                    })
                    .sum();
                assert!((value - a.storage_slice()[i * n + j]).abs() < 3e-4);
                let dot: f32 = (0..n)
                    .map(|k| *f.u().get(&[k, i]).unwrap() * *f.u().get(&[k, j]).unwrap())
                    .sum();
                assert!((dot - f32::from(i == j)).abs() < 5e-5);
            }
        }
    }
}
