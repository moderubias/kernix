//! Masked.
use super::*;

fn mask_allows(
    mask: Option<&dyn TensorInput<bool>>,
    coords: &[usize],
    mask_coords: &mut [usize],
) -> Result<bool, OpsError> {
    let Some(mask) = mask else {
        return Ok(true);
    };
    let dims = mask.dims();
    let leading = coords.len() - dims.len();
    for (i, &dim) in dims.iter().enumerate() {
        mask_coords[i] = if dim == 1 { 0 } else { coords[leading + i] };
    }
    Ok(*mask.get(mask_coords)?)
}

/// Numerically stable normalized exponential with optional attention mask.
///
/// A mask is broadcast *to the input*, never allowed to enlarge the output.
/// Masked values are not read or checked for finiteness, and get probability
/// zero (or log-probability -infinity). A nonempty, fully masked reduction row
/// is an error rather than silently returning NaNs. Empty outputs are valid.
fn normalized_exp_advanced<T: FloatMath, A: TensorInput<T>>(
    source: &A,
    axis: isize,
    temperature: T,
    mask: Option<&dyn TensorInput<bool>>,
    logarithmic: bool,
    operation: &'static str,
) -> Result<Tensor<T>, OpsError> {
    if !FloatMath::is_finite(temperature) || temperature <= T::zero() {
        return Err(OpsError::InvalidParameter {
            operation,
            parameter: "temperature (must be finite and > 0)",
        });
    }
    let dims = source.dims();
    let axis = normalized_axis(dims.len(), axis)?;
    let shape = Kahen::new(dims)?;
    if let Some(mask) = mask {
        let mdims = mask.dims();
        if mdims.len() > dims.len() {
            return Err(OpsError::InPlaceBroadcastIncompatible);
        }
        let lead = dims.len() - mdims.len();
        for (i, &dim) in mdims.iter().enumerate() {
            if dim != 1 && dim != dims[lead + i] {
                return Err(OpsError::BroadcastIncompatible {
                    axis: lead + i,
                    left: dims[lead + i],
                    right: dim,
                });
            }
        }
    }
    let mut output = Tensor::filled(shape, Order::C, align_of::<T>(), T::zero())?;
    if output.numel() == 0 {
        return Ok(output);
    }
    let mut outer_dims = dims.to_vec();
    outer_dims.remove(axis);
    let outer_shape = Kahen::new(&outer_dims)?;
    let mut outer = vec![0; outer_dims.len()];
    let mut index = vec![0; dims.len()];
    let mut mask_coords = vec![0; mask.map_or(0, |m| m.dims().len())];
    let masked_log_value = -T::one() / T::zero();
    for _ in 0..outer_shape.numel() {
        index[..axis].copy_from_slice(&outer[..axis]);
        index[axis + 1..].copy_from_slice(&outer[axis..]);
        let mut maximum: Option<T> = None;
        for position in 0..dims[axis] {
            index[axis] = position;
            if !mask_allows(mask, &index, &mut mask_coords)? {
                continue;
            }
            let value = *source.get(&index)?;
            if !FloatMath::is_finite(value) {
                return Err(OpsError::NonFiniteInput {
                    operation,
                    indices: index.clone(),
                });
            }
            if maximum.is_none_or(|prev| value > prev) {
                maximum = Some(value);
            }
        }
        let maximum = maximum.ok_or(OpsError::InvalidParameter {
            operation,
            parameter: "fully masked reduction axis",
        })?;
        let mut sum = T::zero();
        for position in 0..dims[axis] {
            index[axis] = position;
            if mask_allows(mask, &index, &mut mask_coords)? {
                sum = sum
                    + FloatMath::exp(scaled_difference(
                        *source.get(&index)?,
                        maximum,
                        temperature,
                    ));
            }
        }
        // At least one unmasked maximum contributes exp(0) == 1.
        let log_sum = if logarithmic {
            Some(FloatMath::ln(sum))
        } else {
            None
        };
        for position in 0..dims[axis] {
            index[axis] = position;
            let value = if mask_allows(mask, &index, &mut mask_coords)? {
                let delta = scaled_difference(*source.get(&index)?, maximum, temperature);
                if let Some(log_sum) = log_sum {
                    delta - log_sum
                } else {
                    FloatMath::exp(delta) / sum
                }
            } else if logarithmic {
                masked_log_value
            } else {
                T::zero()
            };
            *output.get_mut(&index)? = value;
        }
        next_c(&mut outer, &outer_dims);
    }
    Ok(output)
}

/// Softmax with a strictly positive, finite temperature. Normalization uses
/// `(x - max(x)) / temperature` to avoid overflowing `x / temperature`.
///
/// # Examples
///
/// ```
/// use kernix_core::{Order, shape::Kahen, tensor::Tensor};
/// use kernix_ops::softmax_temperature;
/// let mut a = Tensor::from_vec(vec![1.0,2.0,3.0,4.0], Kahen::new([2,2])?, Order::C)?;
/// let result = softmax_temperature(&a,-1,0.5)?;
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn softmax_temperature<T: FloatMath, A: TensorInput<T>>(
    source: &A,
    axis: isize,
    temperature: T,
) -> Result<Tensor<T>, OpsError> {
    normalized_exp_advanced(
        source,
        axis,
        temperature,
        None,
        false,
        "softmax_temperature",
    )
}

