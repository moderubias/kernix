//! Elementary.
use super::*;

/// Scalar trigonometric and hypot primitives supported by `libm` in `no_std`.
pub trait FloatTrig: FloatMath {
    /// Compute sine in radians; infinite arguments produce NaN.
    fn sin(self) -> Self;
    /// Compute cosine in radians; infinite arguments produce NaN.
    fn cos(self) -> Self;
    /// Compute the signed angle in radians for coordinates (self, x), respecting signed zeros.
    fn atan2(self, x: Self) -> Self;
    /// Compute sqrt(self*self + x*x) with scaling to reduce intermediate overflow.
    fn hypot(self, x: Self) -> Self;
}

impl FloatTrig for f32 {
    fn sin(self) -> Self {
        #[cfg(all(feature = "std", not(feature = "portable-math")))]
        {
            f32::sin(self)
        }
        #[cfg(any(not(feature = "std"), feature = "portable-math"))]
        {
            libm::sinf(self)
        }
    }
    fn cos(self) -> Self {
        #[cfg(all(feature = "std", not(feature = "portable-math")))]
        {
            f32::cos(self)
        }
        #[cfg(any(not(feature = "std"), feature = "portable-math"))]
        {
            libm::cosf(self)
        }
    }
    fn atan2(self, x: Self) -> Self {
        #[cfg(all(feature = "std", not(feature = "portable-math")))]
        {
            f32::atan2(self, x)
        }
        #[cfg(any(not(feature = "std"), feature = "portable-math"))]
        {
            libm::atan2f(self, x)
        }
    }
    fn hypot(self, x: Self) -> Self {
        #[cfg(all(feature = "std", not(feature = "portable-math")))]
        {
            f32::hypot(self, x)
        }
        #[cfg(any(not(feature = "std"), feature = "portable-math"))]
        {
            libm::hypotf(self, x)
        }
    }
}

impl FloatTrig for f64 {
    fn sin(self) -> Self {
        #[cfg(all(feature = "std", not(feature = "portable-math")))]
        {
            f64::sin(self)
        }
        #[cfg(any(not(feature = "std"), feature = "portable-math"))]
        {
            libm::sin(self)
        }
    }
    fn cos(self) -> Self {
        #[cfg(all(feature = "std", not(feature = "portable-math")))]
        {
            f64::cos(self)
        }
        #[cfg(any(not(feature = "std"), feature = "portable-math"))]
        {
            libm::cos(self)
        }
    }
    fn atan2(self, x: Self) -> Self {
        #[cfg(all(feature = "std", not(feature = "portable-math")))]
        {
            f64::atan2(self, x)
        }
        #[cfg(any(not(feature = "std"), feature = "portable-math"))]
        {
            libm::atan2(self, x)
        }
    }
    fn hypot(self, x: Self) -> Self {
        #[cfg(all(feature = "std", not(feature = "portable-math")))]
        {
            f64::hypot(self, x)
        }
        #[cfg(any(not(feature = "std"), feature = "portable-math"))]
        {
            libm::hypot(self, x)
        }
    }
}

/// Elementwise accurate `ln(1+x)` for small `x`.
///
/// # Examples
///
/// ```
/// use kernix_core::{Order, shape::Kahen, tensor::Tensor};
/// use kernix_ops::log1p;
/// let mut a = Tensor::from_vec(vec![1.0,2.0,3.0,4.0], Kahen::new([2,2])?, Order::C)?;
/// let result = log1p(&a)?;
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn log1p<T: FloatMath, A: TensorInput<T>>(source: &A) -> Result<Tensor<T>, OpsError> {
    map(source, |x| FloatMath::ln_1p(*x))
}

/// Elementwise accurate `exp(x)-1` for small `x`.
///
/// # Examples
///
/// ```
/// use kernix_core::{Order, shape::Kahen, tensor::Tensor};
/// use kernix_ops::expm1;
/// let mut a = Tensor::from_vec(vec![1.0,2.0,3.0,4.0], Kahen::new([2,2])?, Order::C)?;
/// let result = expm1(&a)?;
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn expm1<T: FloatMath, A: TensorInput<T>>(source: &A) -> Result<Tensor<T>, OpsError> {
    map(source, |x| FloatMath::exp_m1(*x))
}

/// Stable `log(1 - exp(x))` on x <= 0, including values close to zero.
/// Values above zero produce NaN according to the real-domain restriction.
fn scalar_log1mexp<T: FloatMath>(x: T) -> T {
    let cutoff = -FloatMath::ln(T::from_count(2));
    if x < cutoff {
        FloatMath::ln_1p(-FloatMath::exp(x))
    } else {
        FloatMath::ln(-FloatMath::exp_m1(x))
    }
}

