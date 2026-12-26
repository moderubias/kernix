//! Explicit reverse-mode differentiation: own the tape, values and gradient lifetime.
//!
//! ```
//! use kernix::{autograd::Tape, Kahen, Order, Tensor};
//! let mut tape=Tape::<f64>::new();
//! let x=tape.variable(Tensor::from_vec(vec![2.0,3.0],Kahen::new([2])?,Order::C)?)?;
//! let square=tape.mul(&x,&x)?;
//! let loss=tape.sum(&square)?;
//! let gradients=tape.backward(&loss)?;
//! assert_eq!(gradients.get(&x)?.unwrap().storage_slice(),&[4.0,6.0]);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use crate::{
    FloatMath, Kahen, OpsError, Order, ShapeError, Tensor, TensorError, neural::Conv2dOptions,
};
use alloc::{rc::Rc, vec, vec::Vec};
use core::{mem::align_of, ops::AddAssign};
use thiserror::Error;

/// Floating dtype supported by portable training (f32/f64 implementations provided).
/// Arithmetic preserves the selected dtype; conversion is explicit.
pub trait TrainFloat: FloatMath + crate::MatmulElement + AddAssign + Send + Sync + 'static {
    /// Checkpoint dtype identifier: one for f32, two for f64.
    const DTYPE: u8;
    /// Convert from f64 using this dtype's normal rounding rules.
    fn from_f64(value: f64) -> Self;
    /// Widen to f64; f32 values are represented exactly.
    fn to_f64(self) -> f64;
}
impl TrainFloat for f32 {
    const DTYPE: u8 = 1;
    fn from_f64(value: f64) -> Self {
        value as f32
    }
    fn to_f64(self) -> f64 {
        self as f64
    }
}
impl TrainFloat for f64 {
    const DTYPE: u8 = 2;
    fn from_f64(value: f64) -> Self {
        value
    }
    fn to_f64(self) -> f64 {
        self
    }
}

