//! Row-wise multiple-RHS substitution, preserving increasing-k scalar order.
use super::LinalgFloat;

#[inline(never)]
pub(super) fn solve<T: LinalgFloat, F: Fn(usize, usize) -> T>(
    out: &mut [T],
    n: usize,
    columns: usize,
    lower: bool,
    unit: bool,
    entry: F,
) {
    if out.is_empty() {
        return;
    }
    #[cfg(all(feature = "std", target_arch = "x86_64"))]
    if columns >= 16 && std::arch::is_x86_feature_detected!("avx") {
        // SAFETY: checked CPU and OS support. No type casts or alignment assumptions.
        return unsafe { solve_avx(out, n, columns, lower, unit, entry) };
    }
    solve_rows(out, n, columns, lower, unit, entry);
}

// Let LLVM widen independent RHS columns without contracting multiply/subtract.
// Keep detection outside the triangular loops, including for custom scalar types.
#[cfg(all(feature = "std", target_arch = "x86_64"))]
#[target_feature(enable = "avx")]
unsafe fn solve_avx<T: LinalgFloat, F: Fn(usize, usize) -> T>(
    out: &mut [T],
    n: usize,
    columns: usize,
    lower: bool,
    unit: bool,
    entry: F,
) {
    solve_rows(out, n, columns, lower, unit, entry);
}

#[inline(always)]
fn solve_rows<T: LinalgFloat, F: Fn(usize, usize) -> T>(
    out: &mut [T],
    n: usize,
    columns: usize,
    lower: bool,
    unit: bool,
    entry: F,
) {
    for step in 0..n {
        let row = if lower { step } else { n - step - 1 };
        let (previous, tail) = out.split_at_mut(row * columns);
        let (current, following) = tail.split_at_mut(columns);
        let (known, first) = if lower {
            (previous, 0)
        } else {
            (following, row + 1)
        };
        let mut rows = known.chunks_exact(columns).enumerate();
        // Reuse a load and store of current for four consecutive updates.
        while rows.len() >= 4 {
            let (k, a) = rows.next().unwrap();
            let (_, b) = rows.next().unwrap();
            let (_, c) = rows.next().unwrap();
            let (_, d) = rows.next().unwrap();
            let k = first + k;
            let ca = entry(row, k);
            let cb = entry(row, k + 1);
            let cc = entry(row, k + 2);
            let cd = entry(row, k + 3);
            for j in 0..columns {
                let v = current[j] - ca * a[j];
                let v = v - cb * b[j];
                let v = v - cc * c[j];
                current[j] = v - cd * d[j];
            }
        }
        for (k, other) in rows {
            let coefficient = entry(row, first + k);
            for (value, &x) in current.iter_mut().zip(other) {
                *value = *value - coefficient * x;
            }
        }
        if !unit {
            let d = entry(row, row);
            for value in current {
                *value = *value / d;
            }
        }
    }
}
