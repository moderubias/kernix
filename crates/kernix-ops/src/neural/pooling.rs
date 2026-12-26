//! Pooling.
use super::*;

fn pool_dims(
    dims: &[usize],
    window: [usize; 2],
    stride: [usize; 2],
) -> Result<[usize; 4], OpsError> {
    let [n, c, h, w] = rank4(dims, "pool2d")?;
    window[0]
        .checked_mul(window[1])
        .ok_or(OpsError::ReductionCountOverflow)?;
    Ok([
        n,
        c,
        extent(h, window[0], stride[0], 0, 1)?,
        extent(w, window[1], stride[1], 0, 1)?,
    ])
}
fn pool<T: FloatMath, A: TensorInput<T>>(
    input: &A,
    window: [usize; 2],
    stride: [usize; 2],
    maximum: bool,
) -> Result<Tensor<T>, OpsError> {
    let dims = pool_dims(input.dims(), window, stride)?;
    Tensor::try_from_fn(Kahen::new(dims)?, Order::C, align_of::<T>(), |i| {
        let mut sum = T::zero();
        let mut best = None;
        for y in 0..window[0] {
            for x in 0..window[1] {
                let value =
                    *input.get(&[i[0], i[1], i[2] * stride[0] + y, i[3] * stride[1] + x])?;
                if maximum {
                    if best.is_none_or(|b| {
                        !FloatMath::is_nan(b) && (FloatMath::is_nan(value) || value > b)
                    }) {
                        best = Some(value);
                    }
                } else {
                    sum = sum + value;
                }
            }
        }
        Ok::<T, OpsError>(if maximum {
            best.expect("positive window")
        } else {
            sum / T::from_count(window[0] * window[1])
        })
    })
    .map_err(flatten)
}
/// NCHW average pooling without padding, using positive window and stride.
/// Incomplete trailing windows are omitted. Allocates a C-order result. Invalid
/// ranks/zero geometry/overflow return errors; oversized windows yield empty axes.
/// See the [module example](crate::neural) for a 2x2 reduction.
///
/// # Examples
///
/// ```
/// use kernix_core::{Order,shape::Kahen,tensor::Tensor};
/// use kernix_ops::neural::*;
/// let a=Tensor::from_vec(vec![1.0f32;16],Kahen::new([1,1,4,4])?,Order::C)?;
/// let out=avg_pool2d(&a,[2,2],[2,2])?;
/// assert_eq!(out.storage_slice(),&[1.0;4]);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn avg_pool2d<T: FloatMath, A: TensorInput<T>>(
    input: &A,
    window: [usize; 2],
    stride: [usize; 2],
) -> Result<Tensor<T>, OpsError> {
    pool(input, window, stride, false)
}
/// NCHW maximum pooling without padding. First ties and first NaNs win in
/// row-major window order. Geometry/allocation follows avg_pool2d.
///
/// # Examples
///
/// ```
/// use kernix_core::{Order,shape::Kahen,tensor::Tensor};
/// use kernix_ops::neural::*;
/// let a=Tensor::from_vec(vec![1.0f32;16],Kahen::new([1,1,4,4])?,Order::C)?;
/// let out=max_pool2d(&a,[2,2],[2,2])?;
/// assert_eq!(out.storage_slice(),&[1.0;4]);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn max_pool2d<T: FloatMath, A: TensorInput<T>>(
    input: &A,
    window: [usize; 2],
    stride: [usize; 2],
) -> Result<Tensor<T>, OpsError> {
    pool(input, window, stride, true)
}
/// Average-pooling VJP for an original NCHW shape. Overlapping window contributions
/// add; uncovered input elements receive zero. Reject mismatched gradient geometry.
///
/// # Examples
///
/// ```
/// use kernix_core::{Order,shape::Kahen,tensor::Tensor};
/// use kernix_ops::neural::*;
/// let a=Tensor::from_vec(vec![1.0f32;16],Kahen::new([1,1,4,4])?,Order::C)?;
/// let g=avg_pool2d(&a,[2,2],[2,2])?;
/// let dx=avg_pool2d_backward(a.shape().dims(),&g,[2,2],[2,2])?;
/// assert_eq!(dx.storage_slice(),&[0.25;16]);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn avg_pool2d_backward<T: FloatMath + AddAssign, G: TensorInput<T>>(
    input_dims: impl AsRef<[usize]>,
    gradient: &G,
    window: [usize; 2],
    stride: [usize; 2],
) -> Result<Tensor<T>, OpsError> {
    let dims = input_dims.as_ref();
    let out = pool_dims(dims, window, stride)?;
    if gradient.dims() != out {
        return Err(invalid(
            "avg_pool2d_backward",
            "gradient shape differs from forward output",
        ));
    }
    let mut dx = Tensor::filled(Kahen::new(dims)?, Order::C, align_of::<T>(), T::zero())?;
    if out.contains(&0) {
        return Ok(dx);
    }
    for n in 0..out[0] {
        for c in 0..out[1] {
            for y in 0..out[2] {
                for x in 0..out[3] {
                    let dy = *gradient.get(&[n, c, y, x])? / T::from_count(window[0] * window[1]);
                    for ky in 0..window[0] {
                        for kx in 0..window[1] {
                            *dx.get_mut(&[n, c, y * stride[0] + ky, x * stride[1] + kx])? += dy;
                        }
                    }
                }
            }
        }
    }
    Ok(dx)
}
/// Maximum-pooling VJP. Route each gradient to the first maximum (first NaN
/// takes priority), and sum overlapping contributions. Input values are required
/// to select winners; mismatched output gradients return an error.
///
/// # Examples
///
/// ```
/// use kernix_core::{Order,shape::Kahen,tensor::Tensor};
/// use kernix_ops::neural::*;
/// let a=Tensor::from_vec(vec![1.0f32;16],Kahen::new([1,1,4,4])?,Order::C)?;
/// let g=max_pool2d(&a,[2,2],[2,2])?;
/// let dx=max_pool2d_backward(&a,&g,[2,2],[2,2])?;
/// assert_eq!(dx.storage_slice()[0],1.0);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn max_pool2d_backward<T: FloatMath + AddAssign, A: TensorInput<T>, G: TensorInput<T>>(
    input: &A,
    gradient: &G,
    window: [usize; 2],
    stride: [usize; 2],
) -> Result<Tensor<T>, OpsError> {
    let out = pool_dims(input.dims(), window, stride)?;
    if gradient.dims() != out {
        return Err(invalid(
            "max_pool2d_backward",
            "gradient shape differs from forward output",
        ));
    }
    let mut dx = Tensor::filled(
        Kahen::new(input.dims())?,
        Order::C,
        align_of::<T>(),
        T::zero(),
    )?;
    if out.contains(&0) {
        return Ok(dx);
    }
    for n in 0..out[0] {
        for c in 0..out[1] {
            for y in 0..out[2] {
                for x in 0..out[3] {
                    let mut best = None;
                    let mut winner = [0; 4];
                    for ky in 0..window[0] {
                        for kx in 0..window[1] {
                            let idx = [n, c, y * stride[0] + ky, x * stride[1] + kx];
                            let v = *input.get(&idx)?;
                            if best.is_none_or(|b| {
                                !FloatMath::is_nan(b) && (FloatMath::is_nan(v) || v > b)
                            }) {
                                best = Some(v);
                                winner = idx;
                            }
                        }
                    }
                    *dx.get_mut(&winner)? += *gradient.get(&[n, c, y, x])?;
                }
            }
        }
    }
    Ok(dx)
}
