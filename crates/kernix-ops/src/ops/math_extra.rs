//! Stable elementary functions and attention-oriented softmax variants.
//!
//! These portable `no_std` reference kernels intentionally use checked logical
//! indexing. They work for arbitrary validated C/F, reversed and broadcast views.
//! Backends may replace execution while preserving the public numerical contract.

use alloc::vec;
use core::mem::align_of;
use kernix_core::{layout::Order, shape::Kahen, tensor::Tensor};

use super::{
    OpsError, TensorInput,
    broadcast::next_c,
    elementwise::{map, zip_map},
    error::flatten_build_error,
    indexed::normalized_axis,
    math::{FloatMath, scalar_softplus},
};

// Inputs are finite and temperature is positive. Subtract first for nearby
// logits; divide first only when opposite-sign subtraction overflowed.
fn scaled_difference<T: FloatMath>(value: T, maximum: T, temperature: T) -> T {
    let difference = value - maximum;
    if FloatMath::is_finite(difference) {
        difference / temperature
    } else {
        value / temperature - maximum / temperature
    }
}

mod elementary;
pub use elementary::{
    FloatTrig, atan2, cos, expm1, hypot, log1mexp, log1p, logaddexp, logdiffexp, logsigmoid, mish,
    rsqrt, sin, softplus_beta,
};
mod masked;
pub use masked::{
    log_softmax_temperature, masked_log_softmax, masked_log_softmax_temperature, masked_softmax,
    masked_softmax_temperature, softmax_temperature,
};
mod online;
pub use online::{
    log_softmax_online, logsumexp_online_all, logsumexp_online_axis, softmax_online,
    softmax_online_temperature,
};
