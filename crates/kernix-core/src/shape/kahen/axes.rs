//! Axes.
use super::*;

impl Kahen {
    /// Insert a singleton axis at a position in 0..=rank.
    /// Returns an axis error outside that range. Element count is unchanged. O(rank).
    ///
    /// # Examples
    ///
    /// ```
    /// use kernix_core::shape::{Kahen, Kotei};
    /// let shape = Kahen::new([2,1,3])?;
    /// assert_eq!(shape.insert_axis(0)?.rank(),4);
    /// # Ok::<(), kernix_core::shape::ShapeError>(())
    /// ```
    pub fn insert_axis(&self, axis: usize) -> Result<Self, ShapeError> {
        let rank = self.rank();

        if axis > rank {
            return Err(ShapeError::AxisPositionOutOfBounds { axis, rank });
        }

        let mut dims = self.dims.clone();
        dims.insert(axis, 1);

        Ok(Self { dims })
    }

    /// Remove all singleton axes without changing the number of elements.
    ///
    /// # Examples
    ///
    /// ```
    /// use kernix_core::shape::{Kahen, Kotei};
    /// let shape = Kahen::new([2,1,3])?;
    /// assert_eq!(shape.squeeze().dims(),&[2,3]);
    /// # Ok::<(), kernix_core::shape::ShapeError>(())
    /// ```
    pub fn squeeze(&self) -> Self {
        let dims: SmallVec<[usize; INLINE_RANK]> =
            self.dims.iter().copied().filter(|&dim| dim != 1).collect();
        Self { dims }
    }

    /// Alias of `insert_axis`, corresponding to NumPy/PyTorch terminology.
    #[inline]
    ///
    /// # Examples
    ///
    /// ```
    /// use kernix_core::shape::{Kahen, Kotei};
    /// let shape = Kahen::new([2,1,3])?;
    /// assert_eq!(shape.unsqueeze(3)?.rank(),4);
    /// # Ok::<(), kernix_core::shape::ShapeError>(())
    /// ```
    pub fn unsqueeze(&self, axis: usize) -> Result<Self, ShapeError> {
        self.insert_axis(axis)
    }

    /// Swap two existing axes, retaining the element count.
    ///
    /// # Examples
    ///
    /// ```
    /// use kernix_core::shape::{Kahen, Kotei};
    /// let shape = Kahen::new([2,1,3])?;
    /// assert_eq!(shape.swap_axes(0,2)?.dims(),&[3,1,2]);
    /// # Ok::<(), kernix_core::shape::ShapeError>(())
    /// ```
    pub fn swap_axes(&self, left: usize, right: usize) -> Result<Self, ShapeError> {
        let rank = self.rank();
        if left >= rank {
            return Err(ShapeError::AxisPositionOutOfBounds { axis: left, rank });
        }
        if right >= rank {
            return Err(ShapeError::AxisPositionOutOfBounds { axis: right, rank });
        }
        let mut dims = self.dims.clone();
        dims.swap(left, right);
        Ok(Self { dims })
    }

    /// Remove any axis and validate the remaining element count.
    ///
    /// Unlike [`Self::squeeze_axis`], this can change the number of elements.
    /// Removing a zero-sized axis can expose an overflowing product.
    /// Returns an axis or element-count error; runs in O(rank).
    ///
    /// ```
    /// use kernix_core::shape::Kahen;
    /// let shape = Kahen::new([2, 3])?;
    /// assert_eq!(shape.remove_axis(0)?.dims(), &[3]);
    /// # Ok::<(), kernix_core::shape::ShapeError>(())
    /// ```
    pub fn remove_axis(&self, axis: usize) -> Result<Self, ShapeError> {
        if axis >= self.rank() {
            return Err(ShapeError::AxisPositionOutOfBounds {
                axis,
                rank: self.rank(),
            });
        }
        let mut dims = self.dims.clone();
        dims.remove(axis);
        Self::new(dims)
    }

    /// Remove a singleton axis, returning an error for an invalid axis or a
    /// non-singleton dimension. Element count is unchanged. O(rank).
    ///
    /// # Examples
    ///
    /// ```
    /// use kernix_core::shape::{Kahen, Kotei};
    /// let shape = Kahen::new([2,1,3])?;
    /// assert_eq!(shape.squeeze_axis(1)?.dims(),&[2,3]);
    /// # Ok::<(), kernix_core::shape::ShapeError>(())
    /// ```
    pub fn squeeze_axis(&self, axis: usize) -> Result<Self, ShapeError> {
        let rank = self.rank();

        if axis >= rank {
            return Err(ShapeError::AxisPositionOutOfBounds { axis, rank });
        }

        let dim = self.dims[axis];

        if dim != 1 {
            return Err(ShapeError::AxisNotSingleton { axis, dim });
        }

        let mut dims = self.dims.clone();
        dims.remove(axis);

        Ok(Self { dims })
    }

    /// Reorder axes according to a complete permutation.
    /// Returns an error for duplicate, missing or out-of-range axes. O(rank).
    ///
    /// # Examples
    ///
    /// ```
    /// use kernix_core::shape::{Kahen, Kotei};
    /// let shape = Kahen::new([2,1,3])?;
    /// assert_eq!(shape.permute([2,0,1])?.dims(),&[3,2,1]);
    /// # Ok::<(), kernix_core::shape::ShapeError>(())
    /// ```
    pub fn permute(&self, axes: impl AsRef<[usize]>) -> Result<Self, ShapeError> {
        let axes = axes.as_ref();
        let rank = self.rank();

        if axes.len() != rank {
            return Err(ShapeError::RankMismatch {
                expected: rank,
                actual: axes.len(),
            });
        }

        let mut seen = SmallVec::<[bool; INLINE_RANK]>::new();
        seen.resize(rank, false);

        let mut dims = SmallVec::<[usize; INLINE_RANK]>::with_capacity(rank);

        for &axis in axes {
            if axis >= rank {
                return Err(ShapeError::AxisPositionOutOfBounds { axis, rank });
            }

            if seen[axis] {
                return Err(ShapeError::DuplicateAxis { axis });
            }

            seen[axis] = true;
            dims.push(self.dims[axis]);
        }

        Ok(Self { dims })
    }
}
