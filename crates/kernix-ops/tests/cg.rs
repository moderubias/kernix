//! Sparse solve and reusable-output tests.
use kernix_ops::{CsrMatrix, SparseError};

#[test]
fn tridiagonal_cg_checks_actual_residual() {
    for n in [1, 2, 17, 127] {
        let mut entries = Vec::new();
        for i in 0..n {
            entries.push((i, i, 4.0f64));
            if i > 0 {
                entries.push((i, i - 1, -1.));
                entries.push((i - 1, i, -1.));
            }
        }
        let a = CsrMatrix::from_triplets([n, n], entries).unwrap();
        for scale in [1., 1e-200, 1e200] {
            let exact: Vec<_> = (0..n).map(|i| (1. + (i % 7) as f64) * scale).collect();
            let mut b = vec![0.; n];
            a.matvec_into(&exact, &mut b).unwrap();
            let fit = a.solve_cg(&b, 1e-12, 128).unwrap();
            assert!(fit.converged() && fit.iterations() > 0);
            let mut check = vec![0.; n];
            a.matvec_into(fit.solution().storage_slice(), &mut check)
                .unwrap();
            let error = check
                .iter()
                .zip(&b)
                .map(|(x, y)| ((x - y) / scale).powi(2))
                .sum::<f64>()
                .sqrt()
                / b.iter().map(|x| (x / scale).powi(2)).sum::<f64>().sqrt();
            assert!((fit.relative_residual() - error).abs() < 1e-14);
            assert!(error <= 1e-12);
            for (x, y) in fit.into_solution().storage_slice().iter().zip(exact) {
                assert!((x / y - 1.).abs() < 1e-10);
            }
        }
    }
}
#[test]
fn cg_reports_limits_and_invalid_inputs() {
    let a = CsrMatrix::from_parts([2, 2], vec![0, 1, 2], vec![0, 1], vec![2f32, 3.]).unwrap();
    for limit in [0, 1] {
        let result = a.solve_cg(&[1., 2.], 1e-6, limit).unwrap();
        assert!(!result.converged());
        assert_eq!(result.iterations(), limit);
    }
    assert!(a.solve_cg(&[1., 2.], 1e-6, 5).unwrap().converged());
    assert!(a.solve_cg(&[0., 0.], 0., 0).unwrap().converged());
    assert!(a.solve_cg(&[1.], 1e-5, 10).is_err());
    assert!(a.solve_cg(&[f32::NAN, 1.], 1e-5, 10).is_err());
    for tol in [-1., 1., f32::NAN] {
        assert!(a.solve_cg(&[1., 1.], tol, 5).is_err());
    }
    let mut out = [3., 4.];
    assert!(a.matvec_into(&[1.], &mut out).is_err());
    assert!(a.matvec_into(&[f32::INFINITY, 1.], &mut out).is_err());
    assert_eq!(out, [3., 4.]);
    assert!(matches!(
        a.matvec_into(&[f32::MAX, 0.], &mut out),
        Err(SparseError::NonFinite)
    ));
    for values in [[1., 2., 2., 1.], [1., 1., 0., 1.], [1., 0., 0., -1.]] {
        let a = CsrMatrix::from_parts([2, 2], vec![0, 2, 4], vec![0, 1, 0, 1], values.to_vec())
            .unwrap();
        assert!(a.solve_cg(&[1., -1.], 1e-6, 12).is_err());
    }
    let empty = CsrMatrix::<f64>::from_parts([0, 0], vec![0], vec![], vec![]).unwrap();
    assert!(empty.solve_cg(&[], 1e-6, 1).unwrap().converged());
}

#[test]
fn cg_rescales_overflowing_curvature_and_subnormal_steps() {
    for s in [1.0e308f64, 1.0e-310, f64::from_bits(1)] {
        let a = CsrMatrix::from_parts([2, 2], vec![0, 1, 2], vec![0, 1], vec![s, s]).unwrap();
        let solution = a.solve_cg(&[s, s], 1e-14, 4).unwrap();
        assert!(solution.converged());
        assert_eq!(solution.solution().storage_slice(), [1., 1.]);
        assert_eq!(solution.relative_residual(), 0.);
    }
    let a = CsrMatrix::from_parts([2, 2], vec![0, 1, 2], vec![0, 1], vec![1e308, 1e-8]).unwrap();
    let result = a.solve_cg(&[0., 1e-8], 1e-13, 1).unwrap();
    assert!(result.converged());
    assert_eq!(result.solution().storage_slice(), [0., 1.]);
    let a = CsrMatrix::from_parts([2, 2], vec![0, 1, 2], vec![0, 1], vec![f32::MAX; 2]).unwrap();
    assert!(a.solve_cg(&[f32::MAX; 2], 1e-6, 1).unwrap().converged());
}

#[test]
fn cg_rescales_the_product_before_summing_extreme_rows() {
    // The true solution is [0.5, 0.5]. The first A*p would overflow.
    let a = CsrMatrix::from_parts(
        [2, 2],
        vec![0, 2, 4],
        vec![0, 1, 0, 1],
        vec![1.5e308f64, 5e307, 5e307, 1.5e308],
    )
    .unwrap();
    let fit = a.solve_cg(&[1e308; 2], 1e-13, 4).unwrap();
    assert!(fit.converged());
    for x in fit.solution().storage_slice() {
        assert!((x - 0.5).abs() < 1e-13);
    }
}