/// Allocate stable log(1-exp(x)) for x <= 0.
/// Zero maps to negative infinity, positive inputs to NaN, and negative infinity to zero.
///
/// # Examples
///
/// ```
/// use kernix_core::{Order, shape::Kahen, tensor::Tensor};
/// use kernix_ops::log1mexp;
/// let mut a = Tensor::from_vec(vec![1.0,2.0,3.0,4.0], Kahen::new([2,2])?, Order::C)?;
/// let result = log1mexp(&a)?;
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn log1mexp<T: FloatMath, A: TensorInput<T>>(source: &A) -> Result<Tensor<T>, OpsError> {
    map(source, |x| scalar_log1mexp(*x))
}

/// Stable `log(exp(a)-exp(b))`, defined for a >= b (otherwise NaN).
/// Equal finite values return -infinity; b=-infinity gives a.
///
/// # Examples
///
/// ```
/// use kernix_core::{Order, shape::Kahen, tensor::Tensor};
/// use kernix_ops::logdiffexp;
/// let mut a = Tensor::from_vec(vec![1.0,2.0,3.0,4.0], Kahen::new([2,2])?, Order::C)?;
/// let result = logdiffexp(&a, &a)?;
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn logdiffexp<T: FloatMath, A: TensorInput<T>, B: TensorInput<T>>(
    left: &A,
    right: &B,
) -> Result<Tensor<T>, OpsError> {
    zip_map(left, right, |a, b| {
        if *a == *b {
            return if *a > T::zero() && !FloatMath::is_finite(*a) {
                T::zero() / T::zero() // inf - inf is undefined
            } else {
                -T::one() / T::zero()
            };
        }
        if !FloatMath::is_finite(*b) && *b < T::zero() {
            return *a;
        }
        *a + scalar_log1mexp(*b - *a)
    })
}

/// Generalized softplus `ln(1+exp(beta*x))/beta`, beta > 0 and finite.
/// Uses `log1p` and stable branches to avoid overflow for finite x.
///
/// # Examples
///
/// ```
/// use kernix_core::{Order, shape::Kahen, tensor::Tensor};
/// use kernix_ops::softplus_beta;
/// let mut a = Tensor::from_vec(vec![1.0,2.0,3.0,4.0], Kahen::new([2,2])?, Order::C)?;
/// let result = softplus_beta(&a, 2.0)?;
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn softplus_beta<T: FloatMath, A: TensorInput<T>>(
    source: &A,
    beta: T,
) -> Result<Tensor<T>, OpsError> {
    if !FloatMath::is_finite(beta) || beta <= T::zero() {
        return Err(OpsError::InvalidParameter {
            operation: "softplus_beta",
            parameter: "beta (must be finite and > 0)",
        });
    }
    map(source, |x| {
        if *x > T::zero() {
            *x + FloatMath::ln_1p(FloatMath::exp(-(beta * *x))) / beta
        } else {
            FloatMath::ln_1p(FloatMath::exp(beta * *x)) / beta
        }
    })
}

/// Stable `log(exp(a) + exp(b))`; handles both infinities and IEEE NaNs.
fn scalar_logaddexp<T: FloatMath>(a: T, b: T) -> T {
    if FloatMath::is_nan(a) || FloatMath::is_nan(b) {
        return a + b;
    }
    if a == b {
        return if FloatMath::is_finite(a) {
            a + FloatMath::ln(T::from_count(2))
        } else {
            a // +inf/+inf or -inf/-inf
        };
    }
    let (hi, lo) = if a > b { (a, b) } else { (b, a) };
    if !FloatMath::is_finite(hi) || !FloatMath::is_finite(lo) {
        return hi;
    }
    hi + FloatMath::ln_1p(FloatMath::exp(lo - hi))
}

/// Stable, broadcasting binary log-add-exp; unlike ordinary addition it
/// computes in the log domain and never exponentiates a large positive value.
///
/// # Examples
///
/// ```
/// use kernix_core::{Order, shape::Kahen, tensor::Tensor};
/// use kernix_ops::logaddexp;
/// let mut a = Tensor::from_vec(vec![1.0,2.0,3.0,4.0], Kahen::new([2,2])?, Order::C)?;
/// let result = logaddexp(&a, &a)?;
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn logaddexp<T: FloatMath, A: TensorInput<T>, B: TensorInput<T>>(
    left: &A,
    right: &B,
) -> Result<Tensor<T>, OpsError> {
    zip_map(left, right, |a, b| scalar_logaddexp(*a, *b))
}

