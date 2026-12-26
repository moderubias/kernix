//! Portable neural-network primitives with explicit NCHW geometry.
//!
//! ```
//! use kernix_core::{Order, shape::Kahen, tensor::Tensor};
//! use kernix_ops::neural::{conv2d, Conv2dOptions, avg_pool2d};
//! let image=Tensor::from_vec(vec![1.0f32;16],Kahen::new([1,1,4,4])?,Order::C)?;
//! let filter=Tensor::from_vec(vec![1.0f32;9],Kahen::new([1,1,3,3])?,Order::C)?;
//! let features=conv2d(&image,&filter,Conv2dOptions::default())?;
//! assert_eq!(avg_pool2d(&features,[2,2],[2,2])?.storage_slice(), &[9.0]);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use crate::{FloatMath, OpsError, TensorInput};
use alloc::{vec, vec::Vec};
use core::{mem::align_of, ops::AddAssign};
use kernix_core::{
    Order,
    shape::Kahen,
    tensor::{Tensor, TensorBuildError},
};

/// Two-dimensional cross-correlation options (the usual neural-network convolution).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Conv2dOptions {
    /// Vertical/horizontal output step. Both must be positive.
    pub stride: [usize; 2],
    /// Symmetric top/bottom and left/right zero padding.
    pub padding: [usize; 2],
    /// Vertical/horizontal kernel dilation. Both must be positive.
    pub dilation: [usize; 2],
    /// Independent channel groups; positive and divides both channel counts.
    pub groups: usize,
}
impl Default for Conv2dOptions {
    fn default() -> Self {
        Self {
            stride: [1, 1],
            padding: [0, 0],
            dilation: [1, 1],
            groups: 1,
        }
    }
}
fn invalid(operation: &'static str, parameter: &'static str) -> OpsError {
    OpsError::InvalidParameter {
        operation,
        parameter,
    }
}
fn rank4(dims: &[usize], op: &'static str) -> Result<[usize; 4], OpsError> {
    Kahen::new(dims)?;
    dims.try_into().map_err(|_| OpsError::ExactRank {
        operation: op,
        expected: 4,
        actual: dims.len(),
    })
}
fn extent(
    size: usize,
    kernel: usize,
    stride: usize,
    padding: usize,
    dilation: usize,
) -> Result<usize, OpsError> {
    if kernel == 0 || stride == 0 || dilation == 0 {
        return Err(invalid(
            "spatial geometry",
            "kernel, stride and dilation must be positive",
        ));
    }
    let effective = (kernel - 1)
        .checked_mul(dilation)
        .and_then(|x| x.checked_add(1))
        .ok_or(OpsError::DimensionOverflow { axis: 2 })?;
    let padded = padding
        .checked_mul(2)
        .and_then(|p| size.checked_add(p))
        .ok_or(OpsError::DimensionOverflow { axis: 2 })?;
    Ok(if padded < effective {
        0
    } else {
        (padded - effective) / stride + 1
    })
}
struct ConvGeometry {
    input: [usize; 4],
    weight: [usize; 4],
    output: [usize; 4],
    options: Conv2dOptions,
}
impl ConvGeometry {
    fn new(input: &[usize], weight: &[usize], options: Conv2dOptions) -> Result<Self, OpsError> {
        let input = rank4(input, "conv2d")?;
        let weight = rank4(weight, "conv2d weights")?;
        let [n, ci, h, w] = input;
        let [co, cg, kh, kw] = weight;
        let g = options.groups;
        if g == 0 || ci == 0 || co == 0 || ci % g != 0 || co % g != 0 || cg != ci / g {
            return Err(invalid(
                "conv2d",
                "groups and input/output channels must agree",
            ));
        }
        let oh = extent(
            h,
            kh,
            options.stride[0],
            options.padding[0],
            options.dilation[0],
        )?;
        let ow = extent(
            w,
            kw,
            options.stride[1],
            options.padding[1],
            options.dilation[1],
        )?;
        let output = [n, co, oh, ow];
        Kahen::new(output)?;
        Ok(Self {
            input,
            weight,
            output,
            options,
        })
    }
    fn position(&self, oy: usize, ox: usize, ky: usize, kx: usize) -> Option<(usize, usize)> {
        let y = (oy * self.options.stride[0] + ky * self.options.dilation[0])
            .checked_sub(self.options.padding[0])?;
        let x = (ox * self.options.stride[1] + kx * self.options.dilation[1])
            .checked_sub(self.options.padding[1])?;
        (y < self.input[2] && x < self.input[3]).then_some((y, x))
    }
}
fn flatten<E: Into<OpsError>>(err: TensorBuildError<E>) -> OpsError {
    match err {
        TensorBuildError::Tensor(e) => e.into(),
        TensorBuildError::Initialize { error, .. } => error.into(),
    }
}

fn offset4(i: [usize; 4], dims: [usize; 4]) -> usize {
    ((i[0] * dims[1] + i[1]) * dims[2] + i[2]) * dims[3] + i[3]
}
fn read4<T: Copy, A: TensorInput<T>>(
    input: &A,
    values: Option<&[T]>,
    i: [usize; 4],
    dims: [usize; 4],
) -> Result<T, OpsError> {
    if let Some(values) = values {
        Ok(values[offset4(i, dims)])
    } else {
        Ok(*input.get(&i)?)
    }
}

mod convolution;
pub use convolution::{conv2d, conv2d_backward, conv2d_reference};
mod pooling;
pub use pooling::{avg_pool2d, avg_pool2d_backward, max_pool2d, max_pool2d_backward};
mod linear;
pub use linear::linear;
mod loss;
pub use loss::{binary_cross_entropy_with_logits, cross_entropy_with_logits, mse_loss};
mod normalization;
pub use normalization::{layer_norm, layer_norm_backward};
