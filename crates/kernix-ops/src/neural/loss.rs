//! Loss.
use super::*;

/// Mean categorical cross-entropy of finite logits `[...,classes]` and flattened
/// integer labels (one per leading-index row). Uses shifted log-domain sums, avoiding log(0)
/// from underflowed probabilities. Mean scaling precedes overflowing differences.
/// Empty batches/classes, invalid labels or unrepresentable mean losses fail.
///
/// # Examples
///
/// ```
/// use kernix_core::{Order,shape::Kahen,tensor::Tensor};
/// use kernix_ops::neural::*;
/// let a=Tensor::from_vec(vec![1.0f32;16],Kahen::new([1,1,4,4])?,Order::C)?;
/// let logits=a.reshape_view([4,4],Order::C)?;
/// let loss=cross_entropy_with_logits(&logits,&[0,1,2,3])?;
/// assert!((loss-4.0f32.ln()).abs()<1e-6);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn cross_entropy_with_logits<T: FloatMath, A: TensorInput<T>>(
    logits: &A,
    targets: &[usize],
) -> Result<T, OpsError> {
    let dims = logits.dims();
    if dims.is_empty() || dims[dims.len() - 1] == 0 {
        return Err(invalid(
            "cross_entropy_with_logits",
            "nonempty class axis required",
        ));
    }
    let classes = dims[dims.len() - 1];
    let rows = Kahen::new(&dims[..dims.len() - 1])?.numel();
    if rows == 0 || rows != targets.len() {
        return Err(invalid(
            "cross_entropy_with_logits",
            "one target per nonempty logit row required",
        ));
    }
    for &target in targets {
        if target >= classes {
            return Err(OpsError::IndexOutOfBounds {
                axis: dims.len() - 1,
                index: target,
                dim: classes,
            });
        }
    }
    let mut loss = T::zero();
    let count = T::from_count(rows);
    let mut index = vec![0; dims.len()];
    for (row, &target) in targets.iter().enumerate() {
        let mut linear = row;
        for axis in (0..dims.len() - 1).rev() {
            index[axis] = linear % dims[axis];
            linear /= dims[axis];
        }
        let mut maximum = None;
        for class in 0..classes {
            index[dims.len() - 1] = class;
            let value = *logits.get(&index)?;
            if !FloatMath::is_finite(value) {
                return Err(OpsError::NonFiniteInput {
                    operation: "cross_entropy_with_logits",
                    indices: index.clone(),
                });
            }
            if maximum.is_none_or(|m| value > m) {
                maximum = Some(value);
            }
        }
        let maximum = maximum.expect("positive class count");
        let mut exp_sum = T::zero();
        for class in 0..classes {
            index[dims.len() - 1] = class;
            exp_sum = exp_sum + FloatMath::exp(*logits.get(&index)? - maximum);
        }
        index[dims.len() - 1] = target;
        let chosen = *logits.get(&index)?;
        let difference = maximum - chosen;
        let scaled = if FloatMath::is_finite(difference) {
            difference / count
        } else {
            maximum / count - chosen / count
        };
        loss = loss + scaled + FloatMath::ln(exp_sum) / count;
    }
    if !FloatMath::is_finite(loss) {
        return Err(invalid(
            "cross_entropy_with_logits",
            "mean loss outside element range",
        ));
    }

    Ok(loss)
}
/// Mean squared error over identically shaped tensors. Empty inputs fail;
/// nonfinite operands or unrepresentable squared differences return an error.
///
/// # Examples
///
/// ```
/// use kernix_core::{Order,shape::Kahen,tensor::Tensor};
/// use kernix_ops::neural::*;
/// let a=Tensor::from_vec(vec![1.0f32;16],Kahen::new([1,1,4,4])?,Order::C)?;
/// assert_eq!(mse_loss(&a,&a)?,0.0);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn mse_loss<T: FloatMath, A: TensorInput<T>, B: TensorInput<T>>(
    prediction: &A,
    target: &B,
) -> Result<T, OpsError> {
    if prediction.dims() != target.dims() {
        return Err(invalid(
            "mse_loss",
            "prediction and target shapes must match",
        ));
    }
    let shape = Kahen::new(prediction.dims())?;
    if shape.numel() == 0 {
        return Err(OpsError::EmptyReduction);
    }
    // Normalize squared terms before reducing, then divide once. Dividing each
    // term first can erase every subnormal even when their mean is representable.
    // Retain the documented error for an unrepresentable individual square.
    let mut scale = T::zero();
    let mut total = T::zero();
    let mut accumulate = |i, v: T| {
        let sq = v * v;
        if !FloatMath::is_finite(sq) {
            return Err(OpsError::NonFiniteInput {
                operation: "mse_loss",
                indices: vec![i],
            });
        }
        if sq > scale {
            total = total * (scale / sq) + T::one();
            scale = sq;
        } else if scale != T::zero() {
            total = total + sq / scale;
        }
        Ok(())
    };
    match (
        prediction.as_c_contiguous_slice(),
        target.as_c_contiguous_slice(),
    ) {
        (Some(a), Some(b)) if a.len() == shape.numel() && b.len() == shape.numel() => {
            for (i, (&a, &b)) in a.iter().zip(b).enumerate() {
                accumulate(i, a - b)?;
            }
        }
        _ => {
            let delta = crate::zip_map(prediction, target, |a, b| *a - *b)?;
            for (i, &value) in delta.storage_slice().iter().enumerate() {
                accumulate(i, value)?;
            }
        }
    }
    Ok(scale * (total / T::from_count(shape.numel())))
}
/// Mean binary cross-entropy from finite logits and targets in `[0,1]`, of equal
/// shapes. Uses stable softplus branches; no probabilities are materialized.
/// Empty input, invalid targets or nonfinite logits return an error.
///
/// # Examples
///
/// ```
/// use kernix_core::{Order,shape::Kahen,tensor::Tensor};
/// use kernix_ops::neural::*;
/// let a=Tensor::from_vec(vec![1.0f32;16],Kahen::new([1,1,4,4])?,Order::C)?;
/// let loss=binary_cross_entropy_with_logits(&a,&a)?;
/// assert!((loss-(-1.0f32).exp().ln_1p()).abs()<1e-6);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn binary_cross_entropy_with_logits<T: FloatMath, A: TensorInput<T>, B: TensorInput<T>>(
    logits: &A,
    targets: &B,
) -> Result<T, OpsError> {
    if logits.dims() != targets.dims() {
        return Err(invalid(
            "binary_cross_entropy_with_logits",
            "logits and target shapes must match",
        ));
    }
    let losses = crate::try_zip_map(logits, targets, |x, y| {
        if !FloatMath::is_finite(*x) || !FloatMath::is_finite(*y) || *y < T::zero() || *y > T::one()
        {
            return Err(invalid(
                "binary_cross_entropy_with_logits",
                "finite logits and targets in `[0,1]` required",
            ));
        }
        let high = if *x > T::zero() { *x } else { T::zero() };
        Ok(high - *x * *y + FloatMath::ln_1p(FloatMath::exp(-FloatMath::abs(*x))))
    })?;
    if losses.numel() == 0 {
        return Err(OpsError::EmptyReduction);
    }
    let mut mean = T::zero();
    for &v in losses.storage_slice() {
        mean = mean + v / T::from_count(losses.numel());
    }
    Ok(mean)
}