/// Numerically stable temperature-scaled log-softmax.
///
/// # Examples
///
/// ```
/// use kernix_core::{Order, shape::Kahen, tensor::Tensor};
/// use kernix_ops::log_softmax_temperature;
/// let mut a = Tensor::from_vec(vec![1.0,2.0,3.0,4.0], Kahen::new([2,2])?, Order::C)?;
/// let result = log_softmax_temperature(&a,-1,0.5)?;
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn log_softmax_temperature<T: FloatMath, A: TensorInput<T>>(
    source: &A,
    axis: isize,
    temperature: T,
) -> Result<Tensor<T>, OpsError> {
    normalized_exp_advanced(
        source,
        axis,
        temperature,
        None,
        true,
        "log_softmax_temperature",
    )
}

/// Attention-style boolean masked softmax (`true` = include). A fully masked
/// nonempty row returns `OpsError::InvalidParameter`.
///
/// # Examples
///
/// ```
/// use kernix_core::{Order, shape::Kahen, tensor::Tensor};
/// use kernix_ops::masked_softmax;
/// let mut a = Tensor::from_vec(vec![1.0,2.0,3.0,4.0], Kahen::new([2,2])?, Order::C)?;
/// let mask = Tensor::from_vec(vec![true, false], Kahen::new([2])?, Order::C)?;
/// let result = masked_softmax(&a,&mask,-1)?;
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn masked_softmax<T: FloatMath, A: TensorInput<T>, M: TensorInput<bool>>(
    source: &A,
    mask: &M,
    axis: isize,
) -> Result<Tensor<T>, OpsError> {
    normalized_exp_advanced(source, axis, T::one(), Some(mask), false, "masked_softmax")
}

/// Masked log-softmax (`false` positions yield negative infinity).
///
/// # Examples
///
/// ```
/// use kernix_core::{Order, shape::Kahen, tensor::Tensor};
/// use kernix_ops::masked_log_softmax;
/// let mut a = Tensor::from_vec(vec![1.0,2.0,3.0,4.0], Kahen::new([2,2])?, Order::C)?;
/// let mask = Tensor::from_vec(vec![true, false], Kahen::new([2])?, Order::C)?;
/// let result = masked_log_softmax(&a,&mask,-1)?;
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn masked_log_softmax<T: FloatMath, A: TensorInput<T>, M: TensorInput<bool>>(
    source: &A,
    mask: &M,
    axis: isize,
) -> Result<Tensor<T>, OpsError> {
    normalized_exp_advanced(
        source,
        axis,
        T::one(),
        Some(mask),
        true,
        "masked_log_softmax",
    )
}

/// Fused masking and temperature scaling without an intermediate tensor.
///
/// # Examples
///
/// ```
/// use kernix_core::{Order, shape::Kahen, tensor::Tensor};
/// use kernix_ops::masked_softmax_temperature;
/// let mut a = Tensor::from_vec(vec![1.0,2.0,3.0,4.0], Kahen::new([2,2])?, Order::C)?;
/// let mask = Tensor::from_vec(vec![true, false], Kahen::new([2])?, Order::C)?;
/// let result = masked_softmax_temperature(&a,&mask,-1,0.5)?;
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn masked_softmax_temperature<T: FloatMath, A: TensorInput<T>, M: TensorInput<bool>>(
    source: &A,
    mask: &M,
    axis: isize,
    temperature: T,
) -> Result<Tensor<T>, OpsError> {
    normalized_exp_advanced(
        source,
        axis,
        temperature,
        Some(mask),
        false,
        "masked_softmax_temperature",
    )
}

/// Fused masked temperature-scaled log-softmax.
///
/// # Examples
///
/// ```
/// use kernix_core::{Order, shape::Kahen, tensor::Tensor};
/// use kernix_ops::masked_log_softmax_temperature;
/// let mut a = Tensor::from_vec(vec![1.0,2.0,3.0,4.0], Kahen::new([2,2])?, Order::C)?;
/// let mask = Tensor::from_vec(vec![true, false], Kahen::new([2])?, Order::C)?;
/// let result = masked_log_softmax_temperature(&a,&mask,-1,0.5)?;
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn masked_log_softmax_temperature<T: FloatMath, A: TensorInput<T>, M: TensorInput<bool>>(
    source: &A,
    mask: &M,
    axis: isize,
    temperature: T,
) -> Result<Tensor<T>, OpsError> {
    normalized_exp_advanced(
        source,
        axis,
        temperature,
        Some(mask),
        true,
        "masked_log_softmax_temperature",
    )
}
