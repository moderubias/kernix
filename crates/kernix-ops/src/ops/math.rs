// Kernix numerics-softmax overlay 04 (applied by tools/kernix-update-04/apply.py)
//! Portable floating-point kernels with explicitly documented IEEE semantics.
//! `libm` permits use on `no_std` targets. Outputs use C-contiguous CPU storage.
use alloc::vec;
use core::{
    mem::align_of,
    ops::{Add, Mul, Neg, Sub},
};
use kernix_core::{layout::Order, shape::Kahen, tensor::Tensor};

use super::{FloatElement, One, OpsError, TensorInput, broadcast::next_c, elementwise::map};

/// Math operations for floating elements. In addition to the reference
/// kernels, acceleration backends may implement these with device intrinsics.
pub trait FloatMath:
    FloatElement
    + One
    + PartialOrd
    + PartialEq
    + Copy
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Neg<Output = Self>
{
    /// Accurate log(1+x), including x close to zero.
    fn ln_1p(self) -> Self {
        Self::ln(Self::one() + self)
    }
    /// Accurate exp(x)-1, including x close to zero.
    fn exp_m1(self) -> Self {
        Self::exp(self) - Self::one()
    }
    /// Compute the natural exponential, following IEEE nonfinite/domain behavior.
    fn exp(self) -> Self;
    /// Compute the natural logarithm; zero gives negative infinity, negatives give NaN.
    fn ln(self) -> Self;
    /// Compute the principal square root; negative finite values give NaN.
    fn sqrt(self) -> Self;
    /// Compute hyperbolic tangent, with limits -1 and +1 at infinities.
    fn tanh(self) -> Self;
    /// Compute the Gaussian error function using the portable scalar implementation.
    fn erf(self) -> Self;
    /// Return absolute magnitude, preserving NaN propagation and making negative zero positive.
    fn abs(self) -> Self;
    /// Test for IEEE NaN; tensor overload allocates a Boolean mask in C order.
    fn is_nan(self) -> bool;
    /// Test that a value is neither infinity nor NaN; tensor overload returns a Boolean mask.
    fn is_finite(self) -> bool;
}

impl FloatMath for f32 {
    fn exp(self) -> Self {
        #[cfg(all(feature = "std", not(feature = "portable-math")))]
        {
            f32::exp(self)
        }
        #[cfg(any(not(feature = "std"), feature = "portable-math"))]
        {
            libm::expf(self)
        }
    }
    fn ln(self) -> Self {
        #[cfg(all(feature = "std", not(feature = "portable-math")))]
        {
            f32::ln(self)
        }
        #[cfg(any(not(feature = "std"), feature = "portable-math"))]
        {
            libm::logf(self)
        }
    }
    fn ln_1p(self) -> Self {
        #[cfg(all(feature = "std", not(feature = "portable-math")))]
        {
            f32::ln_1p(self)
        }
        #[cfg(any(not(feature = "std"), feature = "portable-math"))]
        {
            libm::log1pf(self)
        }
    }
    fn exp_m1(self) -> Self {
        #[cfg(all(feature = "std", not(feature = "portable-math")))]
        {
            f32::exp_m1(self)
        }
        #[cfg(any(not(feature = "std"), feature = "portable-math"))]
        {
            libm::expm1f(self)
        }
    }
    fn sqrt(self) -> Self {
        #[cfg(all(feature = "std", not(feature = "portable-math")))]
        {
            f32::sqrt(self)
        }
        #[cfg(any(not(feature = "std"), feature = "portable-math"))]
        {
            libm::sqrtf(self)
        }
    }
    fn tanh(self) -> Self {
        #[cfg(all(feature = "std", not(feature = "portable-math")))]
        {
            f32::tanh(self)
        }
        #[cfg(any(not(feature = "std"), feature = "portable-math"))]
        {
            libm::tanhf(self)
        }
    }
    fn erf(self) -> Self {
        libm::erff(self)
    }
    fn abs(self) -> Self {
        libm::fabsf(self)
    }
    fn is_nan(self) -> bool {
        f32::is_nan(self)
    }
    fn is_finite(self) -> bool {
        f32::is_finite(self)
    }
}
impl FloatMath for f64 {
    fn exp(self) -> Self {
        #[cfg(all(feature = "std", not(feature = "portable-math")))]
        {
            f64::exp(self)
        }
        #[cfg(any(not(feature = "std"), feature = "portable-math"))]
        {
            libm::exp(self)
        }
    }
    fn ln(self) -> Self {
        #[cfg(all(feature = "std", not(feature = "portable-math")))]
        {
            f64::ln(self)
        }
        #[cfg(any(not(feature = "std"), feature = "portable-math"))]
        {
            libm::log(self)
        }
    }
    fn ln_1p(self) -> Self {
        #[cfg(all(feature = "std", not(feature = "portable-math")))]
        {
            f64::ln_1p(self)
        }
        #[cfg(any(not(feature = "std"), feature = "portable-math"))]
        {
            libm::log1p(self)
        }
    }
    fn exp_m1(self) -> Self {
        #[cfg(all(feature = "std", not(feature = "portable-math")))]
        {
            f64::exp_m1(self)
        }
        #[cfg(any(not(feature = "std"), feature = "portable-math"))]
        {
            libm::expm1(self)
        }
    }
    fn sqrt(self) -> Self {
        #[cfg(all(feature = "std", not(feature = "portable-math")))]
        {
            f64::sqrt(self)
        }
        #[cfg(any(not(feature = "std"), feature = "portable-math"))]
        {
            libm::sqrt(self)
        }
    }
    fn tanh(self) -> Self {
        #[cfg(all(feature = "std", not(feature = "portable-math")))]
        {
            f64::tanh(self)
        }
        #[cfg(any(not(feature = "std"), feature = "portable-math"))]
        {
            libm::tanh(self)
        }
    }
    fn erf(self) -> Self {
        libm::erf(self)
    }
    fn abs(self) -> Self {
        libm::fabs(self)
    }
    fn is_nan(self) -> bool {
        f64::is_nan(self)
    }
    fn is_finite(self) -> bool {
        f64::is_finite(self)
    }
}

