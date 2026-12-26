//! Coordinate and error-order checks for normalized exponential groups.
use kernix_core::{Order, shape::Kahen, tensor::Tensor};
use kernix_ops::{OpsError, log_softmax, softmax};

#[test]
fn interior_axes_match_strided_fallback_including_underflow() {
    for (m, k, n) in [
        (2, 3, 7),
        (2, 35, 3),
        (3, 4, 1),
        (1, 8, 2),
        (4, 1, 1),
        (1, 256, 1),
    ] {
        let data = |i: usize, j: usize, l: usize| {
            if j == 0 {
                -1000.0f64
            } else {
                ((17 * i + 11 * j + 13 * l) % 41) as f64 / 4.0
            }
        };
        let shape = Kahen::new([m, k, n]).unwrap();
        let make = |order| {
            Tensor::from_fn(shape.clone(), order, 8, |coord| {
                data(coord[0], coord[1], coord[2])
            })
            .unwrap()
        };
        let c = make(Order::C);
        let f = make(Order::F);
        for axis in [-1, 0, 1] {
            let plain = softmax(&c, axis).unwrap();
            let log = log_softmax(&c, axis).unwrap();
            assert_eq!(
                plain.storage_slice(),
                softmax(&f, axis).unwrap().storage_slice()
            );
            assert_eq!(
                log.storage_slice(),
                log_softmax(&f, axis).unwrap().storage_slice()
            );
            assert!(log.storage_slice().iter().all(|v| v.is_finite()));
        }
        let probs = softmax(&c, 1).unwrap();
        for i in 0..m {
            for l in 0..n {
                let total: f64 = (0..k).map(|j| probs.get(&[i, j, l]).unwrap()).sum();
                assert!((total - 1.).abs() < 1e-13);
            }
        }
    }
}

#[test]
fn nonfinite_coordinates_follow_group_order() {
    let mut a = Tensor::<f32>::zeros([2, 4, 33]).unwrap();
    *a.get_mut(&[1, 0, 2]).unwrap() = f32::INFINITY;
    *a.get_mut(&[1, 3, 1]).unwrap() = f32::NAN;
    for (e, expected) in [
        (softmax(&a, 1).unwrap_err(), [1, 3, 1]),
        (log_softmax(&a, -1).unwrap_err(), [1, 0, 2]),
    ] {
        let OpsError::NonFiniteInput { indices, .. } = e else {
            panic!("{e:?}")
        };
        assert_eq!(indices, expected);
    }
}
