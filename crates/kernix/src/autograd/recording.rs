//! Recording.
use super::*;

impl<T: TrainFloat> Tape<T> {
    binary!(add, Add);
    binary!(sub, Sub);
    binary!(mul, Mul);
    binary!(div, Div);
    unary!(relu, Relu);
    unary!(tanh, Tanh);
    unary!(sigmoid, Sigmoid);
    unary!(exp, Exp);
    unary!(ln, Ln);
    unary!(sqrt, Sqrt);
    /// Record vector, matrix or batched matmul with the same geometry as [`crate::matmul`].
    /// Batch axes broadcast right-aligned. VJPs sum broadcast contributions back to
    /// each operand, including empty batches; vector dot products produce scalars.
    /// Scalars are invalid operands. Gradients allocate CPU outputs, without copying
    /// operands for their virtual singleton axes or transposed contraction views.
    pub fn matmul(&mut self, left: &Variable, right: &Variable) -> Result<Variable, AutogradError> {
        let a = self.index(left)?;
        let b = self.index(right)?;
        let value = crate::matmul(&self.nodes[a].value, &self.nodes[b].value)?;
        self.record(
            value,
            Op::Matmul(a, b),
            self.nodes[a].requires_grad || self.nodes[b].requires_grad,
        )
    }
    /// Record a last-axis dense transform of `[...,in]` input with `[out,in]`
    /// weights, including vector inputs and empty leading batch axes. An optional
    /// bias broadcasts to the product (conventionally `[out]`), preserving the
    /// existing permute/matmul/add composition and shared parameter identity.
    pub fn linear(
        &mut self,
        input: &Variable,
        weight: &Variable,
        bias: Option<&Variable>,
    ) -> Result<Variable, AutogradError> {
        let w = self.permute(weight, &[1, 0])?;
        let value = self.matmul(input, &w)?;
        if let Some(bias) = bias {
            self.add(&value, bias)
        } else {
            Ok(value)
        }
    }
    /// Sum every element into a rank-zero value. Empty input has sum zero and
    /// an empty input gradient. See the module example for branching accumulation.
    pub fn sum(&mut self, input: &Variable) -> Result<Variable, AutogradError> {
        self.reduce(input, false)
    }
    /// Mean every element into a rank-zero value. Empty inputs return EmptyReduction.
    pub fn mean(&mut self, input: &Variable) -> Result<Variable, AutogradError> {
        self.reduce(input, true)
    }
    /// Record sum over signed axes, with optional retained singleton dimensions.
    /// Empty axes are the identity; empty reduced extents contribute zero.
    /// Invalid/duplicate axes fail as in [`crate::sum_axes`]. The VJP broadcasts
    /// its exact-shape seed to the input, allocating one input-shaped derivative.
    pub fn sum_axes(
        &mut self,
        input: &Variable,
        axes: &[isize],
        keepdims: bool,
    ) -> Result<Variable, AutogradError> {
        self.reduce_axes(input, axes, keepdims, false)
    }
    /// Record population mean over signed axes, retaining dimensions if requested.
    /// Empty reductions fail when output contains elements; empty outputs are valid.
    /// VJPs preserve dtype and scale each derivative by the reduced element count.
    pub fn mean_axes(
        &mut self,
        input: &Variable,
        axes: &[isize],
        keepdims: bool,
    ) -> Result<Variable, AutogradError> {
        self.reduce_axes(input, axes, keepdims, true)
    }
    fn reduce_axes(
        &mut self,
        input: &Variable,
        axes: &[isize],
        keepdims: bool,
        mean: bool,
    ) -> Result<Variable, AutogradError> {
        let a = self.index(input)?;
        let value = if mean {
            crate::mean_axes(&self.nodes[a].value, axes, keepdims)?
        } else {
            crate::sum_axes(&self.nodes[a].value, axes, keepdims)?
        };
        // The forward operation has already validated signed axes and duplicates.
        let rank = self.nodes[a].value.rank();
        let axes = axes
            .iter()
            .map(|&axis| {
                if axis < 0 {
                    rank.checked_add_signed(axis).expect("validated axis")
                } else {
                    axis as usize
                }
            })
            .collect();
        self.record(
            value,
            Op::ReduceAxes(a, axes, mean),
            self.nodes[a].requires_grad,
        )
    }
    fn reduce(&mut self, input: &Variable, mean: bool) -> Result<Variable, AutogradError> {
        let a = self.index(input)?;
        let v = if mean {
            crate::mean_all(&self.nodes[a].value)?
        } else {
            crate::sum_all(&self.nodes[a].value)?
        };
        self.record(
            Tensor::from_vec(vec![v], Kahen::scalar(), Order::C)?,
            Op::Sum(a, mean),
            self.nodes[a].requires_grad,
        )
    }
    /// Record a same-numel reshape. Values are materialized in logical C order;
    /// this changes graph tensor geometry, not the pure Shape API.
    pub fn reshape(
        &mut self,
        input: &Variable,
        dims: impl AsRef<[usize]>,
    ) -> Result<Variable, AutogradError> {
        let a = self.index(input)?;
        let value = self.nodes[a]
            .value
            .reshape_view(dims, Order::C)?
            .to_owned_contiguous(Order::C)?;
        self.record(value, Op::Reshape(a), self.nodes[a].requires_grad)
    }
    /// Record a complete axis permutation and its inverse-gradient permutation.
    /// Invalid or duplicate axes return a shape/layout error.
    pub fn permute(&mut self, input: &Variable, axes: &[usize]) -> Result<Variable, AutogradError> {
        let a = self.index(input)?;
        let value = self.nodes[a]
            .value
            .permute(axes)?
            .to_owned_contiguous(Order::C)?;
        self.record(
            value,
            Op::Permute(a, axes.to_vec()),
            self.nodes[a].requires_grad,
        )
    }
    /// Record an axis slice with the same start/length/nonzero signed-step contract
    /// as [`Tensor::slice_axis`]. Copies selected values into the owned tape; use a
    /// plain Tensor view for zero-copy inference. The VJP scatters the seed into a
    /// zero-filled input-shaped buffer, leaving unselected elements at zero.
    pub fn slice_axis(
        &mut self,
        input: &Variable,
        axis: usize,
        start: usize,
        len: usize,
        step: isize,
    ) -> Result<Variable, AutogradError> {
        let a = self.index(input)?;
        let value = self.nodes[a]
            .value
            .slice_axis(axis, start, len, step)?
            .to_owned_contiguous(Order::C)?;
        self.record(
            value,
            Op::Slice(a, axis, start, len, step),
            self.nodes[a].requires_grad,
        )
    }
    /// Record finite-input softmax on a signed axis. Its VJP uses the full
    /// Jacobian-vector identity, not independent sigmoid derivatives.
    pub fn softmax(&mut self, input: &Variable, axis: isize) -> Result<Variable, AutogradError> {
        self.normalized(input, axis, false)
    }
    /// Record log-softmax with a stable VJP, rejecting unrepresentable log values.
    pub fn log_softmax(
        &mut self,
        input: &Variable,
        axis: isize,
    ) -> Result<Variable, AutogradError> {
        self.normalized(input, axis, true)
    }
    fn normalized(
        &mut self,
        input: &Variable,
        axis: isize,
        log: bool,
    ) -> Result<Variable, AutogradError> {
        let a = self.index(input)?;
        let value = if log {
            crate::log_softmax(&self.nodes[a].value, axis)?
        } else {
            crate::softmax(&self.nodes[a].value, axis)?
        };
        self.record(
            value,
            Op::Softmax(a, axis, log),
            self.nodes[a].requires_grad,
        )
    }
    /// Record population layer normalization over the last `normalized_rank` axes.
    /// Epsilon is positive, finite and fixed (not differentiated). Input/statistics
    /// and derivatives must be finite/representable; see [`crate::neural::layer_norm`].
    /// Backward recomputes statistics, allocating CPU scratch. Compose `mul`/`add`
    /// with trainable broadcast scale/bias for affine normalization.
    pub fn layer_norm(
        &mut self,
        input: &Variable,
        normalized_rank: usize,
        epsilon: T,
    ) -> Result<Variable, AutogradError> {
        let a = self.index(input)?;
        let value = crate::neural::layer_norm(&self.nodes[a].value, normalized_rank, epsilon)?;
        self.record(
            value,
            Op::LayerNorm(a, normalized_rank, epsilon),
            self.nodes[a].requires_grad,
        )
    }
    /// Record grouped/dilated NCHW cross-correlation, differentiating both input
    /// and weights. Add a broadcast bias separately. See neural::conv2d geometry.
    pub fn conv2d(
        &mut self,
        input: &Variable,
        weight: &Variable,
        options: Conv2dOptions,
    ) -> Result<Variable, AutogradError> {
        let a = self.index(input)?;
        let b = self.index(weight)?;
        let value = crate::neural::conv2d(&self.nodes[a].value, &self.nodes[b].value, options)?;
        self.record(
            value,
            Op::Conv(a, b, options),
            self.nodes[a].requires_grad || self.nodes[b].requires_grad,
        )
    }
    /// Record NCHW average pooling without padding, summing overlapping VJP contributions.
    pub fn avg_pool2d(
        &mut self,
        input: &Variable,
        window: [usize; 2],
        stride: [usize; 2],
    ) -> Result<Variable, AutogradError> {
        self.pool(input, window, stride, false)
    }
    /// Record NCHW maximum pooling. First ties/NaNs select the VJP winner; tape
    /// inputs themselves must be finite. ReLU/sqrt/domain conventions are explicit.
    pub fn max_pool2d(
        &mut self,
        input: &Variable,
        window: [usize; 2],
        stride: [usize; 2],
    ) -> Result<Variable, AutogradError> {
        self.pool(input, window, stride, true)
    }
    fn pool(
        &mut self,
        input: &Variable,
        w: [usize; 2],
        s: [usize; 2],
        max: bool,
    ) -> Result<Variable, AutogradError> {
        let a = self.index(input)?;
        let value = if max {
            crate::neural::max_pool2d(&self.nodes[a].value, w, s)?
        } else {
            crate::neural::avg_pool2d(&self.nodes[a].value, w, s)?
        };
        self.record(value, Op::Pool(a, w, s, max), self.nodes[a].requires_grad)
    }
    /// Record mean categorical cross-entropy of logits `[...,classes]` and integer
    /// labels. Labels are copied into the graph; no target derivative is defined.
    pub fn cross_entropy(
        &mut self,
        logits: &Variable,
        labels: &[usize],
    ) -> Result<Variable, AutogradError> {
        let a = self.index(logits)?;
        let loss = crate::neural::cross_entropy_with_logits(&self.nodes[a].value, labels)?;
        self.record(
            Tensor::from_vec(vec![loss], Kahen::scalar(), Order::C)?,
            Op::CrossEntropy(a, labels.to_vec()),
            self.nodes[a].requires_grad,
        )
    }
    /// Record mean squared error of equal-shaped tensors. Both operands are
    /// differentiable when trainable; constants do not retain gradients.
    pub fn mse(
        &mut self,
        prediction: &Variable,
        target: &Variable,
    ) -> Result<Variable, AutogradError> {
        let a = self.index(prediction)?;
        let b = self.index(target)?;
        let loss = crate::neural::mse_loss(&self.nodes[a].value, &self.nodes[b].value)?;
        self.record(
            Tensor::from_vec(vec![loss], Kahen::scalar(), Order::C)?,
            Op::Mse(a, b),
            self.nodes[a].requires_grad || self.nodes[b].requires_grad,
        )
    }
    /// Record stable binary cross-entropy with logits. Targets in `[0,1]` can be
    /// trainable, in which case their derivative is -logit/count.
    pub fn binary_cross_entropy(
        &mut self,
        logits: &Variable,
        target: &Variable,
    ) -> Result<Variable, AutogradError> {
        let a = self.index(logits)?;
        let b = self.index(target)?;
        let loss = crate::neural::binary_cross_entropy_with_logits(
            &self.nodes[a].value,
            &self.nodes[b].value,
        )?;
        self.record(
            Tensor::from_vec(vec![loss], Kahen::scalar(), Order::C)?,
            Op::Bce(a, b),
            self.nodes[a].requires_grad || self.nodes[b].requires_grad,
        )
    }
}
