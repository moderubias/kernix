//! Extrema.
use super::*;

/// Minimum of all elements. `None` means empty input. For floats, any NaN
/// propagates to the output, independent of its position in the tensor.
///
/// # Examples
///
/// ```
/// use kernix_core::{Order, shape::Kahen, tensor::Tensor};
/// use kernix_ops::min_all;
/// let mut a = Tensor::from_vec(vec![1.0,2.0,3.0,4.0], Kahen::new([2,2])?, Order::C)?;
/// let result = min_all(&a)?;
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn min_all<T, A>(source: &A) -> Result<Option<T>, OpsError>
where
    T: PartialOrd + Clone,
    A: TensorInput<T>,
{
    extreme_all(source, |value, current| value < current)
}

/// Maximum of all elements. See `min_all` for NaN propagation.
///
/// # Examples
///
/// ```
/// use kernix_core::{Order, shape::Kahen, tensor::Tensor};
/// use kernix_ops::max_all;
/// let mut a = Tensor::from_vec(vec![1.0,2.0,3.0,4.0], Kahen::new([2,2])?, Order::C)?;
/// let result = max_all(&a)?;
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn max_all<T, A>(source: &A) -> Result<Option<T>, OpsError>
where
    T: PartialOrd + Clone,
    A: TensorInput<T>,
{
    extreme_all(source, |value, current| value > current)
}

/// Keep the first self-unordered value (NaN for IEEE floats) and propagate
/// a newly observed unordered value. For partially ordered user types,
/// incomparable *distinct* values otherwise retain the first-wins policy.
fn choose_extreme<T: PartialOrd, F: Fn(&T, &T) -> bool>(
    candidate: &T,
    current: &T,
    better: &F,
) -> bool {
    if current.partial_cmp(current).is_none() {
        return false;
    }
    if candidate.partial_cmp(candidate).is_none() {
        return true;
    }
    better(candidate, current)
}

fn extreme_all<T, A, F>(source: &A, better: F) -> Result<Option<T>, OpsError>
where
    T: PartialOrd + Clone,
    A: TensorInput<T>,
    F: Fn(&T, &T) -> bool,
{
    let shape = Kahen::new(source.dims())?;
    let mut coords = vec![0; source.dims().len()];
    let mut result: Option<T> = None;
    for _ in 0..shape.numel() {
        let value = source.get(&coords)?;
        if result
            .as_ref()
            .is_none_or(|cur| choose_extreme(value, cur, &better))
        {
            result = Some(value.clone());
        }
        next_c(&mut coords, source.dims());
    }
    Ok(result)
}

/// Minimum along selected axes, or `EmptyReduction` where no reduced elements
/// exist for a nonempty output. NaNs propagate within each reduced group.
///
/// # Examples
///
/// ```
/// use kernix_core::{Order, shape::Kahen, tensor::Tensor};
/// use kernix_ops::min_axes;
/// let mut a = Tensor::from_vec(vec![1.0,2.0,3.0,4.0], Kahen::new([2,2])?, Order::C)?;
/// let result = min_axes(&a, &[-1], true)?;
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn min_axes<T, A>(source: &A, axes: &[isize], keepdims: bool) -> Result<Tensor<T>, OpsError>
where
    T: PartialOrd + Clone,
    A: TensorInput<T>,
{
    extreme_axes(source, axes, keepdims, |value, current| value < current)
}

/// Maximum along selected axes, with the same empty/NaN policy as `min_axes`.
///
/// # Examples
///
/// ```
/// use kernix_core::{Order, shape::Kahen, tensor::Tensor};
/// use kernix_ops::max_axes;
/// let mut a = Tensor::from_vec(vec![1.0,2.0,3.0,4.0], Kahen::new([2,2])?, Order::C)?;
/// let result = max_axes(&a, &[-1], true)?;
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn max_axes<T, A>(source: &A, axes: &[isize], keepdims: bool) -> Result<Tensor<T>, OpsError>
where
    T: PartialOrd + Clone,
    A: TensorInput<T>,
{
    extreme_axes(source, axes, keepdims, |value, current| value > current)
}

fn extreme_axes<T, A, F>(
    source: &A,
    axes: &[isize],
    keepdims: bool,
    better: F,
) -> Result<Tensor<T>, OpsError>
where
    T: PartialOrd + Clone,
    A: TensorInput<T>,
    F: Fn(&T, &T) -> bool,
{
    let shape = Kahen::new(source.dims())?;
    let mask = axes_mask(source.dims().len(), axes)?;
    let output_shape = Kahen::new(reduced_dims(source.dims(), &mask, keepdims))?;
    let mut output = Tensor::filled(
        output_shape.clone(),
        Order::C,
        align_of::<Option<T>>(),
        None::<T>,
    )?;
    let mut coords = vec![0; source.dims().len()];
    let mut dest_coords = vec![0; output.rank()];
    for _ in 0..shape.numel() {
        project_reduction(&coords, &mask, keepdims, &mut dest_coords);
        let value = source.get(&coords)?;
        let dest = output.get_mut(&dest_coords)?;
        if dest
            .as_ref()
            .is_none_or(|current| choose_extreme(value, current, &better))
        {
            *dest = Some(value.clone());
        }
        next_c(&mut coords, source.dims());
    }
    let values: Result<Vec<T>, OpsError> = output
        .into_storage_vec()
        .into_iter()
        .map(|value| value.ok_or(OpsError::EmptyReduction))
        .collect();
    Ok(Tensor::from_vec(values?, output_shape, Order::C)?)
}
