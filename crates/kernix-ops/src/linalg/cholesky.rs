//! Cholesky.
use super::*;

/// Lower Cholesky factor L for a finite symmetric positive-definite matrix A=L*L^T.
/// Opposite triangles must agree within epsilon*max(n,1)*max(abs(A)); within that
/// tolerance the lower triangle is authoritative. No hidden diagonal jitter is added.
pub struct Cholesky<T: LinalgFloat> {
    lower: Tensor<T>,
}
impl<T: LinalgFloat> Cholesky<T> {
    /// Factor a finite symmetric positive-definite matrix. Nonpositive pivots and
    /// nonsymmetric inputs return contextual errors. O(n^3) time, O(n^2) storage.
    pub fn factor<A: TensorInput<T>>(input: &A) -> Result<Self, LinalgError> {
        let mut a = copy_matrix(input)?;
        let n = square(&a)?;
        let data = a.storage_slice();
        let tol = (T::EPSILON * T::from_count(n.max(1))) * max_abs(data);
        for row in 0..n {
            for col in 0..row {
                if FloatMath::abs(data[row * n + col] - data[col * n + row]) > tol {
                    return Err(LinalgError::NotSymmetric { row, column: col });
                }
            }
        }
        // Reuse the checked input copy as output. Large native-capable matrices
        // use bounded left-looking block updates; smaller matrices retain their
        // column/row kernels. Every range retry retains the original current entry.
        let data = a.storage_slice_mut();
        if n >= 192 && T::HAS_NATIVE_MATMUL {
            blocked_cholesky::factor(data, n)?;
        } else if n <= 96 && n != 0 {
            let mut workspace = Tensor::<T>::zeros([n])?;
            let column = workspace.storage_slice_mut();
            for k in 0..n {
                let value = data[k * n + k];
                if value <= T::zero() {
                    return Err(LinalgError::NotPositiveDefinite { pivot: k });
                }
                let diagonal = FloatMath::sqrt(value);
                data[k * n + k] = diagonal;
                for row in k + 1..n {
                    column[row] = data[row * n + k] / diagonal;
                    data[row * n + k] = column[row];
                }
                for row in k + 1..n {
                    let multiplier = column[row];
                    for (value, &other) in data[row * n + k + 1..row * n + row + 1]
                        .iter_mut()
                        .zip(&column[k + 1..row + 1])
                    {
                        *value = *value - multiplier * other;
                    }
                }
            }
        } else {
            for row in 0..n {
                let (previous, rest) = data.split_at_mut(row * n);
                let current = &mut rest[..n];
                for col in 0..=row {
                    let other = if row == col {
                        &current[..col]
                    } else {
                        &previous[col * n..col * n + col]
                    };
                    let original = current[col];
                    let mut value = original - reflector_dot(T::zero(), &current[..col], other);
                    if !FloatMath::is_finite(value) || (row == col && value <= T::zero()) {
                        value = original;
                        for (&x, &y) in current[..col].iter().zip(other) {
                            value = value - x * y;
                        }
                    }
                    if row == col {
                        if value <= T::zero() {
                            return Err(LinalgError::NotPositiveDefinite { pivot: row });
                        }
                        current[col] = FloatMath::sqrt(value);
                    } else {
                        current[col] = value / previous[col * n + col];
                    }
                }
            }
        }
        if n != 0 {
            for (i, row) in data.chunks_exact_mut(n).enumerate() {
                row[i + 1..].fill(T::zero());
            }
        }
        check_finite(data)?;
        Ok(Self { lower: a })
    }
    /// Borrow the C-order lower triangular factor (upper triangle is exactly zero).
    pub fn lower(&self) -> &Tensor<T> {
        &self.lower
    }
    /// Factor `A + x*x^T` from this factor of A, in O(n²) time.
    ///
    /// Returns a new factor; this factor and x remain unchanged, including on
    /// failure. x must be a finite rank-one tensor of length n; strided vectors
    /// are supported. Allocates an n×n factor and an n-element rotation workspace.
    /// Rotations avoid explicitly forming A or squaring large entries of x.
    /// Required intermediates and the resulting factor must remain finite.
    ///
    /// ```
    /// use kernix_core::tensor::Tensor;
    /// use kernix_ops::linalg::Cholesky;
    /// let a=Tensor::from_rows([[2.0f64,0.0],[0.0,3.0]])?;
    /// let factor=Cholesky::factor(&a)?;
    /// let updated=factor.rank_one_update(&Tensor::from_values([2],vec![1.0,0.0])?)?;
    /// let x=updated.solve(&Tensor::from_values([2],vec![3.0,6.0])?)?;
    /// assert!((x.storage_slice()[0]-1.0).abs()<1e-14);
    /// assert!((x.storage_slice()[1]-2.0).abs()<1e-14);
    /// # Ok::<(),Box<dyn std::error::Error>>(())
    /// ```
    pub fn rank_one_update<V: TensorInput<T>>(&self, x: &V) -> Result<Self, LinalgError> {
        Ok(Self {
            lower: cholesky_update::modify(&self.lower, x, false)?,
        })
    }
    /// Factor `A - x*x^T` in O(n²), rejecting nonpositive pivots explicitly.
    ///
    /// Returns a new factor and leaves both inputs unchanged on every error.
    /// x must be a finite vector of length n. Allocates an n×n output and
    /// n-element workspace. Near the positive-definite boundary, rounding and
    /// conditioning can limit accuracy or cause rejection; no jitter is added.
    /// Nonfinite or unrepresentable intermediates return `LinalgError::NonFinite`.
    pub fn rank_one_downdate<V: TensorInput<T>>(&self, x: &V) -> Result<Self, LinalgError> {
        Ok(Self {
            lower: cholesky_update::modify(&self.lower, x, true)?,
        })
    }
    /// Solve one or multiple RHS columns using L followed by L^T. O(n^2*k).
    pub fn solve<B: TensorInput<T>>(&self, b: &B) -> Result<Tensor<T>, LinalgError> {
        let n = self.lower.shape().dims()[0];
        let (mut out, columns, shape) = rhs(b, n)?;
        let l = self.lower.storage_slice();
        if columns <= 4 {
            if !out.is_empty() {
                for row in 0..n {
                    for j in 0..columns {
                        let mut value = out[row * columns + j];
                        for k in 0..row {
                            value = value - l[row * n + k] * out[k * columns + j];
                        }
                        out[row * columns + j] = value / l[row * n + row];
                    }
                }
                for row in (0..n).rev() {
                    for j in 0..columns {
                        let mut value = out[row * columns + j];
                        for k in row + 1..n {
                            value = value - l[k * n + row] * out[k * columns + j];
                        }
                        out[row * columns + j] = value / l[row * n + row];
                    }
                }
            }
        } else {
            triangular::solve(&mut out, n, columns, true, false, |i, j| l[i * n + j]);
            triangular::solve(&mut out, n, columns, false, false, |i, j| l[j * n + i]);
        }
        check_finite(&out)?;
        Ok(Tensor::from_vec(out, shape, Order::C)?)
    }
}
