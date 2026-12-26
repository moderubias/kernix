use alloc::vec::Vec;
use core::{fmt, ops::Index};

use smallvec::SmallVec;

use super::{
    INLINE_RANK, Kotei, Shape, ShapeError,
    axis::normalize_axis,
    broadcast::{broadcast_dims, can_broadcast_to},
    utils::{numel, validate_dims},
};

/// A validated dynamic-rank shape. Kahen means variable in Japanese.
///
/// Ranks up to six are stored inline; larger ranks use the heap. A scalar has no
/// axes and one element. Dimensions may be zero; the nonzero product must fit usize.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Kahen {
    dims: SmallVec<[usize; INLINE_RANK]>,
}

impl Kahen {
    /// Validate dimensions and construct a shape in O(rank). Any zero makes the
    /// element count zero; otherwise an overflowing product returns an error.
    ///
    /// # Examples
    ///
    /// ```
    /// use kernix_core::shape::{Kahen, Kotei};
    /// let shape = Kahen::new([2,1,3])?;
    /// # Ok::<(), kernix_core::shape::ShapeError>(())
    /// ```
    pub fn new(dims: impl AsRef<[usize]>) -> Result<Self, ShapeError> {
        let dims = dims.as_ref();

        validate_dims(dims)?;

        Ok(Self::from_validated_dims(dims))
    }

    /// Construct a rank-zero scalar with one element and no dimensions.
    #[inline]
    ///
    /// # Examples
    ///
    /// ```
    /// use kernix_core::shape::{Kahen, Kotei};
    /// let shape = Kahen::scalar();
    /// assert_eq!(shape.numel(),1);
    /// # Ok::<(), kernix_core::shape::ShapeError>(())
    /// ```
    pub const fn scalar() -> Self {
        Self {
            dims: SmallVec::new_const(),
        }
    }

    /// Borrow the dimension sizes in axis order, without allocating. O(1).
    #[inline]
    ///
    /// # Examples
    ///
    /// ```
    /// use kernix_core::shape::{Kahen, Kotei};
    /// let shape = Kahen::new([2,1,3])?;
    /// assert_eq!(shape.dims(), &[2,1,3]);
    /// # Ok::<(), kernix_core::shape::ShapeError>(())
    /// ```
    pub fn dims(&self) -> &[usize] {
        &self.dims
    }

    /// Return the number of axes. Scalars have rank zero. O(1).
    #[inline]
    ///
    /// # Examples
    ///
    /// ```
    /// use kernix_core::shape::{Kahen, Kotei};
    /// let shape = Kahen::new([2,1,3])?;
    /// assert_eq!(shape.rank(),3);
    /// # Ok::<(), kernix_core::shape::ShapeError>(())
    /// ```
    pub fn rank(&self) -> usize {
        self.dims.len()
    }

    /// Return whether the shape has no axes (and therefore one element). O(1).
    #[inline]
    ///
    /// # Examples
    ///
    /// ```
    /// use kernix_core::shape::{Kahen, Kotei};
    /// let shape = Kahen::new([2,1,3])?;
    /// assert!(!shape.is_scalar());
    /// # Ok::<(), kernix_core::shape::ShapeError>(())
    /// ```
    pub fn is_scalar(&self) -> bool {
        self.dims.is_empty()
    }

    /// Return whether any dimension is zero. O(rank).
    #[inline]
    ///
    /// # Examples
    ///
    /// ```
    /// use kernix_core::shape::{Kahen, Kotei};
    /// let shape = Kahen::new([2,1,3])?;
    /// assert!(!shape.is_zero_sized());
    /// # Ok::<(), kernix_core::shape::ShapeError>(())
    /// ```
    pub fn is_zero_sized(&self) -> bool {
        self.dims.contains(&0)
    }

    /// Return the logical element count. Scalars contain one element; any zero
    /// dimension makes the count zero. Shape validation prevents product overflow.
    #[inline]
    ///
    /// # Examples
    ///
    /// ```
    /// use kernix_core::shape::{Kahen, Kotei};
    /// let shape = Kahen::new([2,1,3])?;
    /// assert_eq!(shape.numel(),6);
    /// # Ok::<(), kernix_core::shape::ShapeError>(())
    /// ```
    pub fn numel(&self) -> usize {
        numel(&self.dims)
    }