/// Differentiation, validation or underlying tensor/kernel failure.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum AutogradError {
    /// A kernel rejected its operands or parameters.
    #[error(transparent)]
    Ops(#[from] OpsError),
    /// Tensor storage/layout validation failed.
    #[error(transparent)]
    Tensor(#[from] TensorError),
    /// Shape validation failed.
    #[error(transparent)]
    Shape(#[from] ShapeError),
    /// Handle belongs to another tape, a cleared tape or another graph snapshot.
    #[error("variable or gradients belong to another tape generation")]
    ForeignVariable,
    /// A value or derivative exceeded the finite element domain.
    #[error("nonfinite value or gradient at node {node}")]
    NonFinite {
        /// Node index at which validation failed.
        node: usize,
    },
    /// The default backward seed requires a rank-zero scalar.
    #[error("backward requires a rank-zero loss; use backward_with for a tensor output")]
    ExpectedScalar,
    /// Seed or accumulation gradients do not match the expected geometry/snapshot.
    #[error("gradient shape or graph snapshot mismatch")]
    GradientShape,
}
/// Cheap graph handle. Values and derivatives remain owned by Tape/Gradients.
/// Handles from other tapes or a cleared generation are rejected, including after
/// an old tape is dropped (the ownership token remains alive in the handle).
#[derive(Debug, Clone)]
pub struct Variable {
    index: usize,
    owner: Rc<()>,
}
#[derive(Clone)]
enum Op<T> {
    Leaf,
    Add(usize, usize),
    Sub(usize, usize),
    Mul(usize, usize),
    Div(usize, usize),
    Matmul(usize, usize),
    Sum(usize, bool),
    ReduceAxes(usize, Vec<usize>, bool),
    Reshape(usize),
    Permute(usize, Vec<usize>),
    Slice(usize, usize, usize, usize, isize),
    Relu(usize),
    Tanh(usize),
    Sigmoid(usize),
    Exp(usize),
    Ln(usize),
    Sqrt(usize),
    Softmax(usize, isize, bool),
    LayerNorm(usize, usize, T),
    Conv(usize, usize, Conv2dOptions),
    Pool(usize, [usize; 2], [usize; 2], bool),
    CrossEntropy(usize, Vec<usize>),
    Mse(usize, usize),
    Bce(usize, usize),
}
struct Node<T> {
    value: Tensor<T>,
    op: Op<T>,
    requires_grad: bool,
}
/// Application-owned reverse-mode graph. Values are materialized CPU tensors.
/// No global graph, implicit thread-local state, unsafe code or retained optimizer
/// references are used. Drop/clear releases the graph. This first version supports
/// first-order derivatives; use plain operations for inference without any tape.
pub struct Tape<T: TrainFloat> {
    nodes: Vec<Node<T>>,
    owner: Rc<()>,
    parameters: Vec<(Rc<()>, usize)>,
}
impl<T: TrainFloat> Default for Tape<T> {
    fn default() -> Self {
        Self::new()
    }
}
macro_rules! binary {
    ($name:ident,$op:ident) => {
        #[doc=concat!("Record broadcasting `",stringify!($name),"` and its VJP. Inputs must belong to this tape.\n\nSee the module example; replace `tape.mul(&x,&x)` with this operation.\nResults and gradients are finite-checked; scalar arithmetic retains dtype rounding.")]
        pub fn $name(&mut self,left:&Variable,right:&Variable)->Result<Variable,AutogradError>{
            let a=self.index(left)?;let b=self.index(right)?;
            let value=crate::$name(&self.nodes[a].value,&self.nodes[b].value)?;
            self.record(value,Op::$op(a,b),self.nodes[a].requires_grad||self.nodes[b].requires_grad)
        }
    };
}
macro_rules! unary {
    ($name:ident,$op:ident) => {
        #[doc=concat!("Record elementwise `",stringify!($name),"` and its VJP; see the module's explicit tape example.\nNonfinite forward results or derivatives are errors. ReLU uses derivative zero at zero.")]
        pub fn $name(&mut self,input:&Variable)->Result<Variable,AutogradError>{
            let a=self.index(input)?;let value=crate::$name(&self.nodes[a].value)?;
            self.record(value,Op::$op(a),self.nodes[a].requires_grad)
        }
    };
}
impl<T: TrainFloat> Tape<T> {
    /// Start an empty graph with a fresh ownership generation; performs no allocation
    /// for tensor data. See the module example for a complete differentiation cycle.
    pub fn new() -> Self {
        Self {
            nodes: Vec::new(),
            owner: Rc::new(()),
            parameters: Vec::new(),
        }
    }
    /// Number of stored values, including constants and intermediate operations.
    pub fn len(&self) -> usize {
        self.nodes.len()
    }
    /// Whether this graph stores no values.
    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }
    /// Release graph data and invalidate all existing handles for this tape. Already
    /// returned Gradients remain readable through their own generation handles.
    pub fn clear(&mut self) {
        self.nodes.clear();
        self.parameters.clear();
        self.owner = Rc::new(());
    }
    /// Add a finite-valued trainable leaf. Takes ownership, materializing noncanonical
    /// logical layouts into C order. No other operation can mutate this stored value.
    pub fn variable(&mut self, value: Tensor<T>) -> Result<Variable, AutogradError> {
        self.record(value, Op::Leaf, true)
    }
    /// Add a finite-valued constant. Its derivatives are not retained, even if it
    /// contributes to a trainable descendant's forward computation.
    pub fn constant(&mut self, value: Tensor<T>) -> Result<Variable, AutogradError> {
        self.record(value, Op::Leaf, false)
    }
    /// Borrow an immutable value after validating the handle's graph generation.
    pub fn value(&self, var: &Variable) -> Result<&Tensor<T>, AutogradError> {
        Ok(&self.nodes[self.index(var)?].value)
    }
    /// Copy a value out of the graph, breaking gradient history. Use as a constant
    /// on the next tape for truncated recurrent sequences, or keep as inference state.
    pub fn detach(&self, var: &Variable) -> Result<Tensor<T>, AutogradError> {
        Ok(self.value(var)?.clone())
    }
    pub(crate) fn track_parameter(
        &mut self,
        owner: &Rc<()>,
        value: &Tensor<T>,
    ) -> Result<Variable, AutogradError> {
        if let Some((_, index)) = self.parameters.iter().find(|(id, _)| Rc::ptr_eq(id, owner)) {
            return Ok(Variable {
                index: *index,
                owner: self.owner.clone(),
            });
        }
        let variable = self.variable(value.clone())?;
        self.parameters.push((owner.clone(), variable.index));
        Ok(variable)
    }
    fn index(&self, v: &Variable) -> Result<usize, AutogradError> {
        if Rc::ptr_eq(&self.owner, &v.owner) && v.index < self.nodes.len() {
            Ok(v.index)
        } else {
            Err(AutogradError::ForeignVariable)
        }
    }
    fn record(
        &mut self,
        value: Tensor<T>,
        op: Op<T>,
        requires_grad: bool,
    ) -> Result<Variable, AutogradError> {
        let value = if value.layout().is_c_contiguous()
            && value.origin() == 0
            && value.storage_len() == value.numel()
        {
            value
        } else {
            value.to_owned_contiguous(Order::C)?
        };
        finite(&value, self.nodes.len())?;
        let index = self.nodes.len();
        self.nodes.push(Node {
            value,
            op,
            requires_grad,
        });
        Ok(Variable {
            index,
            owner: self.owner.clone(),
        })
    }
}
fn finite<T: TrainFloat>(value: &Tensor<T>, node: usize) -> Result<(), AutogradError> {
    if value.storage_slice().chunks(256).any(|block| {
        !block
            .iter()
            .fold(true, |ok, x| ok & FloatMath::is_finite(*x))
    }) {
        Err(AutogradError::NonFinite { node })
    } else {
        Ok(())
    }
}
use gradients::{accumulate, reshape_owned};
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unbroadcast_rejects_incompatible_equal_numel_axes() {
        let nodes = [Node {
            value: Tensor::<f64>::ones([2, 3]).unwrap(),
            op: Op::Leaf,
            requires_grad: true,
        }];
        let mut gradients = [None];
        assert!(matches!(
            accumulate(&nodes, &mut gradients, 0, Tensor::ones([1, 6]).unwrap()),
            Err(AutogradError::GradientShape)
        ));
        assert!(gradients[0].is_none());
        accumulate(&nodes, &mut gradients, 0, Tensor::ones([4, 2, 3]).unwrap()).unwrap();
        assert_eq!(gradients[0].as_ref().unwrap().storage_slice(), &[4.0; 6]);
    }
}

mod backward;
mod gradients;
mod matmul_vjp;
mod recording;
pub use gradients::Gradients;
