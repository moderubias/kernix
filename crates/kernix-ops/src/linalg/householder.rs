//! Shared column-major reflector sweeps for pivoted and unpivoted QR.
use super::{LinalgFloat, apply_reflector};

/// Apply a reflector to whole columns, leaving their leading k entries intact.
pub(super) fn project<T: LinalgFloat>(columns: &mut [T], m: usize, k: usize, v: &[T], tau: T) {
    if columns.is_empty() || tau == T::zero() {
        return;
    }
    #[cfg(all(feature = "std", target_arch = "x86_64", not(miri)))]
    if v.len() >= 16 && std::arch::is_x86_feature_detected!("avx") {
        // SAFETY: runtime AVX and OS support checked, exclusively borrowed slices.
        return unsafe { avx(columns, m, k, v, tau) };
    }
    sweep(columns, m, k, v, tau);
}

#[cfg(all(feature = "std", target_arch = "x86_64", not(miri)))]
#[target_feature(enable = "avx")]
unsafe fn avx<T: LinalgFloat>(columns: &mut [T], m: usize, k: usize, v: &[T], tau: T) {
    sweep(columns, m, k, v, tau);
}

#[inline(always)]
fn sweep<T: LinalgFloat>(columns: &mut [T], m: usize, k: usize, v: &[T], tau: T) {
    for column in columns.chunks_exact_mut(m) {
        apply_reflector(&mut column[k..], v, tau);
    }
}

/// R has already been saved. Generate one column of Q in place, updating
/// later columns before the current reflector is overwritten (ORG2R).
pub(super) fn generate<T: LinalgFloat>(packed: &mut [T], m: usize, k: usize, tau: T) {
    let (done, tail) = packed.split_at_mut((k + 1) * m);
    let col = &mut done[k * m..];
    let (head, reflector) = col.split_at_mut(k + 1);
    project(tail, m, k, reflector, tau);
    head[..k].fill(T::zero());
    head[k] = T::one() - tau;
    for x in reflector {
        *x = T::zero() - *x * tau;
    }
}

/// Cache-sized transpose with no extra element buffer.
pub(super) fn transpose<T: Copy>(input: &[T], output: &mut [T], rows: usize, cols: usize) {
    for first_row in (0..rows).step_by(16) {
        for first_col in (0..cols).step_by(16) {
            for row in first_row..(first_row + 16).min(rows) {
                for col in first_col..(first_col + 16).min(cols) {
                    output[col * rows + row] = input[row * cols + col];
                }
            }
        }
    }
}
