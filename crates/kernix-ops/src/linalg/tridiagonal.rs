//! Symmetric Householder reduction and implicit shifted QL iteration.
//! Store reflectors in retired rows, then overwrite them with Q in column order.
use super::{LinalgError, LinalgFloat, Tensor, check_finite, householder, jacobi};

fn hypot<T: LinalgFloat>(x: T, y: T) -> T {
    let (a, b) = if x.abs() >= y.abs() {
        (x.abs(), y.abs())
    } else {
        (y.abs(), x.abs())
    };
    if a == T::zero() {
        return a;
    }
    let ratio = b / a;
    a * (T::one() + ratio * ratio).sqrt()
}

pub(super) fn factor<T: LinalgFloat>(a: &mut [T], d: &mut [T]) -> Result<(), LinalgError> {
    let n = d.len();
    let mut scratch = Tensor::<T>::zeros([3, n])?;
    let (e, rest) = scratch.storage_slice_mut().split_at_mut(n);
    let (tau, w) = rest.split_at_mut(n);
    for k in 0..n - 1 {
        d[k] = a[k * n + k];
        let (retired, active) = a.split_at_mut((k + 1) * n);
        let v = &mut retired[k * n + k + 1..];
        let (scale, unit) = jacobi::norm_parts(v);
        if scale == T::zero() {
            continue;
        }
        let sign = if v[0] >= T::zero() {
            T::one()
        } else {
            -T::one()
        };
        e[k] = -sign * (scale * unit);
        let head = (v[0] / scale) / unit;
        tau[k] = T::one() + sign * head;
        v[0] = T::one();
        for x in &mut v[1..] {
            *x = ((*x / scale) / unit) / (head + sign);
        }
        // H A H = A - v w^T - w v^T, w = tau Av - tau²/2 (v^T Av) v.
        let w = &mut w[..v.len()];
        for (result, row) in w.iter_mut().zip(active.chunks_exact(n)) {
            *result = tau[k] * super::reflector_dot(T::zero(), v, &row[k + 1..]);
        }
        let correction = (tau[k] / T::from_count(2)) * super::reflector_dot(T::zero(), v, w);
        for (x, &y) in w.iter_mut().zip(v.iter()) {
            *x = *x - correction * y;
        }
        for ((row, &vi), &wi) in active.chunks_exact_mut(n).zip(v.iter()).zip(w.iter()) {
            for ((x, &vj), &wj) in row[k + 1..].iter_mut().zip(v.iter()).zip(w.iter()) {
                *x = *x - (vi * wj + wi * vj);
            }
        }
        check_finite(w)?;
    }
    d[n - 1] = a[n * n - 1];
    check_finite(d)?;
    check_finite(e)?;
    // Reflector k acts on coordinates k+1..n. Move it one row forward
    // before ORG2R generates the corresponding column of the basis.
    for j in (1..n).rev() {
        a.copy_within((j - 1) * n + j..j * n, j * n + j);
        householder::generate(a, n, j, tau[j - 1]);
    }
    a[..n].fill(T::zero());
    a[0] = T::one();
    ql(a, d, e)?;
    check_finite(a)?;
    check_finite(d)
}

fn ql<T: LinalgFloat>(vectors: &mut [T], d: &mut [T], e: &mut [T]) -> Result<(), LinalgError> {
    let n = d.len();
    for first in 0..n - 1 {
        let mut steps = 0;
        loop {
            let mut end = first;
            while end + 1 < n && e[end].abs() > T::EPSILON * (d[end].abs() + d[end + 1].abs()) {
                end += 1;
            }
            if end == first {
                break;
            }
            if steps >= jacobi::MAX_SWEEPS {
                return Err(LinalgError::Invalid(
                    "symmetric QL iteration did not converge",
                ));
            }
            steps += 1;
            let half = (d[first + 1] - d[first]) / T::from_count(2);
            let root = hypot(half, e[first]);
            let divisor = if half < T::zero() {
                half - root
            } else {
                half + root
            };
            let shift = e[first] * (e[first] / divisor);
            let mut g = (d[end] - d[first]) + shift;
            let (mut c, mut s) = (T::one(), T::one());
            let mut delta = T::zero();
            let mut split = false;
            for k in (first..end).rev() {
                let f = s * e[k];
                let b = c * e[k];
                let length = hypot(g, f);
                e[k + 1] = length;
                if length == T::zero() {
                    d[k + 1] = d[k + 1] - delta;
                    split = true;
                    break;
                }
                c = g / length;
                s = f / length;
                let next = d[k + 1] - delta;
                let r = (d[k] - next) * s + (c + c) * b;
                delta = s * r;
                d[k + 1] = next + delta;
                g = c * r - b;
                jacobi::rotate(vectors, n, k, k + 1, c, s);
            }
            if !split {
                d[first] = d[first] - delta;
                e[first] = g;
            }
            e[end] = T::zero();
            check_finite(&d[first..=end])?;
            check_finite(&e[first..=end])?;
        }
    }
    Ok(())
}
