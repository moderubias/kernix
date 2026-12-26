//! Thin QR factorization and least-squares solves.
use super::*;

#[inline(always)]
fn qr_column<T: LinalgFloat>(
    packed: &mut [T],
    m: usize,
    k: usize,
    target_end: usize,
    tau: &mut T,
) -> Result<(), LinalgError> {
    let mut s = T::zero();
    let mut ssq = T::one();
    for &value in &packed[k * m + k..(k + 1) * m] {
        let v = FloatMath::abs(value);
        if v != T::zero() {
            if s < v {
                let ratio = s / v;
                ssq = T::one() + ssq * ratio * ratio;
                s = v;
            } else {
                let ratio = v / s;
                ssq += ratio * ratio;
            }
        }
    }
    if s == T::zero() {
        return Ok(());
    }
    let unit_norm = FloatMath::sqrt(ssq);
    let norm = s * unit_norm;
    if !FloatMath::is_finite(norm) {
        return Err(LinalgError::NonFinite);
    }
    let a0 = packed[k * m + k];
    let sign = if a0 >= T::zero() { T::one() } else { -T::one() };
    // A rounded subnormal norm can corrupt a dimensionless reflector.
    let weak_norm = norm * T::EPSILON == T::zero();
    let ratio = if weak_norm {
        (a0 / s) / unit_norm
    } else {
        a0 / norm
    };
    let denom = ratio + sign;
    *tau = T::one() + sign * ratio;
    if weak_norm {
        for value in &mut packed[k * m + k + 1..(k + 1) * m] {
            *value = ((*value / s) / unit_norm) / denom;
        }
    } else {
        for value in &mut packed[k * m + k + 1..(k + 1) * m] {
            *value = (*value / norm) / denom;
        }
    }
    packed[k * m + k] = -sign * norm;
    let (done, remaining) = packed[..target_end * m].split_at_mut((k + 1) * m);
    let reflector = &done[k * m + k + 1..(k + 1) * m];
    householder::project(remaining, m, k, reflector, *tau);
    Ok(())
}

