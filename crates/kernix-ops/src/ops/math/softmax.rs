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
    if axis + 1 == dims.len() {
        if let Some(data) = source.as_c_contiguous_slice() {
            if data.len() == output.numel() {
                let columns = dims[axis];
                let out = output.storage_slice_mut();
                for (row, (input, dest)) in data
                    .chunks_exact(columns)
                    .zip(out.chunks_exact_mut(columns))
                    .enumerate()
                {
                    let mut maximum = input[0];
                    for (col, &value) in input.iter().enumerate() {
                        if !FloatMath::is_finite(value) {
                            let mut linear = row * columns + col;
                            let mut indices = vec![0; dims.len()];
                            for (index, &dim) in indices.iter_mut().zip(dims).rev() {
                                *index = linear % dim;
                                linear /= dim;
                            }
                            return Err(OpsError::NonFiniteInput {
                                operation: if logarithmic {
                                    "log_softmax"
                                } else {
                                    "softmax"
                                },
                                indices,
                            });
                        }
                        if value > maximum {
                            maximum = value;
                        }
                    }
                    let mut sum = T::zero();
                    if logarithmic {
                        for &value in input {
                            sum = sum + FloatMath::exp(value - maximum);
                        }
                        let log_sum = FloatMath::ln(sum);
                        for (dst, &value) in dest.iter_mut().zip(input) {
                            *dst = (value - maximum) - log_sum;
                        }
                    } else {
                        for (dst, &value) in dest.iter_mut().zip(input) {
                            let e = FloatMath::exp(value - maximum);
                            *dst = e;
                            sum = sum + e;
                        }
                        for dst in dest {
                            *dst = *dst / sum;
                        }
                    }
                }
                return Ok(output);
            }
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
            sum = sum + FloatMath::exp(*source.get(&index)? - maximum);
        }
        let log_sum = if logarithmic {
            Some(FloatMath::ln(sum))
        } else {
            None
        };
        for position in 0..dims[axis] {
            index[axis] = position;
            let delta = *source.get(&index)? - maximum;
            *output.get_mut(&index)? = if let Some(log_sum) = log_sum {
                delta - log_sum
            } else {
                FloatMath::exp(delta) / sum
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
