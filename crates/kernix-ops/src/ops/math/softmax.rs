//! Softmax.
use super::*;

fn normalize_axis(rank: usize, axis: isize) -> Result<usize, OpsError> {
    let normalized = if axis < 0 {
        rank.checked_add_signed(axis)
    } else {
        usize::try_from(axis).ok()
    };
    normalized
        .filter(|&a| a < rank)
        .ok_or(OpsError::AxisOutOfBounds { axis, rank })
}

fn nonfinite(dims: &[usize], mut linear: usize, logarithmic: bool) -> OpsError {
    let mut indices = vec![0; dims.len()];
    for (index, &dim) in indices.iter_mut().zip(dims).rev() {
        *index = linear % dim;
        linear /= dim;
    }
    OpsError::NonFiniteInput {
        operation: if logarithmic {
            "log_softmax"
        } else {
            "softmax"
        },
        indices,
    }
}

// The output doubles as scratch for exponentials or shifted logits. Preserve
// the scalar summation order for every axis and never log rounded probabilities.
#[inline(always)]
fn normalize<T: FloatMath>(
    input: &[T],
    output: &mut [T],
    stride: usize,
    maximum: T,
    logarithmic: bool,
) {
    let mut sum = T::zero();
    for (&x, y) in input.iter().zip(output.iter_mut()).step_by(stride) {
        let shifted = x - maximum;
        let e = FloatMath::exp(shifted);
        sum = sum + e;
        *y = if logarithmic { shifted } else { e };
    }
    if logarithmic {
        let l = FloatMath::ln(sum);
        for y in output.iter_mut().step_by(stride) {
            *y = *y - l;
        }
    } else {
        for y in output.iter_mut().step_by(stride) {
            *y = *y / sum;
        }
    }
}

/// Numerically stable softmax (or log-softmax) along a chosen axis.
/// Only *finite* input values are accepted, so the result never silently
/// turns `+infinity - +infinity` or `-infinity - -infinity` into NaNs.
/// Empty tensors return empty tensors; scalar input has no valid axis.
fn normalized_exp<T: FloatMath, A: TensorInput<T>>(
    source: &A,
    axis: isize,
    logarithmic: bool,
) -> Result<Tensor<T>, OpsError> {
    let dims = source.dims();
    let axis = normalize_axis(dims.len(), axis)?;
    let shape = Kahen::new(dims)?;
    let mut output = Tensor::filled(shape, Order::C, align_of::<T>(), T::zero())?;
    if output.shape().numel() == 0 {
        return Ok(output);
    }
    if let Some(data) = source.as_c_contiguous_slice() {
        if data.len() == output.numel() {
            let stride = dims[axis + 1..].iter().product::<usize>();
            let block = dims[axis] * stride;
            let out = output.storage_slice_mut();
            for (batch, (input, dest)) in data
                .chunks_exact(block)
                .zip(out.chunks_exact_mut(block))
                .enumerate()
            {
                // Visit groups in logical order, including for non-final axes.
                // Keep the unit-stride case separate so LLVM sees dense slices.
                if stride == 1 {
                    if !crate::all_finite(input) {
                        if let Some(col) = input.iter().position(|&x| !x.is_finite()) {
                            return Err(nonfinite(dims, batch * block + col, logarithmic));
                        }
                    }
                    let mut maxima = [input[0]; 4];
                    let mut groups = input.chunks_exact(4);
                    for xs in groups.by_ref() {
                        for (m, &x) in maxima.iter_mut().zip(xs) {
                            if x > *m {
                                *m = x;
                            }
                        }
                    }
                    let mut maximum = maxima[0];
                    for &x in maxima[1..].iter().chain(groups.remainder()) {
                        if x > maximum {
                            maximum = x;
                        }
                    }
                    normalize(input, dest, 1, maximum, logarithmic);
                    continue;
                }
                for offset in 0..stride {
                    let mut maximum = input[offset];
                    for pos in (offset..block).step_by(stride) {
                        let x = input[pos];
                        if !x.is_finite() {
                            return Err(nonfinite(dims, batch * block + pos, logarithmic));
                        }
                        if x > maximum {
                            maximum = x;
                        }
                    }
                    normalize(
                        &input[offset..],
                        &mut dest[offset..],
                        stride,
                        maximum,
                        logarithmic,
                    );
                }
            }
            return Ok(output);
        }
    }
    let mut outer_dims = dims.to_vec();
    outer_dims.remove(axis);
    let outer_shape = Kahen::new(&outer_dims)?;
    let mut outer = vec![0; outer_dims.len()];
    let mut index = vec![0; dims.len()];
    for _ in 0..outer_shape.numel() {
        index[..axis].copy_from_slice(&outer[..axis]);
        index[axis + 1..].copy_from_slice(&outer[axis..]);
        let mut maximum: Option<T> = None;
        for position in 0..dims[axis] {
            index[axis] = position;
            let value = *source.get(&index)?;
            if !FloatMath::is_finite(value) {
                return Err(OpsError::NonFiniteInput {
                    operation: if logarithmic {
                        "log_softmax"
                    } else {
                        "softmax"
                    },
                    indices: index.clone(),
                });
            }
            if maximum.is_none_or(|old| value > old) {
                maximum = Some(value);
            }
        }
        // Since output is nonempty, every processed axis has at least one element.
        let maximum = maximum.ok_or(OpsError::EmptyReduction)?;
        let mut sum = T::zero();
        for position in 0..dims[axis] {
            index[axis] = position;
            let e = FloatMath::exp(*source.get(&index)? - maximum);
            sum = sum + e;
            if !logarithmic {
                *output.get_mut(&index)? = e;
            }
        }
        let log_sum = if logarithmic {
            Some(FloatMath::ln(sum))
        } else {
            None
        };
        for position in 0..dims[axis] {
            index[axis] = position;
            let target = output.get_mut(&index)?;
            *target = if let Some(log_sum) = log_sum {
                (*source.get(&index)? - maximum) - log_sum
            } else {
                *target / sum
            };
        }
        next_c(&mut outer, &outer_dims);
    }
    Ok(output)
}

/// Normalize finite logits along a signed axis using max-shifted exponentials.
/// Reject invalid axes or nonfinite inputs with their logical coordinates. Empty
/// tensors produce empty outputs. Allocates C-order output; takes O(numel*rank).
///
/// # Examples
///
/// ```
/// use kernix_core::{Order, shape::Kahen, tensor::Tensor};
/// use kernix_ops::softmax;
/// let mut a = Tensor::from_vec(vec![1.0,2.0,3.0,4.0], Kahen::new([2,2])?, Order::C)?;
/// let result = softmax(&a, -1)?;
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn softmax<T: FloatMath, A: TensorInput<T>>(
    source: &A,
    axis: isize,
) -> Result<Tensor<T>, OpsError> {
    normalized_exp(source, axis, false)
}

/// Compute log probabilities directly from max-shifted finite logits.
/// Avoids taking log of rounded-zero probabilities. Invalid axes or nonfinite
/// inputs return errors; empty tensors return empty C-order outputs.
///
/// # Examples
///
/// ```
/// use kernix_core::{Order, shape::Kahen, tensor::Tensor};
/// use kernix_ops::log_softmax;
/// let mut a = Tensor::from_vec(vec![1.0,2.0,3.0,4.0], Kahen::new([2,2])?, Order::C)?;
/// let result = log_softmax(&a, -1)?;
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn log_softmax<T: FloatMath, A: TensorInput<T>>(
    source: &A,
    axis: isize,
) -> Result<Tensor<T>, OpsError> {
    normalized_exp(source, axis, true)
}
