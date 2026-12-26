//! Plane rotations shared by thin SVD and the symmetric eigensolver.
use super::{LinalgError, LinalgFloat, check_finite, max_abs};

pub(super) const MAX_SWEEPS: usize = 64;

/// Return tangent, cosine and sine for a symmetric 2×2 block with entries
/// scaled to magnitude at most one. Choose |t| <= 1 to avoid cancellation.
pub(super) fn rotation<T: LinalgFloat>(a: T, b: T, c: T) -> (T, T, T) {
    let half = (b - a) / T::from_count(2);
    let scale = if half.abs() > c.abs() {
        half.abs()
    } else {
        c.abs()
    };
    let h = half / scale;
    let v = c / scale;
    let root = (h * h + v * v).sqrt();
    let t = v / (if h < T::zero() { h - root } else { h + root });
    let cosine = T::one() / (T::one() + t * t).sqrt();
    (t, cosine, cosine * t)
}

/// Rotate two contiguous rows of the physical buffer (logical columns).
#[inline(always)]
pub(super) fn rotate<T: LinalgFloat>(
    data: &mut [T],
    stride: usize,
    p: usize,
    q: usize,
    c: T,
    s: T,
) {
    let (left, right) = data.split_at_mut(q * stride);
    for (x, y) in left[p * stride..(p + 1) * stride]
        .iter_mut()
        .zip(&mut right[..stride])
    {
        let (a, b) = (*x, *y);
        *x = c * a - s * b;
        *y = s * a + c * b;
    }
}

pub(super) fn swap<T>(data: &mut [T], stride: usize, p: usize, q: usize) {
    let (left, right) = data.split_at_mut(q * stride);
    left[p * stride..(p + 1) * stride].swap_with_slice(&mut right[..stride]);
}

/// Norm represented as a product so even subnormal columns can be normalized.
pub(super) fn norm_parts<T: LinalgFloat>(column: &[T]) -> (T, T) {
    let scale = max_abs(column);
    if scale == T::zero() {
        return (scale, scale);
    }
    let mut lanes = [T::zero(); 4];
    let mut chunks = column.chunks_exact(4);
    for values in chunks.by_ref() {
        for i in 0..4 {
            let ratio = values[i] / scale;
            lanes[i] += ratio * ratio;
        }
    }
    let mut sum = (lanes[0] + lanes[1]) + (lanes[2] + lanes[3]);
    for &value in chunks.remainder() {
        let ratio = value / scale;
        sum += ratio * ratio;
    }
    (scale, sum.sqrt())
}

pub(super) fn normalize<T: LinalgFloat>(column: &mut [T]) -> Result<T, LinalgError> {
    check_finite(column)?;
    let (scale, unit) = norm_parts(column);
    if scale == T::zero() {
        return Ok(scale);
    }
    let norm = scale * unit;
    if !norm.is_finite() {
        return Err(LinalgError::NonFinite);
    }
    for x in column {
        *x = (*x / scale) / unit;
    }
    Ok(norm)
}