    /// Normalize a signed axis into 0..rank; -1 selects the last axis.
    /// Returns an out-of-bounds error for invalid axes, including any axis on a scalar.
    #[inline]
    ///
    /// # Examples
    ///
    /// ```
    /// use kernix_core::shape::{Kahen, Kotei};
    /// let shape = Kahen::new([2,1,3])?;
    /// assert_eq!(shape.axis(-1)?,2);
    /// # Ok::<(), kernix_core::shape::ShapeError>(())
    /// ```
    pub fn axis(&self, axis: isize) -> Result<usize, ShapeError> {
        normalize_axis(self.rank(), axis)
    }

    /// Return the dimension at a signed axis, or an axis error. O(1).
    #[inline]
    ///
    /// # Examples
    ///
    /// ```
    /// use kernix_core::shape::{Kahen, Kotei};
    /// let shape = Kahen::new([2,1,3])?;
    /// assert_eq!(shape.dim(-1)?,3);
    /// # Ok::<(), kernix_core::shape::ShapeError>(())
    /// ```
    pub fn dim(&self, axis: isize) -> Result<usize, ShapeError> {
        Ok(self.dims[self.axis(axis)?])
    }

    /// Return a shape with one dimension replaced, revalidating element count.
    /// Zero is allowed. Invalid axes and overflowing nonzero products return errors. O(rank).
    ///
    /// # Examples
    ///
    /// ```
    /// use kernix_core::shape::{Kahen, Kotei};
    /// let shape = Kahen::new([2,1,3])?;
    /// assert_eq!(shape.with_dim(-1,4)?.numel(),8);
    /// # Ok::<(), kernix_core::shape::ShapeError>(())
    /// ```
    pub fn with_dim(&self, axis: isize, value: usize) -> Result<Self, ShapeError> {
        let axis = self.axis(axis)?;

        let mut dims = self.dims.clone();
        dims[axis] = value;

        validate_dims(&dims)?;

        Ok(Self { dims })
    }

    /// Test directional broadcasting to the target: source rank cannot exceed
    /// target rank, and each trailing source dimension must equal the target or one.
    /// A singleton broadcasts to zero, but zero cannot broadcast to one. O(max rank).
    ///
    /// # Examples
    ///
    /// ```
    /// use kernix_core::shape::{Kahen, Kotei};
    /// let shape = Kahen::new([2,1,3])?;
    /// assert!(shape.can_broadcast_to(&Kahen::new([2,4,3])?));
    /// # Ok::<(), kernix_core::shape::ShapeError>(())
    /// ```
    pub fn can_broadcast_to<S>(&self, target: &S) -> bool
    where
        S: Shape + ?Sized,
    {
        can_broadcast_to(self.dims(), target.dims())
    }

    /// Compute the smallest common trailing-axis broadcast shape.
    /// Equal dimensions are retained; a singleton takes the other dimension (including zero).
    /// Incompatible dimensions or an overflowing result return an error. O(max rank).
    ///
    /// # Examples
    ///
    /// ```
    /// use kernix_core::shape::{Kahen, Kotei};
    /// let shape = Kahen::new([2,1,3])?;
    /// assert_eq!(shape.broadcast(&Kahen::new([4,3])?)?.dims(),&[2,4,3]);
    /// # Ok::<(), kernix_core::shape::ShapeError>(())
    /// ```
    pub fn broadcast<S>(&self, other: &S) -> Result<Self, ShapeError>
    where
        S: Shape + ?Sized,
    {
        let dims = broadcast_dims(self.dims(), other.dims())?;

        Ok(Self { dims })
    }

    /// Broadcast a sequence of shapes, returning a scalar for an empty sequence.
    /// Returns the first incompatibility or overflowing result.
    ///
    /// # Examples
    ///
    /// ```
    /// use kernix_core::shape::{Kahen, Kotei};
    /// let shape = Kahen::new([2,1,3])?;
    /// assert_eq!(Kahen::broadcast_shapes([&shape])?.dims(), shape.dims());
    /// # Ok::<(), kernix_core::shape::ShapeError>(())
    /// ```
    pub fn broadcast_shapes<'a>(
        shapes: impl IntoIterator<Item = &'a Self>,
    ) -> Result<Self, ShapeError> {
        shapes
            .into_iter()
            .try_fold(Self::scalar(), |acc, shape| acc.broadcast(shape))
    }

    #[inline]
    pub(crate) fn from_validated_dims(dims: impl AsRef<[usize]>) -> Self {
        Self {
            dims: SmallVec::from_slice(dims.as_ref()),
        }
    }
}

mod axes;
mod traits;
