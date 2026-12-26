//! Lu.
use super::*;

/// Reusable partial-pivoted square LU: P*A = L*U, with unit diagonal L.
/// Inputs are copied once into packed C-order factors. Pivot cutoff is relative
/// to the maximum absolute input entry; it is a rejection policy, not a condition estimate.
pub struct Lu<T: LinalgFloat> {
    packed: Tensor<T>,
    permutation: Vec<usize>,
    odd: bool,
}
impl<T: LinalgFloat> Lu<T> {
    /// Factor a finite square matrix using partial pivoting and relative cutoff
    /// epsilon*max(n,1). Near-singular matrices can be rejected; use factor_with_tolerance
    /// to choose an explicit policy. See the module's solve/determinant example.
    pub fn factor<A: TensorInput<T>>(input: &A) -> Result<Self, LinalgError> {
        let n = input.dims().first().copied().unwrap_or(0);
        Self::factor_with_tolerance(input, T::EPSILON * T::from_count(n.max(1)))
    }
    /// Factor with finite relative pivot cutoff in [0,1). Zero rejects exact zero
    /// pivots only; callers remain responsible for interpreting ill-conditioned results.
    /// O(n^3) time and O(n^2) copied storage. Arbitrary input strides are respected.
    pub fn factor_with_tolerance<A: TensorInput<T>>(
        input: &A,
        relative_cutoff: T,
    ) -> Result<Self, LinalgError> {
        if !FloatMath::is_finite(relative_cutoff)
            || relative_cutoff < T::zero()
            || relative_cutoff >= T::one()
        {
            return Err(LinalgError::Invalid(
                "relative pivot cutoff must be in [0,1)",
            ));
        }
        let mut packed = copy_matrix(input)?;
        let n = square(&packed)?;
        let cutoff = relative_cutoff * max_abs(packed.storage_slice());
        let mut permutation = Tensor::<usize>::zeros([n])?.into_storage_vec();
        for (i, p) in permutation.iter_mut().enumerate() {
            *p = i;
        }
        let mut odd = false;
        let data = packed.storage_slice_mut();
        for k in 0..n {
            let mut pivot = k;
            for row in k + 1..n {
                if FloatMath::abs(data[row * n + k]) > FloatMath::abs(data[pivot * n + k]) {
                    pivot = row;
                }
            }
            if FloatMath::abs(data[pivot * n + k]) <= cutoff {
                return Err(LinalgError::Singular { pivot: k });
            }
            if pivot != k {
                for j in 0..n {
                    data.swap(k * n + j, pivot * n + j);
                }
                permutation.swap(k, pivot);
                odd = !odd;
            }
            for row in k + 1..n {
                let multiplier = data[row * n + k] / data[k * n + k];
                let (before, tail) = data.split_at_mut(row * n);
                let pivot_row = &before[k * n..(k + 1) * n];
                let row = &mut tail[..n];
                row[k] = multiplier;
                for (value, &p) in row[k + 1..].iter_mut().zip(&pivot_row[k + 1..]) {
                    *value = *value - multiplier * p;
                }
            }
        }
        check_finite(data)?;
        Ok(Self {
            packed,
            permutation,
            odd,
        })
    }
    /// Borrow packed lower/upper factors: diagonal belongs to U; L diagonal is implicit one.
    pub fn packed(&self) -> &Tensor<T> {
        &self.packed
    }
    /// Source row at each row of P*A. Permutation storage is immutable.
    pub fn permutation(&self) -> &[usize] {
        &self.permutation
    }
    /// Solve for one or many RHS columns using the existing factors. RHS shapes are
    /// `[n]` or `[n,k]`; output retains that shape. O(n^2*k), no explicit inverse needed.
    pub fn solve<B: TensorInput<T>>(&self, b: &B) -> Result<Tensor<T>, LinalgError> {
        let n = self.permutation.len();
        let (mut out, columns, shape) = copy_rhs(b, n, Some(&self.permutation))?;
        if !out.is_empty() {
            let a = self.packed.storage_slice();
            if columns <= 4 {
                for row in 0..n {
                    for j in 0..columns {
                        let mut value = out[row * columns + j];
                        for k in 0..row {
                            value = value - a[row * n + k] * out[k * columns + j];
                        }
                        out[row * columns + j] = value;
                    }
                }
                for row in (0..n).rev() {
                    for j in 0..columns {
                        let mut value = out[row * columns + j];
                        for k in row + 1..n {
                            value = value - a[row * n + k] * out[k * columns + j];
                        }
                        out[row * columns + j] = value / a[row * n + row];
                    }
                }
            } else {
                triangular::solve(&mut out, n, columns, true, true, |i, j| a[i * n + j]);
                triangular::solve(&mut out, n, columns, false, false, |i, j| a[i * n + j]);
            }
        }
        check_finite(&out)?;
        Ok(Tensor::from_vec(out, shape, Order::C)?)
    }
    /// Compute the determinant from pivot parity and U diagonal. Empty determinant
    /// is one; an unrepresentable product returns NonFinite. Prefer slogdet for scale.
    pub fn determinant(&self) -> Result<T, LinalgError> {
        let n = self.permutation.len();
        let mut value = if self.odd { -T::one() } else { T::one() };
        for i in 0..n {
            value = value * self.packed.storage_slice()[i * n + i];
        }
        if !FloatMath::is_finite(value) {
            return Err(LinalgError::NonFinite);
        }
        Ok(value)
    }
    /// Return determinant sign (+/-1) and log(abs(det)) without multiplying pivots.
    /// Empty determinant has sign one and log magnitude zero.
    pub fn slogdet(&self) -> (T, T) {
        let n = self.permutation.len();
        let mut sign = if self.odd { -T::one() } else { T::one() };
        let mut log = T::zero();
        for i in 0..n {
            let d = self.packed.storage_slice()[i * n + i];
            if d < T::zero() {
                sign = -sign;
            }
            log += FloatMath::ln(FloatMath::abs(d));
        }
        (sign, log)
    }
    /// Solve against the identity to allocate an inverse. Prefer solve for ordinary
    /// linear systems: forming an inverse costs additional work/storage.
    pub fn inverse(&self) -> Result<Tensor<T>, LinalgError> {
        self.solve(&eye(self.permutation.len())?)
    }
}
/// Solve a finite square linear system using reusable partial-pivoted LU internally.
/// RHS shapes are `[n]` or `[n,k]`. See the module's worked 2x2 example.
pub fn solve<T: LinalgFloat, A: TensorInput<T>, B: TensorInput<T>>(
    a: &A,
    b: &B,
) -> Result<Tensor<T>, LinalgError> {
    Lu::factor(a)?.solve(b)
}
/// Compute a square matrix inverse through pivoted solves. Empty inverse is 0x0.
/// Singular/near-singular matrices return an explicit pivot error.
pub fn inverse<T: LinalgFloat, A: TensorInput<T>>(a: &A) -> Result<Tensor<T>, LinalgError> {
    Lu::factor(a)?.inverse()
}
/// Determinant with exact-zero pivot rejection (no near-singular cutoff). Singular
/// matrices return zero. Products outside the finite dtype range return an error.
pub fn determinant<T: LinalgFloat, A: TensorInput<T>>(a: &A) -> Result<T, LinalgError> {
    match Lu::factor_with_tolerance(a, T::zero()) {
        Ok(lu) => lu.determinant(),
        Err(LinalgError::Singular { .. }) => Ok(T::zero()),
        Err(error) => Err(error),
    }
}
