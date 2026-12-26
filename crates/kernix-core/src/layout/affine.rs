use core::mem::size_of;
use smallvec::SmallVec;

use super::geometry::{self, Overlap, StorageSpan};
use super::{LayoutError, LayoutShape, Order};
use crate::shape::{Kahen, ShapeError};

/// Validated affine mapping from N-dimensional indices to *element* indices
/// relative to a storage allocation's beginning.
///
/// This type contains neither a pointer nor a device. Binding it to storage
/// additionally requires byte extent, allocation provenance, dtype/alignment,
/// and backend-specific checks. All fields are private.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Layout<S: LayoutShape = Kahen> {
    shape: S,
    strides: S::Strides,
    origin: usize,
    span: Option<StorageSpan>,
}

impl<S: LayoutShape> Layout<S> {
    /// Canonical C- or F-ordered strides. May fail even when `shape` is valid,
    /// because strides are stored in `isize` (including for an empty tensor).
    pub fn contiguous(shape: S, order: Order) -> Result<Self, LayoutError> {
        let mut strides = shape.zeroed_strides();
        geometry::contiguous_strides(shape.dims(), strides.as_mut(), order)?;
        Self::from_parts(shape, strides, 0)
    }

    /// Build from a shape-specific owned stride representation.
    pub fn from_parts(shape: S, strides: S::Strides, origin: usize) -> Result<Self, LayoutError> {
        let span = geometry::checked_span(shape.dims(), strides.as_ref(), origin)?;
        Ok(Self {
            shape,
            strides,
            origin,
            span,
        })
    }

    /// Build from an arbitrary borrowed stride slice.
    pub fn from_strides(
        shape: S,
        strides: impl AsRef<[isize]>,
        origin: usize,
    ) -> Result<Self, LayoutError> {
        let src = strides.as_ref();
        if src.len() != shape.rank() {
            return Err(LayoutError::StrideRankMismatch {
                expected: shape.rank(),
                actual: src.len(),
            });
        }
        let mut owned = shape.zeroed_strides();
        owned.as_mut().copy_from_slice(src);
        Self::from_parts(shape, owned, origin)
    }

    /// Borrow the validated shape without copying dimensions. O(1).
    pub fn shape(&self) -> &S {
        &self.shape
    }
    /// Borrow signed element strides in axis order. Zero denotes broadcasting. O(1).
    pub fn strides(&self) -> &[isize] {
        self.strides.as_ref()
    }
    /// Return the physical element offset of logical index [0, ...]. O(1).
    pub fn origin(&self) -> usize {
        self.origin
    }
    /// Return the number of axes. Scalars have rank zero. O(1).
    pub fn rank(&self) -> usize {
        self.shape.rank()
    }
    /// Return the logical element count. Scalars contain one element; any zero
    /// dimension makes the count zero. Shape validation prevents product overflow.
    pub fn numel(&self) -> usize {
        self.shape.numel()
    }
    /// Return whether there are no logical elements. A scalar is not empty.
    pub fn is_empty(&self) -> bool {
        self.shape.is_zero_sized()
    }
    /// All storage element indices potentially addressed; `None` if empty.
    pub fn span(&self) -> Option<StorageSpan> {
        self.span
    }
    /// Return the lowest reachable storage index, or None for an empty layout.
    pub fn min_offset(&self) -> Option<usize> {
        self.span.map(|s| s.start)
    }
    /// Return the highest reachable storage index, or None for an empty layout.
    pub fn max_offset(&self) -> Option<usize> {
        self.span.map(|s| s.end - 1)
    }
    /// Required allocation length in elements; the span may begin above zero.
    pub fn required_storage_len(&self) -> usize {
        self.span.map_or(0, |span| span.end)
    }

    /// Test whether any stride is negative, including strides on singleton axes.
    pub fn has_negative_strides(&self) -> bool {
        self.strides().iter().any(|&s| s < 0)
    }
    /// Test whether any stride is zero, including strides on singleton axes.
    pub fn has_zero_strides(&self) -> bool {
        self.strides().contains(&0)
    }
    /// Test whether an axis of length greater than one has stride +1 or -1.
    pub fn has_unit_stride(&self) -> bool {
        self.shape
            .dims()
            .iter()
            .zip(self.strides())
            .any(|(&dim, &s)| dim > 1 && s.unsigned_abs() == 1)
    }
    /// Test row-major contiguity, ignoring singleton strides; empty layouts are contiguous.
    pub fn is_c_contiguous(&self) -> bool {
        geometry::is_contiguous(self.shape.dims(), self.strides(), Order::C)
    }
    /// Test column-major contiguity, ignoring singleton strides; empty layouts are contiguous.
    pub fn is_f_contiguous(&self) -> bool {
        geometry::is_contiguous(self.shape.dims(), self.strides(), Order::F)
    }
    /// Test contiguity in either C or F order.
    pub fn is_contiguous(&self) -> bool {
        self.is_c_contiguous() || self.is_f_contiguous()
    }
    /// Conservatively classify whether different logical indices may share storage.
    /// Unknown does not authorize independently mutable references.
    pub fn overlap(&self) -> Overlap {
        geometry::overlap(self.shape.dims(), self.strides(), self.span, self.numel())
    }
    /// Dense means distinct logical elements cover precisely one hole-free
    /// storage interval. `Unknown` overlap never counts as dense.
    pub fn is_dense(&self) -> bool {
        self.is_empty()
            || (self.overlap() == Overlap::NonOverlapping
                && self.span.is_some_and(|s| s.len() == self.numel()))
    }

    /// Compute an element offset; checks rank, indices and arithmetic.
    pub fn offset_of(&self, indices: &[usize]) -> Result<usize, LayoutError> {
        if indices.len() != self.rank() {
            return Err(LayoutError::IndexRankMismatch {
                expected: self.rank(),
                actual: indices.len(),
            });
        }
        let mut position = i128::try_from(self.origin).map_err(|_| LayoutError::AddressOverflow)?;
        for (axis, ((&index, &dim), &stride)) in indices
            .iter()
            .zip(self.shape.dims())
            .zip(self.strides())
            .enumerate()
        {
            if index >= dim {
                return Err(LayoutError::IndexOutOfBounds { axis, index, dim });
            }
            let index = i128::try_from(index).map_err(|_| LayoutError::AddressOverflow)?;
            let delta = index
                .checked_mul(stride as i128)
                .ok_or(LayoutError::AddressOverflow)?;
            position = position
                .checked_add(delta)
                .ok_or(LayoutError::AddressOverflow)?;
        }
        usize::try_from(position).map_err(|_| LayoutError::AddressOverflow)
    }

    /// Element-count bound only; dtype/device constraints are separate.
    pub fn validate_storage_len(&self, available: usize) -> Result<(), LayoutError> {
        let required = self.required_storage_len();
        if available < required {
            return Err(LayoutError::StorageTooSmall {
                required,
                available,
            });
        }
        Ok(())
    }

    /// Minimal CPU-side byte-length checks. Must still be paired with actual
    /// allocation provenance and alignment checks at storage binding.
    pub fn validate_cpu_storage<T>(&self, available: usize) -> Result<(), LayoutError> {
        let bytes_per_element = size_of::<T>();
        if bytes_per_element == 0 {
            return Err(LayoutError::ZeroSizedElementType);
        }
        self.validate_storage_len(available)?;
        let byte_len = available
            .checked_mul(bytes_per_element)
            .ok_or(LayoutError::StorageByteExtentOverflow)?;
        if byte_len > isize::MAX as usize {
            return Err(LayoutError::StorageByteExtentOverflow);
        }
        Ok(())
    }
}

mod transform;
