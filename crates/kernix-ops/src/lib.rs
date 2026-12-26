#![cfg_attr(not(feature = "std"), no_std)]
//! CPU reference implementations of Kernix N-D operations.
//!
//! Operations use logical indexing, so C/F layouts, negative strides,
//! broadcasting, and borrowed views have identical mathematical semantics.
//! Results use freshly allocated C-contiguous host tensors. An accelerated
//! kernel planner can replace execution without changing the public API.

extern crate alloc;

mod ops;
pub use ops::*;

/// Common tensor types and traits for concise CPU-operation applications.
/// This intentionally does not glob-import hundreds of operations.
pub mod prelude {
    pub use crate::{CsrMatrix, FloatMath, Matrix, MatrixStorage, TensorInput, TensorOutput};
    pub use kernix_core::{
        layout::{Layout, Order},
        shape::{Kahen, Kotei, Shape},
        tensor::{Tensor, TensorView, TensorViewMut},
    };
}

#[cfg(feature = "accelerate")]
pub mod accelerate;
pub mod execution;

pub mod neural;
pub mod vision;

pub mod linalg;

/// Compressed matrices and automatic dense/CSR execution.
pub mod sparse;
pub use sparse::{CgSolution, CscView, CsrMatrix, Matrix, MatrixStorage, SparseError};

pub use linalg::{
    Cholesky, LinalgError, LinalgFloat, Lu, PivotedQr, Qr, RefinedSolution, RefinementTermination,
    Svd, SymmetricEigen, condition_number_one, determinant, inverse, least_squares,
    reciprocal_condition_number_one, residual_norm, solve, solve_refined,
};

// Evaluate independent predicates together so finite validation can use SIMD.
// Bound the extra work on invalid input to one block. Never reduce magnitudes
// first: an unordered NaN comparison could hide a nonfinite element.
fn all_finite<T: FloatMath>(values: &[T]) -> bool {
    #[inline(always)]
    fn blocks<T: FloatMath>(values: &[T]) -> bool {
        values
            .chunks(256)
            .all(|block| block.iter().fold(true, |valid, &x| valid & x.is_finite()))
    }

    #[cfg(all(feature = "std", target_arch = "x86_64", not(miri)))]
    if values.len() >= 32 && std::arch::is_x86_feature_detected!("avx2") {
        #[target_feature(enable = "avx2")]
        unsafe fn vector<T: FloatMath>(values: &[T]) -> bool {
            blocks(values)
        }
        // SAFETY: CPU and OS support checked above. No layout or alignment casts.
        return unsafe { vector(values) };
    }
    blocks(values)
}

#[cfg(test)]
mod finite_tests {
    use super::all_finite;

    #[test]
    fn rejects_nonfinite_values_across_blocks_and_tails() {
        for len in [0, 1, 31, 32, 33, 255, 256, 257, 513] {
            let mut xs = alloc::vec![f64::MAX; len];
            let mut ys = alloc::vec![f32::from_bits(1); len];
            assert!(all_finite(&xs) && all_finite(&ys));
            for i in 0..len {
                xs[i] = if i % 2 == 0 {
                    f64::NAN
                } else {
                    f64::NEG_INFINITY
                };
                ys[i] = if i % 2 == 0 { f32::INFINITY } else { f32::NAN };
                assert!(!all_finite(&xs) && !all_finite(&ys));
                xs[i] = f64::MAX;
                ys[i] = f32::from_bits(1);
            }
        }
    }
}
