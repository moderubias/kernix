//! Conjugate gradients with bounded scratch and explicit residual verification.
use super::{CsrMatrix, SparseError, finite, reserve};
use crate::linalg::LinalgFloat;
use kernix_core::tensor::Tensor;

/// Final iterate at convergence or the iteration limit.
#[derive(Debug)]
pub struct CgSolution<T> {
    solution: Tensor<T>,
    iterations: usize,
    relative_residual: T,
    converged: bool,
}

impl<T: Copy> CgSolution<T> {
    /// Borrow the length-n solution vector.
    pub fn solution(&self) -> &Tensor<T> {
        &self.solution
    }
    /// Take ownership of the solution without copying the data.
    pub fn into_solution(self) -> Tensor<T> {
        self.solution
    }
    /// Number of completed steps. The initial solution is zero.
    pub fn iterations(&self) -> usize {
        self.iterations
    }
    /// Recomputed Euclidean residual divided by the RHS norm, or zero for a zero RHS.
    pub fn relative_residual(&self) -> T {
        self.relative_residual
    }
    /// True only when the recomputed residual meets the requested tolerance.
    pub fn converged(&self) -> bool {
        self.converged
    }
}

fn dot<T: LinalgFloat>(x: &[T], y: &[T]) -> Result<T, SparseError> {
    let mut sum = T::zero();
    for (&a, &b) in x.iter().zip(y) {
        sum += a * b;
    }
    if !sum.is_finite() {
        return Err(SparseError::NonFinite);
    }
    Ok(sum)
}

impl<T: LinalgFloat> CsrMatrix<T> {
    fn apply(&self, x: &[T], out: &mut [T]) -> Result<(), SparseError> {
        for (row, value) in self.ptr.windows(2).zip(out.iter_mut()) {
            let mut sum = T::zero();
            for p in row[0]..row[1] {
                sum += self.values[p] * x[self.indices[p]];
            }
            *value = sum;
        }
        finite(out)
    }

    /// Compute CSR times a contiguous vector into existing storage, with no
    /// allocation. Lengths and finiteness are checked before writing. On
    /// arithmetic overflow the result may already have been written.
    pub fn matvec_into(&self, x: &[T], out: &mut [T]) -> Result<(), SparseError> {
        if [out.len(), x.len()] != self.shape {
            return Err(SparseError::Invalid("matvec length mismatch"));
        }
        finite(&self.values)?;
        finite(x)?;
        self.apply(x, out)
    }

    fn check_cg(&self) -> Result<T, SparseError> {
        finite(&self.values)?;
        let mut largest = T::zero();
        for (i, row) in self.ptr.windows(2).enumerate() {
            let diagonal = self.get(i, i)?.copied().unwrap_or_else(T::zero);
            if diagonal <= T::zero() {
                return Err(SparseError::Invalid("CG requires a positive diagonal"));
            }
            if diagonal > largest {
                largest = diagonal;
            }
            for p in row[0]..row[1] {
                let j = self.indices[p];
                if self.values[p] != T::zero() && self.get(j, i)? != Some(&self.values[p]) {
                    return Err(SparseError::Invalid("CG requires a symmetric matrix"));
                }
            }
        }
        Ok(largest)
    }

    // Keep ordinary systems and well-scaled directions of ill-conditioned
    // systems on the original path. If pᵀAp or the step length is out of
    // range, scale Ap and the denominator together. Final verification
    // always uses the unscaled matrix and solution.
    fn cg_step(&self, p: &[T], ap: &mut [T], rr: T, largest: T) -> Result<(T, T), SparseError> {
        let mut divisor = largest;
        if self.apply(p, ap).is_ok() {
            if let Ok(curvature) = dot(p, ap) {
                if curvature > T::zero() {
                    let alpha = rr / curvature;
                    if alpha.is_finite() && alpha > T::zero() {
                        return Ok((alpha, T::one()));
                    }
                } else if curvature < T::zero() {
                    return Err(SparseError::Invalid(
                        "nonpositive CG curvature or numerical breakdown",
                    ));
                }
            }
            // Use the active direction rather than an unrelated huge diagonal.
            let norm = ap
                .iter()
                .fold(T::zero(), |s, &x| if x.abs() > s { x.abs() } else { s });
            if norm > T::zero() {
                divisor = norm;
            }
        }
        // Recompute from the finite operands so a rounded subnormal entry of
        // Ap is not magnified. For SPD the largest diagonal bounds all entries.
        for (row, value) in self.ptr.windows(2).zip(ap.iter_mut()) {
            let mut sum = T::zero();
            for j in row[0]..row[1] {
                let x = p[self.indices[j]];
                if x != T::zero() {
                    sum += (self.values[j] / divisor) * x;
                }
            }
            *value = sum;
        }
        finite(ap)?;
        let curvature = dot(p, ap)?;
        if curvature <= T::zero() {
            return Err(SparseError::Invalid(
                "nonpositive CG curvature or numerical breakdown",
            ));
        }
        let alpha = rr / curvature;
        if !alpha.is_finite() || alpha == T::zero() {
            return Err(SparseError::NonFinite);
        }
        Ok((alpha, divisor))
    }

