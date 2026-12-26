//! Linear.
use super::*;

/// Dense affine transform of the last input axis; weights use `[out,in]`, bias `[out]`.
/// Leading batch/sequence axes are retained. No implicit dtype conversion occurs.
/// Invalid dimensions or access/allocation errors fail explicitly. Allocates C-order.
///
/// # Examples
///
/// ```
/// use kernix_core::{Order,shape::Kahen,tensor::Tensor};
/// use kernix_ops::neural::*;
/// let a=Tensor::from_vec(vec![1.0f32;16],Kahen::new([1,1,4,4])?,Order::C)?;
/// let weights=Tensor::from_vec(vec![1.0f32;8],Kahen::new([2,4])?,Order::C)?;
/// let out=linear(&a,&weights,None)?;
/// assert_eq!(out.shape().dims(),&[1,1,4,2]);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn linear<T: FloatMath + AddAssign, A: TensorInput<T>, W: TensorInput<T>>(
    input: &A,
    weight: &W,
    bias: Option<&dyn TensorInput<T>>,
) -> Result<Tensor<T>, OpsError> {
    let dims = input.dims();
    let w = weight.dims();
    Kahen::new(dims)?;
    Kahen::new(w)?;
    if dims.is_empty() || w.len() != 2 || dims[dims.len() - 1] != w[1] {
        return Err(invalid(
            "linear",
            "input [...,in] and weight [out,in] required",
        ));
    }
    if bias.is_some_and(|b| b.dims() != [w[0]]) {
        return Err(invalid("linear", "bias must have shape [out]"));
    }
    let mut out = dims.to_vec();
    let last = out.len() - 1;
    out[last] = w[0];
    let mut from = vec![0; dims.len()];
    Tensor::try_from_fn(Kahen::new(out)?, Order::C, align_of::<T>(), |i| {
        from.copy_from_slice(i);
        let co = i[last];
        let mut value = if let Some(b) = bias {
            *b.get(&[co])?
        } else {
            T::zero()
        };
        for k in 0..w[1] {
            from[last] = k;
            value += *input.get(&from)? * *weight.get(&[co, k])?;
        }
        Ok::<T, OpsError>(value)
    })
    .map_err(flatten)
}