macro_rules! float_unary {
    ($name:ident, $method:ident) => {
        /// Allocate an elementwise portable floating-point mathematical function.
        /// Inputs are read in logical order; IEEE domain and nonfinite behavior applies.
        pub fn $name<T: FloatMath, A: TensorInput<T>>(source: &A) -> Result<Tensor<T>, OpsError> {
            map(source, |value| FloatMath::$method(*value))
        }
    };
}
float_unary!(exp, exp);
float_unary!(ln, ln);
float_unary!(sqrt, sqrt);
float_unary!(tanh, tanh);
float_unary!(abs, abs);

/// Test for IEEE NaN; tensor overload allocates a Boolean mask in C order.
///
/// # Examples
///
/// ```
/// use kernix_core::{Order, shape::Kahen, tensor::Tensor};
/// use kernix_ops::is_nan;
/// let mut a = Tensor::from_vec(vec![1.0,2.0,3.0,4.0], Kahen::new([2,2])?, Order::C)?;
/// let result = is_nan(&a)?;
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn is_nan<T: FloatMath, A: TensorInput<T>>(source: &A) -> Result<Tensor<bool>, OpsError> {
    map(source, |value| FloatMath::is_nan(*value))
}
/// Test that a value is neither infinity nor NaN; tensor overload returns a Boolean mask.
///
/// # Examples
///
/// ```
/// use kernix_core::{Order, shape::Kahen, tensor::Tensor};
/// use kernix_ops::is_finite;
/// let mut a = Tensor::from_vec(vec![1.0,2.0,3.0,4.0], Kahen::new([2,2])?, Order::C)?;
/// let result = is_finite(&a)?;
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn is_finite<T: FloatMath, A: TensorInput<T>>(source: &A) -> Result<Tensor<bool>, OpsError> {
    map(source, |value| FloatMath::is_finite(*value))
}

/// ReLU: NaNs propagate; finite negative values become positive zero.
///
/// # Examples
///
/// ```
/// use kernix_core::{Order, shape::Kahen, tensor::Tensor};
/// use kernix_ops::relu;
/// let mut a = Tensor::from_vec(vec![1.0,2.0,3.0,4.0], Kahen::new([2,2])?, Order::C)?;
/// let result = relu(&a)?;
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn relu<T: FloatMath, A: TensorInput<T>>(source: &A) -> Result<Tensor<T>, OpsError> {
    map(source, |value| {
        if FloatMath::is_nan(*value) || *value > T::zero() {
            *value
        } else {
            T::zero()
        }
    })
}

