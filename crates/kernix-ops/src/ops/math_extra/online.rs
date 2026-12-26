//! Online.
use super::*;

/// Streaming-normalizer recurrence used by online softmax and log-sum-exp.
/// The running maximum is in unscaled logit units: this avoids prematurely
/// overflowing `logit / temperature` when temperature is very small.
fn online_update_temperature<T: FloatMath>(running: &mut Option<(T, T)>, value: T, temperature: T) {
    match running {
        None => *running = Some((value, T::one())),
        Some((maximum, sum)) if value > *maximum => {
            *sum =
                *sum * FloatMath::exp(scaled_difference(*maximum, value, temperature)) + T::one();
            *maximum = value;
        }
        Some((maximum, sum)) => {
            *sum = *sum + FloatMath::exp(scaled_difference(value, *maximum, temperature));
        }
    }
}

/// Online softmax: one source pass for running (max, exp-sum), then one pass
/// to materialize normalized output. This is a reference implementation of
/// the streaming normalization recurrence, not a FlashAttention GPU kernel.
fn normalized_exp_online<T: FloatMath, A: TensorInput<T>>(
    source: &A,
    axis: isize,
    temperature: T,
    logarithmic: bool,
) -> Result<Tensor<T>, OpsError> {
    let operation = if logarithmic {
        "log_softmax_online"
    } else {
        "softmax_online"
    };
    if !FloatMath::is_finite(temperature) || temperature <= T::zero() {
        return Err(OpsError::InvalidParameter {
            operation,
            parameter: "temperature (must be finite and > 0)",
        });
    }
    let dims = source.dims();
    let axis = normalized_axis(dims.len(), axis)?;
    let mut output = Tensor::filled(Kahen::new(dims)?, Order::C, align_of::<T>(), T::zero())?;
    if output.numel() == 0 {
        return Ok(output);
    }
    let mut outer_dims = dims.to_vec();
    outer_dims.remove(axis);
    let outer_shape = Kahen::new(&outer_dims)?;
    let mut outer = vec![0; outer_dims.len()];
    let mut index = vec![0; dims.len()];
    for _ in 0..outer_shape.numel() {
        index[..axis].copy_from_slice(&outer[..axis]);
        index[axis + 1..].copy_from_slice(&outer[axis..]);
        let mut running = None;
        for position in 0..dims[axis] {
            index[axis] = position;
            let value = *source.get(&index)?;
            if !FloatMath::is_finite(value) {
                return Err(OpsError::NonFiniteInput {
                    operation,
                    indices: index.clone(),
                });
            }
            online_update_temperature(&mut running, value, temperature);
        }
        let (maximum, sum) = running.ok_or(OpsError::EmptyReduction)?;
        let log_sum = if logarithmic {
            Some(FloatMath::ln(sum))
        } else {
            None
        };
        for position in 0..dims[axis] {
            index[axis] = position;
            let delta = scaled_difference(*source.get(&index)?, maximum, temperature);
            *output.get_mut(&index)? = if let Some(ls) = log_sum {
                delta - ls
            } else {
                FloatMath::exp(delta) / sum
            };
        }
        next_c(&mut outer, &outer_dims);
    }
    Ok(output)
}

/// Compute finite-input softmax using a streaming (maximum, exponential sum)
/// recurrence and a second pass to emit output. Reject invalid axes/nonfinite inputs.
/// No intermediate tensor is allocated beyond the C-order output and axis coordinates.
///
/// # Examples
///
/// ```
/// use kernix_core::{Order, shape::Kahen, tensor::Tensor};
/// use kernix_ops::softmax_online;
/// let mut a = Tensor::from_vec(vec![1.0,2.0,3.0,4.0], Kahen::new([2,2])?, Order::C)?;
/// let result = softmax_online(&a, -1)?;
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn softmax_online<T: FloatMath, A: TensorInput<T>>(
    source: &A,
    axis: isize,
) -> Result<Tensor<T>, OpsError> {
    normalized_exp_online(source, axis, T::one(), false)
}

/// Compute finite-input log-softmax using a streaming normalization recurrence.
/// Reject invalid axes/nonfinite inputs; empty inputs yield empty outputs.
///
/// # Examples
///
/// ```
/// use kernix_core::{Order, shape::Kahen, tensor::Tensor};
/// use kernix_ops::log_softmax_online;
/// let mut a = Tensor::from_vec(vec![1.0,2.0,3.0,4.0], Kahen::new([2,2])?, Order::C)?;
/// let result = log_softmax_online(&a, -1)?;
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn log_softmax_online<T: FloatMath, A: TensorInput<T>>(
    source: &A,
    axis: isize,
) -> Result<Tensor<T>, OpsError> {
    normalized_exp_online(source, axis, T::one(), true)
}

