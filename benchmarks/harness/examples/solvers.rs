//! Benchmark the spectral and sparse solvers added in Kernix 0.14.
#[path = "../src/profile.rs"]
mod profile;

use kernix::{CsrMatrix, Svd, SymmetricEigen, Tensor};
use nalgebra::DMatrix;
use serde_json::json;
use std::{hint::black_box, time::Instant};

fn measure<R>(name: &str, mut f: impl FnMut() -> R) {
    for _ in 0..5 {
        drop(black_box(f()));
    }
    let data = if cfg!(feature = "allocation-counting") {
        profile::count(|| drop(black_box(f())))
    } else {
        let samples: Vec<_> = (0..51)
            .map(|_| {
                let start = Instant::now();
                drop(black_box(f()));
                start.elapsed().as_nanos() as u64
            })
            .collect();
        json!({"samples_ns":samples})
    };
    println!("{}", json!({"workload":name,"result":data}));
}

fn check(x: f64, y: f64) {
    let delta = (x - y).abs();
    assert!(delta.is_finite() && delta < 1e-10);
}

fn main() {
    let n = 24;
    let input = DMatrix::from_fn(n, n, |i, j| {
        ((i + j + i * j * 3) % 23) as f64 / 23.0 + if i == j { 3. } else { 0. }
    });
    let tensor = Tensor::from_values([n, n], input.as_slice().to_vec()).unwrap();
    let svd = Svd::factor(&tensor).unwrap();
    let eigen = SymmetricEigen::factor(&tensor).unwrap();
    let reference = input.clone().svd(true, true);
    let mut eigen_reference = input.clone().symmetric_eigen().eigenvalues;
    eigen_reference.as_mut_slice().sort_by(f64::total_cmp);
    for k in 0..n {
        check(
            svd.singular_values().storage_slice()[k],
            reference.singular_values[k],
        );
        check(eigen.values().storage_slice()[k], eigen_reference[k]);
    }
    for i in 0..n {
        for j in 0..n {
            let get = |v: &Tensor<f64>, i, j| *v.get(&[i, j]).unwrap();
            let entry_svd = (0..n)
                .map(|k| {
                    get(svd.u(), i, k)
                        * svd.singular_values().storage_slice()[k]
                        * get(svd.vt(), k, j)
                })
                .sum();
            let entry_eigen = (0..n)
                .map(|k| {
                    get(eigen.vectors(), i, k)
                        * eigen.values().storage_slice()[k]
                        * get(eigen.vectors(), j, k)
                })
                .sum();
            check(entry_svd, input[(i, j)]);
            check(entry_eigen, input[(i, j)]);
        }
    }
    measure("kernix_svd_24", || Svd::factor(black_box(&tensor)).unwrap());
    measure("nalgebra_svd_24", || {
        black_box(&input).clone().svd(true, true)
    });
    measure("kernix_symmetric_eigen_24", || {
        SymmetricEigen::factor(black_box(&tensor)).unwrap()
    });
    measure("nalgebra_symmetric_eigen_24", || {
        black_box(&input).clone().symmetric_eigen()
    });
    let n = 2048;
    let mut entries = Vec::new();
    for i in 0..n {
        entries.push((i, i, 4.0));
        if i > 0 {
            entries.push((i, i - 1, -1.));
            entries.push((i - 1, i, -1.));
        }
    }
    let a = CsrMatrix::from_triplets([n, n], entries).unwrap();
    let x: Vec<_> = (0..n).map(|i| (i % 31) as f64 / 31.).collect();
    let mut b = vec![0.; n];
    a.matvec_into(&x, &mut b).unwrap();
    let fit = a.solve_cg(&b, 1e-12, 128).unwrap();
    assert!(fit.converged());
    for (i, &value) in fit.solution().storage_slice().iter().enumerate() {
        check(value, x[i]);
    }
    measure("kernix_tridiagonal_cg_2048", || {
        a.solve_cg(black_box(&b), 1e-12, 128).unwrap()
    });
    measure("kernix_csr_matvec_into_2048", || {
        a.matvec_into(black_box(&x), black_box(&mut b)).unwrap()
    });
}
