//! Identical solver fixtures across Rust peers. Use benchmarks/solver_peers.py.
#[path = "../src/profile.rs"]
mod profile;

use kernix::{CsrMatrix, Svd, SymmetricEigen, Tensor};
use nalgebra::DMatrix;
use serde_json::json;
use std::{hint::black_box, time::Instant};

fn measure<R>(name: &str, library: &str, error: f64, mut call: impl FnMut() -> R) {
    assert!(
        error.is_finite() && error < 1e-10,
        "{library}/{name}: {error}"
    );
    for _ in 0..5 {
        drop(black_box(call()));
    }
    let result = if cfg!(feature = "allocation-counting") {
        profile::count(|| drop(black_box(call())))
    } else {
        let ns: Vec<_> = (0..51)
            .map(|_| {
                let start = Instant::now();
                drop(black_box(call()));
                start.elapsed().as_nanos() as u64
            })
            .collect();
        json!({"samples_ns":ns})
    };
    println!(
        "{}",
        json!({"workload":name,"library":library,"result":result,"max_error":error})
    );
}

fn update(max: &mut f64, delta: f64) {
    assert!(delta.is_finite());
    *max = max.max(delta.abs());
}

// Check reconstruction and orthogonality using every entry, including null columns.
fn validate(
    input: &DMatrix<f64>,
    u: impl Fn(usize, usize) -> f64,
    d: impl Fn(usize) -> f64,
    v: impl Fn(usize, usize) -> f64,
) -> f64 {
    let (m, n) = input.shape();
    let mut error = 0.0;
    for i in 0..m {
        for j in 0..n {
            let got = (0..n).map(|k| u(i, k) * d(k) * v(j, k)).sum::<f64>();
            update(&mut error, got - input[(i, j)]);
        }
    }
    for i in 0..n {
        for j in 0..n {
            let id = f64::from(i == j);
            update(
                &mut error,
                (0..m).map(|k| u(k, i) * u(k, j)).sum::<f64>() - id,
            );
            update(
                &mut error,
                (0..n).map(|k| v(k, i) * v(k, j)).sum::<f64>() - id,
            );
        }
    }
    error
}

fn dense(m: usize, n: usize) {
    let input = DMatrix::from_fn(m, n, |i, j| {
        ((i + j + i * j * 3) % 23) as f64 / 23.0 + if i == j { 3. } else { 0. }
    });
    let row_major: Vec<_> = (0..m * n).map(|p| input[(p / n, p % n)]).collect();
    let tensor = Tensor::from_values([m, n], row_major).unwrap();
    let a = faer::MatRef::from_row_major_slice(tensor.storage_slice(), m, n);
    let name = format!("svd_{m}x{n}_f64");
    let get = |v: &Tensor<f64>, i, j| *v.get(&[i, j]).unwrap();
    let s = Svd::factor(&tensor).unwrap();
    let error = validate(
        &input,
        |i, k| get(s.u(), i, k),
        |i| s.singular_values().storage_slice()[i],
        |j, k| get(s.vt(), k, j),
    );
    measure(&name, "kernix", error, || {
        Svd::factor(black_box(&tensor)).unwrap()
    });
    let s = input.clone().svd(true, true);
    let u = s.u.unwrap();
    let vt = s.v_t.unwrap();
    let error = validate(
        &input,
        |i, k| u[(i, k)],
        |i| s.singular_values[i],
        |j, k| vt[(k, j)],
    );
    measure(&name, "nalgebra", error, || {
        black_box(&input).clone().svd(true, true)
    });
    let s = a.thin_svd().unwrap();
    let error = validate(
        &input,
        |i, k| s.U()[(i, k)],
        |i| s.S()[i],
        |j, k| s.V()[(j, k)],
    );
    measure(&name, "faer", error, || black_box(a).thin_svd().unwrap());
    if m != n {
        return;
    }
    let name = format!("symmetric_eigen_{n}_f64");
    let e = SymmetricEigen::factor(&tensor).unwrap();
    let v = |i, k| get(e.vectors(), i, k);
    let error = validate(&input, v, |i| e.values().storage_slice()[i], v);
    measure(&name, "kernix", error, || {
        SymmetricEigen::factor(black_box(&tensor)).unwrap()
    });
    let e = input.clone().symmetric_eigen();
    let v = |i, k| e.eigenvectors[(i, k)];
    let error = validate(&input, v, |i| e.eigenvalues[i], v);
    measure(&name, "nalgebra", error, || {
        black_box(&input).clone().symmetric_eigen()
    });
    let e = a.self_adjoint_eigen(faer::Side::Lower).unwrap();
    let v = |i, k| e.U()[(i, k)];
    let error = validate(&input, v, |i| e.S()[i], v);
    measure(&name, "faer", error, || {
        black_box(a).self_adjoint_eigen(faer::Side::Lower).unwrap()
    });
}

fn sparse() {
    let n = 2048;
    let mut entries = Vec::new();
    for i in 0..n {
        entries.push((i, i, 4.0));
        if i > 0 {
            entries.push((i, i - 1, -1.));
            entries.push((i - 1, i, -1.));
        }
    }
    let trips: Vec<_> = entries
        .iter()
        .map(|&(i, j, v)| faer::sparse::Triplet::new(i, j, v))
        .collect();
    let fa = faer::sparse::SparseRowMat::<usize, f64>::try_new_from_triplets(n, n, &trips).unwrap();
    let a = CsrMatrix::from_triplets([n, n], entries).unwrap();
    let x: Vec<_> = (0..n).map(|i| (i % 31) as f64 / 31.).collect();
    let b: Vec<_> = (0..n)
        .map(|i| {
            4. * x[i] - if i == 0 { 0. } else { x[i - 1] } - if i + 1 == n { 0. } else { x[i + 1] }
        })
        .collect();
    let mut out = vec![f64::NAN; n];
    a.matvec_into(&x, &mut out).unwrap();
    let mut error = 0.;
    for (&actual, &expected) in out.iter().zip(&b) {
        update(&mut error, actual - expected);
    }
    measure("csr_matvec_into_2048_f64", "kernix", error, || {
        a.matvec_into(black_box(&x), black_box(&mut out)).unwrap()
    });
    let mut dest = faer::Mat::from_fn(n, 1, |_, _| f64::NAN);
    let rhs = faer::MatRef::from_row_major_slice(&x, n, 1);
    let mul = |y: &mut faer::Mat<f64>| {
        faer::sparse::linalg::matmul::sparse_dense_matmul(
            y.as_mut(),
            faer::Accum::Replace,
            fa.as_ref(),
            rhs,
            1.,
            faer::Par::Seq,
        )
    };
    mul(&mut dest);
    let mut error = 0.;
    for (i, &expected) in b.iter().enumerate() {
        update(&mut error, dest[(i, 0)] - expected);
    }
    measure("csr_matvec_into_2048_f64", "faer", error, || {
        mul(black_box(&mut dest))
    });
    let fit = a.solve_cg(&b, 1e-12, 128).unwrap();
    assert!(fit.converged());
    let mut error = 0.;
    for (&v, &expected) in fit.solution().storage_slice().iter().zip(&x) {
        update(&mut error, v - expected);
    }
    measure("cg_2048_f64", "kernix", error, || {
        a.solve_cg(black_box(&b), 1e-12, 128).unwrap()
    });
}

fn main() {
    faer::set_global_parallelism(faer::Par::Seq);
    for (m, n) in [(24, 24), (96, 32), (64, 64)] {
        dense(m, n);
    }
    sparse();
}