    /// Solve a symmetric positive-definite system with conjugate gradients.
    /// The caller guarantees positive definiteness. Exact symmetry, a positive
    /// diagonal and positive curvature along encountered directions are checked.
    /// Relative tolerance must be finite in [0,1). A zero limit returns the
    /// initial iterate. Inspect [CgSolution::converged] before using the result.
    /// Three length-n scratch vectors are reserved together. No dense matrix
    /// and no per-iteration buffers are allocated. Work per step is O(n + nnz).
    /// The input is scaled by its largest magnitude to avoid squaring extreme
    /// RHS values. Unrepresentable intermediate results are errors.
    ///
    /// ```
    /// use kernix_ops::CsrMatrix;
    /// let a=CsrMatrix::from_parts([2,2],vec![0,2,4],vec![0,1,0,1],vec![4.0f64,1.,1.,3.])?;
    /// let fit=a.solve_cg(&[1.,2.],1e-12,8)?;
    /// assert!(fit.converged());
    /// # Ok::<(),kernix_ops::SparseError>(())
    /// ```
    pub fn solve_cg(
        &self,
        b: &[T],
        tolerance: T,
        max_iterations: usize,
    ) -> Result<CgSolution<T>, SparseError> {
        let n = b.len();
        if self.shape != [n, n] {
            return Err(SparseError::Invalid(
                "CG expects a square system matching the RHS",
            ));
        }
        if !tolerance.is_finite() || tolerance < T::zero() || tolerance >= T::one() {
            return Err(SparseError::Invalid(
                "CG relative tolerance must be in [0,1)",
            ));
        }
        finite(b)?;
        let largest = self.check_cg()?;
        let scale = b
            .iter()
            .fold(T::zero(), |s, &x| if x.abs() > s { x.abs() } else { s });
        let mut solution = Tensor::<T>::zeros([n])?;
        if scale == T::zero() || max_iterations == 0 {
            let converged = scale == T::zero();
            return Ok(CgSolution {
                solution,
                iterations: 0,
                relative_residual: if converged { T::zero() } else { T::one() },
                converged,
            });
        }
        let count = n.checked_mul(3).ok_or(SparseError::SizeOverflow)?;
        let mut scratch = reserve(count)?;
        scratch.resize(count, T::zero());
        let (r, tail) = scratch.split_at_mut(n);
        let (p, ap) = tail.split_at_mut(n);
        for (v, &rhs) in r.iter_mut().zip(b) {
            *v = rhs / scale;
        }
        p.copy_from_slice(r);
        let initial = dot(r, r)?;
        let mut rr = initial;
        let x = solution.storage_slice_mut();
        for step in 1..=max_iterations {
            let (alpha, divisor) = self.cg_step(p, ap, rr, largest)?;
            let ratio = scale / divisor;
            for i in 0..n {
                let step_y = alpha * p[i];
                x[i] += if ratio.is_finite() && ratio != T::zero() {
                    step_y * ratio
                } else {
                    (step_y * scale) / divisor
                };
                r[i] = r[i] - alpha * ap[i];
            }
            finite(x)?;
            let next = dot(r, r)?;
            if next.sqrt() <= tolerance * initial.sqrt() || step == max_iterations {
                self.apply(x, ap)?;
                for i in 0..n {
                    let delta = b[i] - ap[i];
                    r[i] = delta / scale;
                    if delta != T::zero() && r[i] == T::zero() {
                        return Err(SparseError::Invalid("CG residual underflow"));
                    }
                }
                finite(r)?;
                let error = relative_norm(r, initial.sqrt())?;
                if error <= tolerance || step == max_iterations {
                    return Ok(CgSolution {
                        solution,
                        iterations: step,
                        relative_residual: error,
                        converged: error <= tolerance,
                    });
                }
                // Recursive residual drifted below tolerance. Restart using b-Ax.
                p.copy_from_slice(r);
                rr = dot(r, r)?;
                if rr == T::zero() {
                    return Err(SparseError::Invalid("CG residual underflow"));
                }
                continue;
            }
            let beta = next / rr;
            for i in 0..n {
                p[i] = r[i] + beta * p[i];
            }
            finite(p)?;
            rr = next;
        }
        unreachable!("last step returns the verified iterate")
    }
}

fn relative_norm<T: LinalgFloat>(r: &[T], denominator: T) -> Result<T, SparseError> {
    let scale = r
        .iter()
        .fold(T::zero(), |s, &v| if v.abs() > s { v.abs() } else { s });
    if scale == T::zero() {
        return Ok(T::zero());
    }
    let mut sum = T::zero();
    for &v in r {
        let x = v / scale;
        sum += x * x;
    }
    let result = scale * (sum.sqrt() / denominator);
    if !result.is_finite() {
        return Err(SparseError::NonFinite);
    }
    Ok(result)
}