/// Stable sigmoid, avoiding overflow of `exp(-x)` for very negative values.
fn scalar_sigmoid<T: FloatMath>(x: T) -> T {
    if x >= T::zero() {
        T::one() / (T::one() + FloatMath::exp(-x))
    } else {
        let e = FloatMath::exp(x);
        e / (T::one() + e)
    }
}

/// Allocate stable sigmoid values: 1/(1+exp(-x)).
/// Separate sign branches avoid exponential overflow. Infinities map to zero/one; NaNs propagate.
///
/// # Examples
///
/// ```
/// use kernix_core::{Order, shape::Kahen, tensor::Tensor};
/// use kernix_ops::sigmoid;
/// let mut a = Tensor::from_vec(vec![1.0,2.0,3.0,4.0], Kahen::new([2,2])?, Order::C)?;
/// let result = sigmoid(&a)?;
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn sigmoid<T: FloatMath, A: TensorInput<T>>(source: &A) -> Result<Tensor<T>, OpsError> {
    map(source, |value| scalar_sigmoid(*value))
}

/// SiLU / Swish activation: `x * sigmoid(x)`.
///
/// # Examples
///
/// ```
/// use kernix_core::{Order, shape::Kahen, tensor::Tensor};
/// use kernix_ops::silu;
/// let mut a = Tensor::from_vec(vec![1.0,2.0,3.0,4.0], Kahen::new([2,2])?, Order::C)?;
/// let result = silu(&a)?;
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn silu<T: FloatMath, A: TensorInput<T>>(source: &A) -> Result<Tensor<T>, OpsError> {
    map(source, |value| {
        if *value < T::zero() && !FloatMath::is_finite(*value) {
            T::zero()
        } else {
            *value * scalar_sigmoid(*value)
        }
    })
}

/// GELU using the exact Gaussian CDF formulation (`erf`), rather than a tanh
/// approximation. Accuracy depends on the portable libm implementation.
///
/// # Examples
///
/// ```
/// use kernix_core::{Order, shape::Kahen, tensor::Tensor};
/// use kernix_ops::gelu;
/// let mut a = Tensor::from_vec(vec![1.0,2.0,3.0,4.0], Kahen::new([2,2])?, Order::C)?;
/// let result = gelu(&a)?;
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn gelu<T: FloatMath, A: TensorInput<T>>(source: &A) -> Result<Tensor<T>, OpsError> {
    let half = T::one() / T::from_count(2);
    let root_two = FloatMath::sqrt(T::from_count(2));
    map(source, |value| {
        half * *value * (T::one() + FloatMath::erf(*value / root_two))
    })
}

/// Allocate x for nonnegative x and negative_slope*x otherwise.
/// NaNs propagate. Slope uses the element dtype with no implicit promotion.
///
/// # Examples
///
/// ```
/// use kernix_core::{Order, shape::Kahen, tensor::Tensor};
/// use kernix_ops::leaky_relu;
/// let mut a = Tensor::from_vec(vec![1.0,2.0,3.0,4.0], Kahen::new([2,2])?, Order::C)?;
/// let result = leaky_relu(&a, 0.1)?;
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn leaky_relu<T: FloatMath, A: TensorInput<T>>(
    source: &A,
    negative_slope: T,
) -> Result<Tensor<T>, OpsError> {
    map(source, |value| {
        if FloatMath::is_nan(*value) || *value >= T::zero() {
            *value
        } else {
            *value * negative_slope
        }
    })
}

/// Numerically stable softplus, avoiding `exp(x)` overflow for large x.
pub(crate) fn scalar_softplus<T: FloatMath>(value: T) -> T {
    if value > T::zero() {
        value + FloatMath::ln_1p(FloatMath::exp(-value))
    } else {
        FloatMath::ln_1p(FloatMath::exp(value))
    }
}

/// Allocate stable ln(1+exp(x)), using log1p and a sign-dependent branch.
/// Avoids exponential overflow for finite inputs and preserves small positive values.
///
/// # Examples
///
/// ```
/// use kernix_core::{Order, shape::Kahen, tensor::Tensor};
/// use kernix_ops::softplus;
/// let mut a = Tensor::from_vec(vec![1.0,2.0,3.0,4.0], Kahen::new([2,2])?, Order::C)?;
/// let result = softplus(&a)?;
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn softplus<T: FloatMath, A: TensorInput<T>>(source: &A) -> Result<Tensor<T>, OpsError> {
    map(source, |value| scalar_softplus(*value))
}

mod softmax;
pub use softmax::{log_softmax, softmax};