/// `log(sigmoid(x)) = -softplus(-x)`, avoiding underflow in `sigmoid(x)`.
///
/// # Examples
///
/// ```
/// use kernix_core::{Order, shape::Kahen, tensor::Tensor};
/// use kernix_ops::logsigmoid;
/// let mut a = Tensor::from_vec(vec![1.0,2.0,3.0,4.0], Kahen::new([2,2])?, Order::C)?;
/// let result = logsigmoid(&a)?;
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn logsigmoid<T: FloatMath, A: TensorInput<T>>(source: &A) -> Result<Tensor<T>, OpsError> {
    map(source, |x| -scalar_softplus(-*x))
}

/// Mish activation, `x * tanh(softplus(x))`. The `-inf` limit is zero.
///
/// # Examples
///
/// ```
/// use kernix_core::{Order, shape::Kahen, tensor::Tensor};
/// use kernix_ops::mish;
/// let mut a = Tensor::from_vec(vec![1.0,2.0,3.0,4.0], Kahen::new([2,2])?, Order::C)?;
/// let result = mish(&a)?;
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn mish<T: FloatMath, A: TensorInput<T>>(source: &A) -> Result<Tensor<T>, OpsError> {
    map(source, |x| {
        if *x < T::zero() && !FloatMath::is_finite(*x) {
            T::zero()
        } else {
            *x * FloatMath::tanh(scalar_softplus(*x))
        }
    })
}

/// Reciprocal square root (negative inputs follow IEEE floating-point rules).
///
/// # Examples
///
/// ```
/// use kernix_core::{Order, shape::Kahen, tensor::Tensor};
/// use kernix_ops::rsqrt;
/// let mut a = Tensor::from_vec(vec![1.0,2.0,3.0,4.0], Kahen::new([2,2])?, Order::C)?;
/// let result = rsqrt(&a)?;
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn rsqrt<T: FloatMath, A: TensorInput<T>>(source: &A) -> Result<Tensor<T>, OpsError> {
    map(source, |x| T::one() / FloatMath::sqrt(*x))
}

/// Compute sine in radians; infinite arguments produce NaN.
///
/// # Examples
///
/// ```
/// use kernix_core::{Order, shape::Kahen, tensor::Tensor};
/// use kernix_ops::sin;
/// let mut a = Tensor::from_vec(vec![1.0,2.0,3.0,4.0], Kahen::new([2,2])?, Order::C)?;
/// let result = sin(&a)?;
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn sin<T: FloatTrig, A: TensorInput<T>>(source: &A) -> Result<Tensor<T>, OpsError> {
    map(source, |x| FloatTrig::sin(*x))
}

/// Compute cosine in radians; infinite arguments produce NaN.
///
/// # Examples
///
/// ```
/// use kernix_core::{Order, shape::Kahen, tensor::Tensor};
/// use kernix_ops::cos;
/// let mut a = Tensor::from_vec(vec![1.0,2.0,3.0,4.0], Kahen::new([2,2])?, Order::C)?;
/// let result = cos(&a)?;
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn cos<T: FloatTrig, A: TensorInput<T>>(source: &A) -> Result<Tensor<T>, OpsError> {
    map(source, |x| FloatTrig::cos(*x))
}

/// IEEE-style `atan2(y, x)`, with NumPy-style broadcasting.
///
/// # Examples
///
/// ```
/// use kernix_core::{Order, shape::Kahen, tensor::Tensor};
/// use kernix_ops::atan2;
/// let mut a = Tensor::from_vec(vec![1.0,2.0,3.0,4.0], Kahen::new([2,2])?, Order::C)?;
/// let result = atan2(&a, &a)?;
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn atan2<T: FloatTrig, A: TensorInput<T>, B: TensorInput<T>>(
    y: &A,
    x: &B,
) -> Result<Tensor<T>, OpsError> {
    zip_map(y, x, |a, b| FloatTrig::atan2(*a, *b))
}

/// Overflow/underflow-resistant `hypot(x, y)`, with broadcasting.
///
/// # Examples
///
/// ```
/// use kernix_core::{Order, shape::Kahen, tensor::Tensor};
/// use kernix_ops::hypot;
/// let mut a = Tensor::from_vec(vec![1.0,2.0,3.0,4.0], Kahen::new([2,2])?, Order::C)?;
/// let result = hypot(&a, &a)?;
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn hypot<T: FloatTrig, A: TensorInput<T>, B: TensorInput<T>>(
    x: &A,
    y: &B,
) -> Result<Tensor<T>, OpsError> {
    zip_map(x, y, |a, b| FloatTrig::hypot(*a, *b))
}
