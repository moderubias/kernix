//! Adam.
use super::*;

/// Adam hyperparameters; nonzero weight decay selects decoupled AdamW updates.
#[derive(Debug, Clone, Copy)]
pub struct AdamOptions<T: TrainFloat> {
    /// Positive finite step size; default 0.001.
    pub learning_rate: T,
    /// First-moment exponential retention in [0,1); default 0.9.
    pub beta1: T,
    /// Second-moment retention in [0,1); default 0.999.
    pub beta2: T,
    /// Positive finite denominator epsilon; default 1e-8.
    pub epsilon: T,
    /// Nonnegative finite decoupled weight decay; default zero.
    pub weight_decay: T,
}
impl<T: TrainFloat> Default for AdamOptions<T> {
    fn default() -> Self {
        Self {
            learning_rate: T::from_f64(0.001),
            beta1: T::from_f64(0.9),
            beta2: T::from_f64(0.999),
            epsilon: T::from_f64(1e-8),
            weight_decay: T::zero(),
        }
    }
}
#[derive(Clone)]
pub(crate) struct AdamState<T> {
    pub(crate) owner: Rc<()>,
    pub(crate) m: Vec<T>,
    pub(crate) v: Vec<T>,
    pub(crate) step: u64,
    pub(crate) beta1_power: T,
    pub(crate) beta2_power: T,
}
/// Adam/AdamW with first/second moments keyed by stable parameter identity.
/// State is independent per parameter, including update count and bias correction.
/// Cloned parameters do not share moments. All step candidates validate before commit.
pub struct Adam<T: TrainFloat> {
    pub(crate) options: AdamOptions<T>,
    pub(crate) states: Vec<AdamState<T>>,
}
impl<T: TrainFloat> Adam<T> {
    /// Construct standard Adam defaults with an explicit learning rate.
    pub fn new(learning_rate: T) -> Result<Self, TrainingError> {
        Self::from_options(AdamOptions {
            learning_rate,
            ..Default::default()
        })
    }
    /// Validate all hyperparameters. No fast-math or implicit dtype promotion is used.
    pub fn from_options(options: AdamOptions<T>) -> Result<Self, TrainingError> {
        let o = &options;
        if [o.learning_rate, o.beta1, o.beta2, o.epsilon, o.weight_decay]
            .iter()
            .any(|x| !FloatMath::is_finite(*x))
            || o.learning_rate <= T::zero()
            || o.epsilon <= T::zero()
            || o.weight_decay < T::zero()
            || o.beta1 < T::zero()
            || o.beta1 >= T::one()
            || o.beta2 < T::zero()
            || o.beta2 >= T::one()
        {
            return Err(TrainingError::Invalid("invalid Adam hyperparameter domain"));
        }
        Ok(Self {
            options,
            states: Vec::new(),
        })
    }
    /// Inspect the immutable hyperparameters; construct a new optimizer to change policy.
    pub fn options(&self) -> AdamOptions<T> {
        self.options
    }
    /// Number of parameter identities with allocated moments.
    pub fn state_count(&self) -> usize {
        self.states.len()
    }
    /// Discard all moments and per-parameter update counts, retaining hyperparameters.
    pub fn reset(&mut self) {
        self.states.clear();
    }
    /// Apply a checked batch of updates. The update is
    /// p - lr*(m_hat/(sqrt(v_hat)+epsilon) + weight_decay*p).
    /// Moment overflow, nonfinite gradients, shape errors and counter overflow
    /// leave all parameters and moments unchanged. State lookup is O(parameter count).
    pub fn step(
        &mut self,
        updates: &mut [(&mut Parameter<T>, &Tensor<T>)],
    ) -> Result<(), TrainingError> {
        let mut pending = Vec::with_capacity(updates.len());
        let o = self.options;
        for (parameter, gradient) in updates.iter() {
            validate(parameter, gradient)?;
            let position = self
                .states
                .iter()
                .position(|s| Rc::ptr_eq(&s.owner, &parameter.owner));
            let mut state = position
                .map(|i| self.states[i].clone())
                .unwrap_or_else(|| AdamState {
                    owner: parameter.owner.clone(),
                    m: vec![T::zero(); parameter.value.numel()],
                    v: vec![T::zero(); parameter.value.numel()],
                    step: 0,
                    beta1_power: T::one(),
                    beta2_power: T::one(),
                });
            state.step = state
                .step
                .checked_add(1)
                .ok_or(TrainingError::Invalid("Adam update counter overflow"))?;
            state.beta1_power = state.beta1_power * o.beta1;
            state.beta2_power = state.beta2_power * o.beta2;
            let mut next = Vec::with_capacity(parameter.value.numel());
            // Gradients can have arbitrary validated layouts: materialize logical order.
            let logical = gradient.to_owned_contiguous(Order::C)?;
            for (i, (&p, &g)) in parameter
                .value
                .storage_slice()
                .iter()
                .zip(logical.storage_slice())
                .enumerate()
            {
                state.m[i] = o.beta1 * state.m[i] + (T::one() - o.beta1) * g;
                state.v[i] = o.beta2 * state.v[i] + (T::one() - o.beta2) * g * g;
                let mh = state.m[i] / (T::one() - state.beta1_power);
                let vh = state.v[i] / (T::one() - state.beta2_power);
                next.push(
                    p - o.learning_rate
                        * (mh / (FloatMath::sqrt(vh) + o.epsilon) + o.weight_decay * p),
                );
            }
            finite(&state.m)?;
            finite(&state.v)?;
            finite(&next)?;
            pending.push((
                position,
                state,
                Tensor::from_vec(next, parameter.value.shape().clone(), Order::C)?,
            ));
        }
        for ((parameter, _), (position, state, value)) in updates.iter_mut().zip(pending) {
            parameter.value = value;
            if let Some(i) = position {
                self.states[i] = state
            } else {
                self.states.push(state);
            }
        }
        Ok(())
    }
}