/// Compute online softmax with a strictly positive finite temperature.
/// Scaled differences avoid intermediate overflow when possible. Reject invalid
/// temperature, axes or nonfinite logits; allocate one C-order output.
///
/// # Examples
///
/// ```
/// use kernix_core::{Order, shape::Kahen, tensor::Tensor};
/// use kernix_ops::softmax_online_temperature;
/// let mut a = Tensor::from_vec(vec![1.0,2.0,3.0,4.0], Kahen::new([2,2])?, Order::C)?;
/// let result = softmax_online_temperature(&a,-1,0.5)?;
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn softmax_online_temperature<T: FloatMath, A: TensorInput<T>>(
    source: &A,
    axis: isize,
    temperature: T,
) -> Result<Tensor<T>, OpsError> {
    normalized_exp_online(source, axis, temperature, false)
}

/// One-pass online log-sum-exp update (Milakov/Gimelshein recurrence).
/// Finite-only, preserving Kernix's current `logsumexp_*` input contract.
fn online_update<T: FloatMath>(running: &mut Option<(T, T)>, value: T) {
    match running {
        None => *running = Some((value, T::one())),
        Some((maximum, sum)) if value > *maximum => {
            *sum = *sum * FloatMath::exp(*maximum - value) + T::one();
            *maximum = value;
        }
        Some((maximum, sum)) => {
            *sum = *sum + FloatMath::exp(value - *maximum);
        }
    }
}

/// Online (single-input-pass) log-sum-exp of all values; empty input errors.
///
/// # Examples
///
/// ```
/// use kernix_core::{Order, shape::Kahen, tensor::Tensor};
/// use kernix_ops::logsumexp_online_all;
/// let mut a = Tensor::from_vec(vec![1.0,2.0,3.0,4.0], Kahen::new([2,2])?, Order::C)?;
/// let result = logsumexp_online_all(&a)?;
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn logsumexp_online_all<T: FloatMath, A: TensorInput<T>>(source: &A) -> Result<T, OpsError> {
    let shape = Kahen::new(source.dims())?;
    let mut coords = vec![0; shape.rank()];
    let mut running = None;
    for _ in 0..shape.numel() {
        let value = *source.get(&coords)?;
        if !FloatMath::is_finite(value) {
            return Err(OpsError::NonFiniteInput {
                operation: "logsumexp_online_all",
                indices: coords,
            });
        }
        online_update(&mut running, value);
        next_c(&mut coords, source.dims());
    }
    let (maximum, sum) = running.ok_or(OpsError::EmptyReduction)?;
    Ok(maximum + FloatMath::ln(sum))
}

/// Online one-pass log-sum-exp along one axis. Avoids rescanning each row to
/// obtain the normalization sum. `keepdims` preserves the reduced axis.
///
/// # Examples
///
/// ```
/// use kernix_core::{Order, shape::Kahen, tensor::Tensor};
/// use kernix_ops::logsumexp_online_axis;
/// let mut a = Tensor::from_vec(vec![1.0,2.0,3.0,4.0], Kahen::new([2,2])?, Order::C)?;
/// let result = logsumexp_online_axis(&a, -1, false)?;
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn logsumexp_online_axis<T: FloatMath, A: TensorInput<T>>(
    source: &A,
    axis: isize,
    keepdims: bool,
) -> Result<Tensor<T>, OpsError> {
    let dims = source.dims();
    let axis = normalized_axis(dims.len(), axis)?;
    let mut out_dims = dims.to_vec();
    if keepdims {
        out_dims[axis] = 1;
    } else {
        out_dims.remove(axis);
    }
    let mut from = vec![0; dims.len()];
    Tensor::<T>::try_from_fn(Kahen::new(out_dims)?, Order::C, align_of::<T>(), |coords| {
        for i in 0..dims.len() {
            from[i] = if i == axis {
                0
            } else if keepdims || i < axis {
                coords[i]
            } else {
                coords[i - 1]
            };
        }
        let mut running = None;
        for position in 0..dims[axis] {
            from[axis] = position;
            let value = *source.get(&from)?;
            if !FloatMath::is_finite(value) {
                return Err(OpsError::NonFiniteInput {
                    operation: "logsumexp_online_axis",
                    indices: from.clone(),
                });
            }
            online_update(&mut running, value);
        }
        let (maximum, sum) = running.ok_or(OpsError::EmptyReduction)?;
        Ok(maximum + FloatMath::ln(sum))
    })
    .map_err(flatten_build_error)
}
