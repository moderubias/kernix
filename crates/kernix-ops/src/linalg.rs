//! Dense numerical linear algebra: pivoted LU, Cholesky, Householder QR and solves.
//!
//! ```
//! use kernix_core::{Order,shape::Kahen,tensor::Tensor};
//! use kernix_ops::linalg::{solve,Lu,Cholesky,Qr};
//! let a=Tensor::from_vec(vec![4.0f64,1.0,1.0,3.0],Kahen::new([2,2])?,Order::C)?;
//! let b=Tensor::from_vec(vec![1.0,2.0],Kahen::new([2])?,Order::C)?;
//! let x=solve(&a,&b)?;
//! assert!((x.storage_slice()[0]-1.0/11.0).abs()<1e-14);
//! let lu=Lu::factor(&a)?;assert!((lu.determinant()?-11.0).abs()<1e-14);
//! let chol=Cholesky::factor(&a)?;let other=chol.solve(&b)?;
//! assert!((other.storage_slice()[1]-7.0/11.0).abs()<1e-14);
//! let qr=Qr::factor(&a)?;assert_eq!(qr.q().shape().dims(),&[2,2]);
//! # Ok::<(),Box<dyn std::error::Error>>(())
//! ```
use crate::{FloatMath, MatmulElement, OpsError, TensorInput};
use alloc::vec::Vec;
use core::mem::align_of;
use kernix_core::{
    Order,
    shape::{Kahen, ShapeError},
    tensor::{Tensor, TensorError},
};
use thiserror::Error;

mod pivoted_qr;
pub use pivoted_qr::PivotedQr;
mod blocked_cholesky;
mod blocked_qr;
mod eigen;
mod jacobi;
mod svd;
pub use eigen::SymmetricEigen;
pub use svd::Svd;
mod cholesky_update;
mod householder;
mod rz;
mod triangular;
mod tridiagonal;

mod diagnostics;
pub use diagnostics::{
    RefinedSolution, RefinementTermination, condition_number_one, reciprocal_condition_number_one,
    solve_refined,
};

