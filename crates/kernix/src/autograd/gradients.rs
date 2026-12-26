//! Gradients.
use super::*;

// Reuse a derivative's owned contiguous buffer when removing virtual axes or
// reversing a broadcast reduction. Layout validation remains checked.
pub(super) fn reshape_owned<T>(
    mut value: Tensor<T>,
    dims: impl AsRef<[usize]>,
) -> Result<Tensor<T>, AutogradError> {
    let layout = value
        .layout()
        .reshape_view(dims, Order::C)
        .map_err(TensorError::from)?;
    value.set_layout(layout)?;
    Ok(value)
}
pub(super) fn accumulate<T: TrainFloat>(
    nodes: &[Node<T>],
    gradients: &mut [Option<Tensor<T>>],
    index: usize,
    gradient: Tensor<T>,
) -> Result<(), AutogradError> {
    if !nodes[index].requires_grad {
        return Ok(());
    }
    let dims = nodes[index].value.shape().dims();
    let gradient = if gradient.shape().dims() == dims {
        gradient
    } else {
        let gd = gradient.shape().dims();
        if gd.len() < dims.len() {
            return Err(AutogradError::GradientShape);
        }
        let lead = gd.len() - dims.len();
        if gd[lead..]
            .iter()
            .zip(dims)
            .any(|(&from, &to)| from != to && to != 1)
        {
            return Err(AutogradError::GradientShape);
        }
        let axes: Vec<isize> = (0..gd.len())
            .filter(|&axis| axis < lead || dims[axis - lead] == 1 && gd[axis] != 1)
            .map(|x| x as isize)
            .collect();
        reshape_owned(crate::sum_axes(&gradient, &axes, true)?, dims)?
    };
    finite(&gradient, index)?;
    // These buffers belong exclusively to this backward invocation. Mutating one
    // cannot alter a primal, a retained Gradients value, or a later backward call.
    // On error the entire local result is discarded. Keep the strided fallback.
    if let Some(old) = &mut gradients[index] {
        if let (Ok(left), Ok(right)) = (
            old.as_contiguous_mut_slice(Order::C),
            gradient.as_contiguous_slice(Order::C),
        ) {
            for (old, &value) in left.iter_mut().zip(right) {
                // Preserve Add semantics for custom scalars (AddAssign can differ).
                *old = core::ops::Add::add(*old, value);
            }
            finite(old, index)?;
            return Ok(());
        }
    }
    if let Some(old) = &gradients[index] {
        let combined = crate::add(old, &gradient)?;
        finite(&combined, index)?;
        gradients[index] = Some(combined);
    } else {
        gradients[index] = Some(gradient);
    }
    Ok(())
}
/// Owned first-order derivatives for a specific graph generation/snapshot.
/// Separate backward calls start fresh, so training loops cannot accidentally
/// retain stale accumulated derivatives through hidden tape state.
pub struct Gradients<T: TrainFloat> {
    pub(super) values: Vec<Option<Tensor<T>>>,
    pub(super) owner: Rc<()>,
}
impl<T: TrainFloat> Gradients<T> {
    /// Borrow a derivative, or None for constants/disconnected values. Reject
    /// handles from another graph generation or later than this snapshot.
    pub fn get(&self, variable: &Variable) -> Result<Option<&Tensor<T>>, AutogradError> {
        if !Rc::ptr_eq(&self.owner, &variable.owner) || variable.index >= self.values.len() {
            return Err(AutogradError::ForeignVariable);
        }
        Ok(self.values[variable.index].as_ref())
    }
    /// Explicitly add another backward result from the same graph snapshot.
    /// Validate all sums before replacing this result, so failure is transactional.
    pub fn accumulate(&mut self, other: &Self) -> Result<(), AutogradError> {
        if !Rc::ptr_eq(&self.owner, &other.owner) || self.values.len() != other.values.len() {
            return Err(AutogradError::GradientShape);
        }
        let mut values = Vec::with_capacity(self.values.len());
        for (index, (a, b)) in self.values.iter().zip(&other.values).enumerate() {
            let v = match (a, b) {
                (Some(a), Some(b)) => Some(crate::add(a, b)?),
                (Some(a), None) => Some(a.clone()),
                (None, Some(b)) => Some(b.clone()),
                _ => None,
            };
            if let Some(v) = &v {
                finite(v, index)?;
            }
            values.push(v);
        }
        self.values = values;
        Ok(())
    }
}
