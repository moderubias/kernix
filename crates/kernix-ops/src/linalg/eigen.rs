//! Symmetric eigendecomposition using cyclic Jacobi sweeps.
use super::{
    LinalgError, LinalgFloat, TensorInput, check_finite, copy_matrix, eye, jacobi, max_abs, square,
};
use kernix_core::{Order, shape::Kahen, tensor::Tensor};

/// Real symmetric eigendecomposition A = V diag(λ) Vᵀ.
///
/// V is column-major, with eigenvectors as columns and eigenvalues in
/// ascending order. Signs and bases of repeated eigenspaces are not unique.
pub struct SymmetricEigen<T> {
    values: Tensor<T>,
    vectors: Tensor<T>,
}

impl<T: LinalgFloat> SymmetricEigen<T> {
    /// Decompose a finite square matrix. The lower triangle is authoritative
    /// after checking symmetry with the Cholesky tolerance. Cyclic sweeps
    /// cost O(n³) each and use O(n²) memory. Returns an error after 64 sweeps
    /// without convergence. Empty and one-element matrices are accepted.
    ///
    /// ```
    /// use kernix_core::tensor::Tensor;
    /// use kernix_ops::SymmetricEigen;
    /// let a=Tensor::from_rows([[2.0f64,1.0],[1.0,2.0]])?;
    /// let eig=SymmetricEigen::factor(&a)?;
    /// assert_eq!(eig.values().storage_slice(), &[1.0,3.0]);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn factor<A: TensorInput<T>>(input: &A) -> Result<Self, LinalgError> {
        let mut a = copy_matrix(input)?;
        let n = square(&a)?;
        let data = a.storage_slice_mut();
        let tolerance = T::EPSILON * T::from_count(n.max(1)) * max_abs(data);
        for i in 0..n {
            for j in 0..i {
                let value = data[i * n + j];
                if (value - data[j * n + i]).abs() > tolerance {
                    return Err(LinalgError::NotSymmetric { row: i, column: j });
                }
                data[j * n + i] = value;
            }
        }
        let mut vectors = eye::<T>(n)?.into_storage_vec();
        let mut converged = false;
        for _ in 0..jacobi::MAX_SWEEPS {
            let mut changed = false;
            for p in 0..n {
                for q in p + 1..n {
                    let off = data[p * n + q];
                    if off == T::zero() {
                        continue;
                    }
                    let (a, b) = (data[p * n + p], data[q * n + q]);
                    let scale = max_abs(&[a, b, off]);
                    if off.abs() / scale <= T::EPSILON {
                        continue;
                    }
                    let (t, c, s) = jacobi::rotation(a / scale, b / scale, off / scale);
                    data[p * n + p] = a - t * off;
                    data[q * n + q] = b + t * off;
                    data[p * n + q] = T::zero();
                    data[q * n + p] = T::zero();
                    for i in 0..n {
                        if i == p || i == q {
                            continue;
                        }
                        let (x, y) = (data[p * n + i], data[q * n + i]);
                        let (u, v) = (c * x - s * y, s * x + c * y);
                        data[p * n + i] = u;
                        data[i * n + p] = u;
                        data[q * n + i] = v;
                        data[i * n + q] = v;
                    }
                    jacobi::rotate(&mut vectors, n, p, q, c, s);
                    changed = true;
                }
            }
            check_finite(data)?;
            if !changed {
                converged = true;
                break;
            }
        }
        if !converged {
            return Err(LinalgError::Invalid(
                "symmetric Jacobi iteration did not converge",
            ));
        }
        check_finite(&vectors)?;
        let mut values = Tensor::<T>::zeros([n])?;
        let d = values.storage_slice_mut();
        for i in 0..n {
            d[i] = data[i * n + i];
        }
        for i in 0..n {
            let mut j = i;
            for k in i + 1..n {
                if d[k] < d[j] {
                    j = k;
                }
            }
            if j != i {
                d.swap(i, j);
                jacobi::swap(&mut vectors, n, i, j);
            }
        }
        Ok(Self {
            values,
            vectors: Tensor::from_vec(vectors, Kahen::new([n, n])?, Order::F)?,
        })
    }

    /// Ascending eigenvalues of shape `[n]`.
    pub fn values(&self) -> &Tensor<T> {
        &self.values
    }
    /// Column-major orthonormal eigenvectors of shape `[n,n]`.
    pub fn vectors(&self) -> &Tensor<T> {
        &self.vectors
    }
}
