//! Thin one-sided Jacobi SVD. No normal equations or dense Gram matrix.
use super::{LinalgError, LinalgFloat, TensorInput, check_finite, eye, householder, jacobi};
use kernix_core::{Order, shape::Kahen, tensor::Tensor};

/// Thin A = U diag(σ) Vᵀ with singular values sorted in descending order.
/// Signs and bases for repeated singular values are not unique.
pub struct Svd<T> {
    u: Tensor<T>,
    values: Tensor<T>,
    vt: Tensor<T>,
}

impl<T: LinalgFloat> Svd<T> {
    /// Factor finite rectangular inputs with arbitrary logical strides.
    /// For r = min(m,n), each sweep costs O(m n r). Three owned buffers
    /// hold the final factors. The iteration fails explicitly if the columns
    /// cannot be orthogonalized in 64 sweeps or required values overflow.
    /// Best suited to small to medium dense matrices.
    ///
    /// ```
    /// use kernix_core::tensor::Tensor;
    /// use kernix_ops::Svd;
    /// let a=Tensor::from_rows([[0.0f64,3.0],[2.0,0.0],[0.0,0.0]])?;
    /// let svd=Svd::factor(&a)?;
    /// assert_eq!(svd.singular_values().storage_slice(), &[3.0,2.0]);
    /// # Ok::<(),Box<dyn std::error::Error>>(())
    /// ```
    pub fn factor<A: TensorInput<T>>(input: &A) -> Result<Self, LinalgError> {
        let &[m, n] = input.dims() else {
            return Err(LinalgError::Invalid("rank-two matrix required"));
        };
        let (r, h) = (m.min(n), m.max(n));
        let mut columns = Tensor::<T>::zeros([r, h])?.into_storage_vec();
        if let Some(data) = input.as_c_contiguous_slice() {
            if data.len() != columns.len() {
                return Err(LinalgError::Invalid(
                    "contiguous capability length mismatch",
                ));
            }
            if m >= n && r != 0 {
                householder::transpose(data, &mut columns, m, n);
            } else {
                columns.copy_from_slice(data);
            }
        } else {
            for j in 0..r {
                for i in 0..h {
                    let indices = if m >= n { [i, j] } else { [j, i] };
                    columns[j * h + i] = *input.get(&indices)?;
                }
            }
        }
        check_finite(&columns)?;
        let mut right = eye::<T>(r)?.into_storage_vec();
        let mut values = Tensor::<T>::zeros([r])?;
        if r != 0 {
            orthogonalize(&mut columns, &mut right, h, r)?;
            let sigma = values.storage_slice_mut();
            for (s, x) in sigma.iter_mut().zip(columns.chunks_exact_mut(h)) {
                *s = jacobi::normalize(x)?;
            }
            for i in 0..r {
                let mut j = i;
                for k in i + 1..r {
                    if sigma[k] > sigma[j] {
                        j = k;
                    }
                }
                if j != i {
                    sigma.swap(i, j);
                    jacobi::swap(&mut columns, h, i, j);
                    jacobi::swap(&mut right, r, i, j);
                }
            }
            if let Some(zero) = sigma.iter().position(|&s| s == T::zero()) {
                complete_basis(&mut columns, h, zero, r)?;
            }
        }
        let (u, vt) = if m >= n {
            (columns, right)
        } else {
            (right, columns)
        };
        Ok(Self {
            u: Tensor::from_vec(u, Kahen::new([m, r])?, Order::F)?,
            values,
            vt: Tensor::from_vec(vt, Kahen::new([r, n])?, Order::C)?,
        })
    }

    /// Column-major left singular vectors, shape `[m,r]`.
    pub fn u(&self) -> &Tensor<T> {
        &self.u
    }
    /// Nonnegative descending singular values, shape `[r]`.
    pub fn singular_values(&self) -> &Tensor<T> {
        &self.values
    }
    /// Row-major transposed right singular vectors, shape `[r,n]`.
    pub fn vt(&self) -> &Tensor<T> {
        &self.vt
    }
}

fn orthogonalize<T: LinalgFloat>(
    columns: &mut [T],
    right: &mut [T],
    h: usize,
    r: usize,
) -> Result<(), LinalgError> {
    let threshold = T::EPSILON * T::from_count(4) * T::from_count(h).sqrt();
    for _ in 0..jacobi::MAX_SWEEPS {
        let mut changed = false;
        for p in 0..r {
            for q in p + 1..r {
                let x = &columns[p * h..(p + 1) * h];
                let y = &columns[q * h..(q + 1) * h];
                let (sx, nx) = jacobi::norm_parts(x);
                let (sy, ny) = jacobi::norm_parts(y);
                if sx == T::zero() || sy == T::zero() {
                    continue;
                }
                let mut inner = T::zero();
                for (&a, &b) in x.iter().zip(y) {
                    inner += (a / sx) * (b / sy);
                }
                if !inner.is_finite() {
                    return Err(LinalgError::NonFinite);
                }
                if inner.abs() <= threshold * nx * ny {
                    continue;
                }
                let scale = if sx > sy { sx } else { sy };
                let (a, b) = (sx / scale, sy / scale);
                let cross = inner * a * b;
                if cross == T::zero() {
                    return Err(LinalgError::Invalid("Jacobi rotation underflow"));
                }
                let (_, c, s) = jacobi::rotation((a * nx) * (a * nx), (b * ny) * (b * ny), cross);
                jacobi::rotate(columns, h, p, q, c, s);
                jacobi::rotate(right, r, p, q, c, s);
                changed = true;
            }
        }
        check_finite(columns)?;
        if !changed {
            return check_finite(right);
        }
    }
    Err(LinalgError::Invalid(
        "one-sided Jacobi iteration did not converge",
    ))
}

/// Two passes of modified Gram-Schmidt on coordinate vectors fill null columns.
/// Use the destination column as scratch, with no dense identity of size h.
fn complete_basis<T: LinalgFloat>(
    columns: &mut [T],
    h: usize,
    first: usize,
    r: usize,
) -> Result<(), LinalgError> {
    let mut axis = 0;
    for i in first..r {
        let (previous, rest) = columns.split_at_mut(i * h);
        let x = &mut rest[..h];
        loop {
            if axis == h {
                return Err(LinalgError::Invalid("unable to complete null space"));
            }
            x.fill(T::zero());
            x[axis] = T::one();
            axis += 1;
            for _ in 0..2 {
                for v in previous.chunks_exact(h) {
                    let mut dot = T::zero();
                    for (&a, &b) in x.iter().zip(v) {
                        dot += a * b;
                    }
                    for (a, &b) in x.iter_mut().zip(v) {
                        *a = *a - dot * b;
                    }
                }
            }
            if jacobi::normalize(x)? > T::EPSILON.sqrt() {
                break;
            }
        }
    }
    Ok(())
}
