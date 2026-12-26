//! Backward.
use super::*;

impl<T: TrainFloat> Tape<T> {
    /// Differentiate a scalar with seed one, returning fresh gradients. Repeated
    /// calls do not implicitly accumulate. Use Gradients::accumulate explicitly.
    pub fn backward(&self, loss: &Variable) -> Result<Gradients<T>, AutogradError> {
        let index = self.index(loss)?;
        if !self.nodes[index].value.shape().is_scalar() {
            return Err(AutogradError::ExpectedScalar);
        }
        self.backward_with(
            loss,
            &Tensor::from_vec(vec![T::one()], Kahen::scalar(), Order::C)?,
        )
    }
    /// Compute a vector-Jacobian product with an exact-shape finite seed. Branches
    /// accumulate by parent node; constants and disconnected leaves have no gradient.
    /// No higher-order graph is retained. Singular/nonfinite derivatives are errors.
    pub fn backward_with(
        &self,
        output: &Variable,
        seed: &Tensor<T>,
    ) -> Result<Gradients<T>, AutogradError> {
        let root = self.index(output)?;
        if seed.shape().dims() != self.nodes[root].value.shape().dims() {
            return Err(AutogradError::GradientShape);
        }
        finite(seed, root)?;
        let mut values = vec![None; self.nodes.len()];
        if self.nodes[root].requires_grad {
            values[root] = Some(seed.to_owned_contiguous(Order::C)?);
        }
        for index in (0..=root).rev() {
            let (parent_grads, current) = values.split_at_mut(index);
            let Some(g) = current[0].as_ref() else {
                continue;
            };
            let node = &self.nodes[index];
            let value = |i: usize| &self.nodes[i].value;
            // The first contribution to x*x owns its buffer. Double it in
            // place, preserving g*x + g*x. With an earlier contribution keep
            // the two ordinary sends so (old + g*x) + g*x is not regrouped.
            if let Op::Mul(a, b) = node.op {
                if a == b && parent_grads[a].is_none() {
                    let mut dx = crate::mul(g, value(a))?;
                    finite(&dx, a)?;
                    for x in dx.storage_slice_mut() {
                        *x = core::ops::Add::add(*x, *x);
                    }
                    finite(&dx, a)?;
                    parent_grads[a] = Some(dx);
                    continue;
                }
            }
            let mut send =
                |i: usize, gradient: Tensor<T>| accumulate(&self.nodes, parent_grads, i, gradient);
            match &node.op {
                Op::Leaf => (),
                Op::Add(a, b) => {
                    send(*a, g.clone())?;
                    send(*b, g.clone())?;
                }
                Op::Sub(a, b) => {
                    send(*a, g.clone())?;
                    send(*b, crate::neg(g)?)?;
                }
                Op::Mul(a, b) => {
                    send(*a, crate::mul(g, value(*b))?)?;
                    send(*b, crate::mul(g, value(*a))?)?;
                }
                Op::Div(a, b) => {
                    let da = crate::div(g, value(*b))?;
                    let db = crate::neg(&crate::mul(&da, &node.value)?)?;
                    send(*a, da)?;
                    send(*b, db)?;
                }
                Op::Matmul(a, b) => {
                    self.matmul_vjp(a, b, g, &mut send)?;
                }
                Op::ReduceAxes(a, axes, mean) => {
                    let mut dims = value(*a).shape().dims().to_vec();
                    for &axis in axes {
                        dims[axis] = 1;
                    }
                    let seed = g.reshape_view(dims, Order::C)?;
                    let expanded = seed.broadcast_to(value(*a).shape().dims())?;
                    let count = if *mean && !value(*a).is_empty() {
                        // A nonempty validated tensor bounds every subproduct.
                        T::from_count(
                            axes.iter()
                                .map(|&axis| value(*a).shape().dims()[axis])
                                .product(),
                        )
                    } else {
                        T::one()
                    };
                    send(*a, crate::map(&expanded, |x| *x / count)?)?;
                }
                Op::Sum(a, mean) => {
                    let count = if *mean {
                        T::from_count(value(*a).numel())
                    } else {
                        T::one()
                    };
                    send(
                        *a,
                        Tensor::filled(
                            value(*a).shape().clone(),
                            Order::C,
                            align_of::<T>(),
                            g.storage_slice()[0] / count,
                        )?,
                    )?;
                }
                Op::Reshape(a) => send(
                    *a,
                    g.reshape_view(value(*a).shape().dims(), Order::C)?
                        .to_owned_contiguous(Order::C)?,
                )?,
                Op::Permute(a, axes) => {
                    let mut inv = vec![0; axes.len()];
                    for (i, &axis) in axes.iter().enumerate() {
                        inv[axis] = i;
                    }
                    send(*a, g.permute(inv)?.to_owned_contiguous(Order::C)?)?;
                }
                Op::Slice(a, axis, start, len, step) => {
                    let mut dx = Tensor::zeros(value(*a).shape().dims())?;
                    {
                        let mut destination =
                            dx.view_mut()?.slice_axis(*axis, *start, *len, *step)?;
                        crate::assign(&mut destination, g)?;
                    }
                    send(*a, dx)?;
                }
                Op::Relu(a) => send(
                    *a,
                    crate::zip_map(
                        g,
                        value(*a),
                        |g, x| if *x > T::zero() { *g } else { T::zero() },
                    )?,
                )?,
                Op::Tanh(a) => send(
                    *a,
                    crate::zip_map(g, &node.value, |g, y| *g * (T::one() - *y * *y))?,
                )?,
                Op::Sigmoid(a) => send(
                    *a,
                    crate::zip_map(g, &node.value, |g, y| *g * *y * (T::one() - *y))?,
                )?,
                Op::Exp(a) => send(*a, crate::mul(g, &node.value)?)?,
                Op::Ln(a) => send(*a, crate::div(g, value(*a))?)?,
                Op::Sqrt(a) => send(
                    *a,
                    crate::zip_map(g, &node.value, |g, y| (*g / T::from_count(2)) / *y)?,
                )?,
                Op::Softmax(a, axis, log) => {
                    let gradient = if *log {
                        let sum = crate::sum_axes(g, &[*axis], true)?;
                        crate::sub(g, &crate::mul(&crate::exp(&node.value)?, &sum)?)?
                    } else {
                        let dot = crate::sum_axes(&crate::mul(g, &node.value)?, &[*axis], true)?;
                        crate::mul(&node.value, &crate::sub(g, &dot)?)?
                    };
                    send(*a, gradient)?;
                }
                Op::LayerNorm(a, rank, epsilon) => {
                    send(
                        *a,
                        crate::neural::layer_norm_backward(value(*a), g, *rank, *epsilon)?,
                    )?;
                }
                Op::Conv(a, b, options) => {
                    let (dx, dw) =
                        crate::neural::conv2d_backward(value(*a), value(*b), g, *options)?;
                    send(*a, dx)?;
                    send(*b, dw)?;
                }
                Op::Pool(a, w, s, max) => {
                    let dx = if *max {
                        crate::neural::max_pool2d_backward(value(*a), g, *w, *s)?
                    } else {
                        crate::neural::avg_pool2d_backward(value(*a).shape().dims(), g, *w, *s)?
                    };
                    send(*a, dx)?;
                }
                Op::CrossEntropy(a, labels) => {
                    let mut dx = crate::softmax(value(*a), -1)?;
                    let classes = value(*a).shape().dims()[value(*a).rank() - 1];
                    for (row, &target) in labels.iter().enumerate() {
                        dx.storage_slice_mut()[row * classes + target] =
                            dx.storage_slice()[row * classes + target] - T::one();
                    }
                    let scale = g.storage_slice()[0] / T::from_count(labels.len());
                    for x in dx.storage_slice_mut() {
                        *x = *x * scale;
                    }
                    send(*a, dx)?;
                }
                Op::Mse(a, b) => {
                    let scale = (g.storage_slice()[0] / T::from_count(value(*a).numel()))
                        * T::from_count(2);
                    let dx = crate::zip_map(value(*a), value(*b), |a, b| (*a - *b) * scale)?;
                    let dt = crate::neg(&dx)?;
                    send(*a, dx)?;
                    send(*b, dt)?;
                }
                Op::Bce(a, b) => {
                    let scale = g.storage_slice()[0] / T::from_count(value(*a).numel());
                    let dx =
                        crate::map(&crate::sub(&crate::sigmoid(value(*a))?, value(*b))?, |x| {
                            *x * scale
                        })?;
                    let dt = crate::map(value(*a), |x| -*x * scale)?;
                    send(*a, dx)?;
                    send(*b, dt)?;
                }
            }
        }
        Ok(Gradients {
            values,
            owner: self.owner.clone(),
        })
    }
}