/// Thin Householder QR: Q has shape `[m,min(m,n)]`, R `[min(m,n),n]`.
/// Orthogonal reflectors are preferable to normal equations for least-squares accuracy.
/// Input is copied; finite intermediate/output checks reject unrepresentable ranges.
/// Reflector dot products use independent accumulation lanes. Rounding can differ
/// from sequential arithmetic; no bitwise agreement with previous releases is promised.
pub struct Qr<T: LinalgFloat> {
    q: Tensor<T>,
    r: Tensor<T>,
    cutoff: T,
}
impl<T: LinalgFloat> Qr<T> {
    /// Factor a finite rectangular matrix using stable-sign Householder reflectors.
    /// Zero columns are supported. O(m*n*min(m,n)) time; thin Q/R are materialized.
    pub fn factor<A: TensorInput<T>>(input: &A) -> Result<Self, LinalgError> {
        let dims = input.dims();
        if dims.len() != 2 {
            return Err(LinalgError::Invalid("rank-two matrix required"));
        }
        let shape = Kahen::new(dims)?;
        let (m, n) = (dims[0], dims[1]);
        let rank = m.min(n);
        let contiguous = input.as_c_contiguous_slice();
        if let Some(values) = contiguous {
            if values.len() != shape.numel() {
                return Err(LinalgError::Invalid(
                    "contiguous capability length mismatch",
                ));
            }
        }
        if rank == 0 {
            // Avoid dimension-sized loops on valid empty [0,isize::MAX] inputs.
            return Ok(Self {
                q: Tensor::zeros([m, 0])?,
                r: Tensor::zeros([0, n])?,
                cutoff: T::zero(),
            });
        }
        // Pack directly from the validated capability, without a temporary C copy.
        let mut packed = Tensor::<T>::zeros([n, m])?.into_storage_vec();
        if let Some(values) = contiguous {
            check_finite(values)?;
            householder::transpose(values, &mut packed, m, n);
        } else {
            for (col, column) in packed.chunks_exact_mut(m).enumerate() {
                for (row, value) in column.iter_mut().enumerate() {
                    *value = *input.get(&[row, col])?;
                }
            }
            check_finite(&packed)?;
        }
        let scale = max_abs(&packed);
        let cutoff = (T::EPSILON * T::from_count(m.max(n).max(1))) * scale;
        let mut tau = Tensor::<T>::zeros([rank])?.into_storage_vec();
        let blocked = T::HAS_NATIVE_MATMUL && m >= 192 && n >= 128 && m >= n;
        let mut workspace = if blocked {
            Some(blocked_qr::Workspace::new(m, n)?)
        } else {
            None
        };
        let mut q_output = Tensor::<T>::zeros([m, rank])?.into_storage_vec();
        let block = if blocked { blocked_qr::BLOCK } else { 1 };
        for start in (0..rank).step_by(block) {
            let end = (start + block).min(rank);
            for (k, tau_k) in tau.iter_mut().enumerate().take(end).skip(start) {
                qr_column(&mut packed, m, k, if blocked { end } else { n }, tau_k)?;
            }
            if let Some(work) = workspace.as_mut() {
                let prepared = work.prepare(&packed, &tau, start, end, false);
                if end == n {
                    continue;
                }
                let input = crate::MatrixInput::new(
                    &packed,
                    [m - start, n - end],
                    [1, m as isize],
                    end * m + start,
                )?;
                let applied = prepared
                    && work.product(input, n - end, true, &mut q_output)?
                    && blocked_qr::commit(&mut packed, m, start, end, n - end, &mut q_output);
                if !applied {
                    for (k, &tau_k) in tau.iter().enumerate().take(end).skip(start) {
                        let (done, remaining) = packed.split_at_mut(end * m);
                        let reflector = &done[k * m + k + 1..(k + 1) * m];
                        householder::project(remaining, m, k, reflector, tau_k);
                    }
                }
            }
        }
        check_finite(&packed)?;
        let mut r = Tensor::<T>::zeros([rank, n])?;
        for (row, target) in r.storage_slice_mut().chunks_exact_mut(n).enumerate() {
            for col in row..n {
                target[col] = packed[col * m + row];
            }
        }
        // Preserve the factors only until R is extracted. During the reverse
        // sweep later columns already contain Q, earlier ones still contain V.
        let q = &mut packed[..rank * m];
        for start in (0..rank).step_by(block).rev() {
            let end = (start + block).min(rank);
            if let Some(work) = workspace.as_mut() {
                // prepare saves this panel in work.v before we overwrite it.
                let prepared = work.prepare(q, &tau, start, end, true);
                for i in start..end {
                    let col = &mut q[i * m..(i + 1) * m];
                    col.fill(T::zero());
                    col[i] = T::one();
                }
                let input = crate::MatrixInput::new(
                    q,
                    [m - start, rank - start],
                    [1, m as isize],
                    start * m + start,
                )?;
                let applied = prepared
                    && work.product(input, rank - start, false, &mut q_output)?
                    && blocked_qr::commit(q, m, start, start, rank - start, &mut q_output);
                if !applied {
                    for k in (start..end).rev() {
                        householder::project(&mut q[k * m..], m, k, work.reflector(k), tau[k]);
                    }
                }
            } else {
                householder::generate(q, m, start, tau[start]);
            }
        }
        householder::transpose(q, &mut q_output, rank, m);
        let q = q_output;
        check_finite(&q)?;
        Ok(Self {
            q: Tensor::from_vec(q, Kahen::new([m, rank])?, Order::C)?,
            r,
            cutoff,
        })
    }
    /// Borrow thin orthonormal Q. No allocation occurs in this inspector.
    pub fn q(&self) -> &Tensor<T> {
        &self.q
    }
    /// Borrow upper trapezoidal R. No allocation occurs in this inspector.
    pub fn r(&self) -> &Tensor<T> {
        &self.r
    }
    /// Solve a full-column-rank least-squares system with m>=n. Under-determined or
    /// rank-deficient systems fail explicitly; use PivotedQr for minimum-norm solving.
    /// RHS shapes are `[m]` or `[m,k]`; output is `[n]` or `[n,k]`.
    pub fn solve_least_squares<B: TensorInput<T>>(&self, b: &B) -> Result<Tensor<T>, LinalgError> {
        let (m, n) = (self.q.shape().dims()[0], self.r.shape().dims()[1]);
        if m < n {
            return Err(LinalgError::Invalid(
                "least squares requires rows >= columns",
            ));
        }
        rhs(b, m)?;
        for i in 0..n {
            if FloatMath::abs(self.r.storage_slice()[i * n + i]) <= self.cutoff {
                return Err(LinalgError::Singular { pivot: i });
            }
        }
        let mut out = crate::matmul(&self.q.transpose()?, b)?;
        let columns = if b.dims().len() == 1 { 1 } else { b.dims()[1] };
        let r = self.r.storage_slice();
        let values = out.storage_slice_mut();
        if columns <= 4 {
            if !values.is_empty() {
                for row in (0..n).rev() {
                    for j in 0..columns {
                        let mut value = values[row * columns + j];
                        for k in row + 1..n {
                            value = value - r[row * n + k] * values[k * columns + j];
                        }
                        values[row * columns + j] = value / r[row * n + row];
                    }
                }
            }
        } else {
            triangular::solve(values, n, columns, false, false, |i, j| r[i * n + j]);
        }
        check_finite(values)?;
        Ok(out)
    }
}
/// Rectangular full-column-rank least squares using Householder QR, avoiding A^T*A.
/// Under-determined/rank-deficient systems return errors; see Qr::solve_least_squares.
pub fn least_squares<T: LinalgFloat, A: TensorInput<T>, B: TensorInput<T>>(
    a: &A,
    b: &B,
) -> Result<Tensor<T>, LinalgError> {
    Qr::factor(a)?.solve_least_squares(b)
}
