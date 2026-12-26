//! Axes.
use super::*;

impl<const N: usize> Kotei<N> {
    /// Swap two existing axes without erasing the fixed rank.
    ///
    /// # Examples
    ///
    /// ```
    /// use kernix_core::shape::{Kahen, Kotei};
    /// let shape = Kotei::<3>::new([2,1,3])?;
    /// assert_eq!(shape.swap_axes(0,2)?.dims(),&[3,1,2]);
    /// # Ok::<(), kernix_core::shape::ShapeError>(())
    /// ```
    pub fn swap_axes(&self, left: usize, right: usize) -> Result<Self, ShapeError> {
        if left >= N {
            return Err(ShapeError::AxisPositionOutOfBounds {
                axis: left,
                rank: N,
            });
        }
        if right >= N {
            return Err(ShapeError::AxisPositionOutOfBounds {
                axis: right,
                rank: N,
            });
        }
        let mut dims = self.dims;
        dims.swap(left, right);
        Ok(Self { dims })
    }

    /// Reorder axes according to a complete permutation.
    /// Returns an error for duplicate, missing or out-of-range axes. O(rank).
    ///
    /// # Examples
    ///
    /// ```
    /// use kernix_core::shape::{Kahen, Kotei};
    /// let shape = Kotei::<3>::new([2,1,3])?;
    /// assert_eq!(shape.permute([2,0,1])?.dims(),&[3,2,1]);
    /// # Ok::<(), kernix_core::shape::ShapeError>(())
    /// ```
    pub fn permute(&self, axes: [usize; N]) -> Result<Self, ShapeError> {
        let mut seen = [false; N];
        let mut dims = [0usize; N];

        for (dst, &src) in axes.iter().enumerate() {
            if src >= N {
                return Err(ShapeError::AxisPositionOutOfBounds { axis: src, rank: N });
            }

            if seen[src] {
                return Err(ShapeError::DuplicateAxis { axis: src });
            }

            seen[src] = true;
            dims[dst] = self.dims[src];
        }

        Ok(Self { dims })
    }

    /// Insert a singleton axis at a position in 0..=rank.
    /// Returns an axis error outside that range. Element count is unchanged. O(rank).
    ///
    /// # Examples
    ///
    /// ```
    /// use kernix_core::shape::{Kahen, Kotei};
    /// let shape = Kotei::<3>::new([2,1,3])?;
    /// assert_eq!(shape.insert_axis(0)?.rank(),4);
    /// # Ok::<(), kernix_core::shape::ShapeError>(())
    /// ```
    pub fn insert_axis(&self, axis: usize) -> Result<Kahen, ShapeError> {
        self.to_kahen().insert_axis(axis)
    }

    /// Remove an axis, returning a dynamic-rank shape and revalidating numel.
    ///
    /// # Examples
    ///
    /// ```
    /// use kernix_core::shape::{Kahen, Kotei};
    /// let shape = Kotei::<3>::new([2,1,3])?;
    /// assert_eq!(shape.remove_axis(1)?.dims(),&[2,3]);
    /// # Ok::<(), kernix_core::shape::ShapeError>(())
    /// ```
    pub fn remove_axis(&self, axis: usize) -> Result<Kahen, ShapeError> {
        self.to_kahen().remove_axis(axis)
    }

    /// Remove all singleton axes, returning a dynamic-rank shape.
    ///
    /// # Examples
    ///
    /// ```
    /// use kernix_core::shape::{Kahen, Kotei};
    /// let shape = Kotei::<3>::new([2,1,3])?;
    /// assert_eq!(shape.squeeze().dims(),&[2,3]);
    /// # Ok::<(), kernix_core::shape::ShapeError>(())
    /// ```
    pub fn squeeze(&self) -> Kahen {
        self.to_kahen().squeeze()
    }

    /// Insert a singleton axis; alias of [`Self::insert_axis`].
    ///
    /// # Examples
    ///
    /// ```
    /// use kernix_core::shape::{Kahen, Kotei};
    /// let shape = Kotei::<3>::new([2,1,3])?;
    /// assert_eq!(shape.unsqueeze(3)?.rank(),4);
    /// # Ok::<(), kernix_core::shape::ShapeError>(())
    /// ```
    pub fn unsqueeze(&self, axis: usize) -> Result<Kahen, ShapeError> {
        self.insert_axis(axis)
    }

    /// Remove a singleton axis, returning an error for an invalid axis or a
    /// non-singleton dimension. Element count is unchanged. O(rank).
    ///
    /// # Examples
    ///
    /// ```
    /// use kernix_core::shape::{Kahen, Kotei};
    /// let shape = Kotei::<3>::new([2,1,3])?;
    /// assert_eq!(shape.squeeze_axis(1)?.dims(),&[2,3]);
    /// # Ok::<(), kernix_core::shape::ShapeError>(())
    /// ```
    pub fn squeeze_axis(&self, axis: usize) -> Result<Kahen, ShapeError> {
        self.to_kahen().squeeze_axis(axis)
    }
}