/// Floating element capability for finite dense decompositions (f32/f64 provided).
pub trait LinalgFloat: FloatMath + MatmulElement {
    /// Distance from one to the next representable value in this dtype.
    const EPSILON: Self;
}
impl LinalgFloat for f32 {
    const EPSILON: Self = f32::EPSILON;
}
impl LinalgFloat for f64 {
    const EPSILON: Self = f64::EPSILON;
}
/// Checked decomposition/solve failure, with a failing pivot when relevant.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum LinalgError {
    /// Shape geometry validation failed.
    #[error(transparent)]
    Shape(#[from] ShapeError),
    /// Tensor construction or indexing failed.
    #[error(transparent)]
    Tensor(#[from] TensorError),
    /// A numerical tensor operation failed.
    #[error(transparent)]
    Ops(#[from] OpsError),
    /// Rank, dimensions or tolerance violate this operation's contract.
    #[error("invalid linear algebra parameter: {0}")]
    Invalid(&'static str),
    /// A pivot is zero or below the caller's relative cutoff.
    #[error("singular/rank-deficient matrix at pivot {pivot}")]
    Singular {
        /// Zero-based diagonal pivot index.
        pivot: usize,
    },
    /// A symmetric matrix has a nonpositive Cholesky pivot.
    #[error("matrix is not positive definite at pivot {pivot}")]
    NotPositiveDefinite {
        /// Zero-based diagonal pivot index.
        pivot: usize,
    },
    /// Opposite-triangle values differ beyond the scaled symmetry tolerance.
    #[error("matrix is not symmetric at ({row},{column})")]
    NotSymmetric {
        /// Row of the offending off-diagonal value.
        row: usize,
        /// Column of the offending off-diagonal value.
        column: usize,
    },
    /// Input or a required intermediate/result is outside the finite dtype range.
    #[error("nonfinite input or unrepresentable linear algebra intermediate")]
    NonFinite,
}
fn check_finite<T: FloatMath>(data: &[T]) -> Result<(), LinalgError> {
    if !crate::all_finite(data) {
        Err(LinalgError::NonFinite)
    } else {
        Ok(())
    }
}
fn copy_matrix<T: LinalgFloat, A: TensorInput<T>>(a: &A) -> Result<Tensor<T>, LinalgError> {
    if a.dims().len() != 2 {
        return Err(LinalgError::Invalid("rank-two matrix required"));
    }
    let a = if let Some(values) = a.as_c_contiguous_slice() {
        let shape = Kahen::new(a.dims())?;
        if values.len() != shape.numel() {
            return Err(TensorError::ElementCountMismatch {
                expected: shape.numel(),
                actual: values.len(),
            }
            .into());
        }
        let mut out = Tensor::<T>::zeros(a.dims())?;
        out.storage_slice_mut().copy_from_slice(values);
        out
    } else {
        crate::map(a, |v| *v)?
    };
    check_finite(a.storage_slice())?;
    Ok(a)
}
fn square<T: LinalgFloat>(a: &Tensor<T>) -> Result<usize, LinalgError> {
    let d = a.shape().dims();
    if d[0] != d[1] {
        Err(LinalgError::Invalid("square matrix required"))
    } else {
        Ok(d[0])
    }
}
fn max_abs<T: LinalgFloat>(data: &[T]) -> T {
    data.iter().fold(T::zero(), |m, &v| {
        let v = FloatMath::abs(v);
        if v > m { v } else { m }
    })
}
// Independent lanes remove the long dependency chain in reflector dot products.
// If regrouping overflows, retry the original ordered arithmetic before rejecting
// the factorization. Ordinary rounding can differ; decomposition tolerances apply.
#[inline(always)]
fn reflector_dot<T: LinalgFloat>(head: T, v: &[T], x: &[T]) -> T {
    let mut sums = [T::zero(); 4];
    let mut vs = v.chunks_exact(4);
    let mut xs = x.chunks_exact(4);
    for (v, x) in vs.by_ref().zip(xs.by_ref()) {
        for lane in 0..4 {
            sums[lane] += v[lane] * x[lane];
        }
    }
    let mut dot = head + ((sums[0] + sums[1]) + (sums[2] + sums[3]));
    for (&v, &x) in vs.remainder().iter().zip(xs.remainder()) {
        dot += v * x;
    }
    if !FloatMath::is_finite(dot) {
        dot = head;
        for (&v, &x) in v.iter().zip(x) {
            dot += v * x;
        }
    }
    dot
}

#[inline(always)]
fn apply_reflector<T: LinalgFloat>(column: &mut [T], reflector: &[T], tau: T) {
    let dot = reflector_dot(column[0], reflector, &column[1..]);
    let d = tau * dot;
    if FloatMath::is_finite(d) {
        column[0] = column[0] - d;
        for (&v, x) in reflector.iter().zip(&mut column[1..]) {
            *x = *x - v * d;
        }
    } else {
        // tau lies in [1,2]. Splitting its product retains representable results
        // when tau*dot would overflow, e.g. reflecting a column near f64::MAX.
        let second = (tau - T::one()) * dot;
        column[0] = (column[0] - dot) - second;
        for (&v, x) in reflector.iter().zip(&mut column[1..]) {
            *x = (*x - v * dot) - v * second;
        }
    }
}

fn rhs<T: LinalgFloat, B: TensorInput<T>>(
    b: &B,
    rows: usize,
) -> Result<(Vec<T>, usize, Kahen), LinalgError> {
    copy_rhs(b, rows, None)
}

fn copy_rhs<T: LinalgFloat, B: TensorInput<T>>(
    b: &B,
    rows: usize,
    permutation: Option<&[usize]>,
) -> Result<(Vec<T>, usize, Kahen), LinalgError> {
    use kernix_core::storage::StorageError;

    let dims = b.dims();
    if !(dims.len() == 1 || dims.len() == 2) || dims[0] != rows {
        return Err(LinalgError::Invalid(
            "RHS must have shape [rows] or [rows,columns]",
        ));
    }
    let shape = Kahen::new(dims)?;
    let columns = if dims.len() == 1 { 1 } else { dims[1] };
    let contiguous = b.as_c_contiguous_slice();
    let len = shape.numel();
    if let Some(source) = contiguous {
        if source.len() != len {
            return Err(LinalgError::Invalid(
                "contiguous capability length mismatch",
            ));
        }
        check_finite(source)?;
    }
    let mut values = Vec::new();
    let element_size = core::mem::size_of::<T>();
    let bytes = len
        .checked_mul(element_size)
        .filter(|&bytes| bytes <= isize::MAX as usize)
        .ok_or(TensorError::Storage(StorageError::CapacityOverflow {
            len,
            element_size,
        }))?;
    values.try_reserve_exact(len).map_err(|_| {
        TensorError::Storage(StorageError::AllocationFailed {
            bytes,
            alignment: align_of::<T>(),
        })
    })?;
    if len == 0 {
        return Ok((values, columns, shape));
    }
    // Gather directly into the solve buffer, without materializing both B and P*B.
    if let Some(source) = contiguous {
        if let Some(indices) = permutation {
            for &row in indices {
                values.extend_from_slice(&source[row * columns..(row + 1) * columns]);
            }
        } else {
            values.extend_from_slice(source);
        }
        return Ok((values, columns, shape));
    }
    for i in 0..rows {
        let row = permutation.map_or(i, |indices| indices[i]);
        for column in 0..columns {
            values.push(if dims.len() == 1 {
                *b.get(&[row])?
            } else {
                *b.get(&[row, column])?
            });
        }
    }
    check_finite(&values)?;
    Ok((values, columns, shape))
}
/// Allocate a C-order floating identity matrix. The empty 0x0 identity is valid.
///
/// ```
/// assert_eq!(kernix_ops::linalg::eye::<f64>(2)?.storage_slice(),&[1.0,0.0,0.0,1.0]);
/// # Ok::<(),kernix_ops::linalg::LinalgError>(())
/// ```
pub fn eye<T: LinalgFloat>(n: usize) -> Result<Tensor<T>, LinalgError> {
    Ok(Tensor::from_fn(
        Kahen::new([n, n])?,
        Order::C,
        align_of::<T>(),
        |i| if i[0] == i[1] { T::one() } else { T::zero() },
    )?)
}
/// Stable L2 norm of A*x-b for explicitly matching output/RHS shapes. This is an
/// absolute residual, not a condition number or a guarantee of small forward error.
pub fn residual_norm<T: LinalgFloat, A: TensorInput<T>, X: TensorInput<T>, B: TensorInput<T>>(
    a: &A,
    x: &X,
    b: &B,
) -> Result<T, LinalgError> {
    let product = crate::matmul(a, x)?;
    if product.shape().dims() != b.dims() {
        return Err(LinalgError::Invalid("residual RHS shape mismatch"));
    }
    Ok(crate::l2_norm_all(&crate::sub(&product, b)?)?)
}

#[cfg(test)]
mod reflector_tests {
    #[test]
    fn regrouping_overflow_retries_ordered_cancellation() {
        let x = [
            f64::MAX,
            -f64::MAX,
            f64::MAX,
            -f64::MAX,
            f64::MAX,
            -f64::MAX,
            f64::MAX,
            -f64::MAX,
        ];
        assert_eq!(super::reflector_dot(0.0, &[1.0; 8], &x), 0.0);
    }
}

mod lu;
pub use lu::{Lu, determinant, inverse, solve};
mod cholesky;
pub use cholesky::Cholesky;
mod qr;
pub use qr::{Qr, least_squares};
