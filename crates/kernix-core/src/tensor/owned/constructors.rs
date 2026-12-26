//! Constructors.
use super::*;

impl<T, S: LayoutShape> Tensor<T, S, CpuBuffer<T>> {
    /// Element count must exactly match the logical size. No copy when
    /// adopting a Vec; strides come from the requested canonical order.
    pub fn from_vec(values: Vec<T>, shape: S, order: Order) -> Result<Self, TensorError> {
        let expected = shape.numel();
        if values.len() != expected {
            return Err(TensorError::ElementCountMismatch {
                expected,
                actual: values.len(),
            });
        }
        let layout = Layout::contiguous(shape, order)?;
        let storage = Storage::<T, CpuBuffer<T>>::try_from_vec(values)?;
        Self::from_host_storage(storage, layout)
    }

    /// Adopt a boxed slice with matching element count and canonical strides.
    /// Reject invalid layout, zero-sized element types and address extent overflow.
    pub fn from_box(values: Box<[T]>, shape: S, order: Order) -> Result<Self, TensorError> {
        Self::from_vec(values.into_vec(), shape, order)
    }

    /// Construct from physical values in the requested order and alignment.
    /// Length must equal numel; alignment must be a power of two at least `align_of::<T>()`.
    /// Reallocation may be required; invalid extent, layout or allocation returns an error.
    pub fn from_vec_aligned(
        values: Vec<T>,
        shape: S,
        order: Order,
        alignment: usize,
    ) -> Result<Self, TensorError> {
        let expected = shape.numel();
        if values.len() != expected {
            return Err(TensorError::ElementCountMismatch {
                expected,
                actual: values.len(),
            });
        }
        let layout = Layout::contiguous(shape, order)?;
        let storage = Storage::<T, CpuBuffer<T>>::try_from_vec_aligned(values, alignment)?;
        Self::from_host_storage(storage, layout)
    }

    /// Build in physical order; initializer receives *logical* N-D indices.
    pub fn from_fn<F>(
        shape: S,
        order: Order,
        alignment: usize,
        mut init: F,
    ) -> Result<Self, TensorError>
    where
        F: FnMut(&[usize]) -> T,
    {
        let layout = Layout::contiguous(shape, order)?;
        let mut coords: SmallVec<[usize; 6]> = core::iter::repeat_n(0, layout.rank()).collect();
        let storage =
            Storage::<T, CpuBuffer<T>>::try_from_fn(layout.numel(), alignment, |linear| {
                unravel(linear, layout.shape().dims(), order, coords.as_mut_slice());
                init(coords.as_slice())
            })?;
        Self::from_host_storage(storage, layout)
    }

    /// Allocate and initialize elements using a fallible callback. On the first error,
    /// return its physical index and clean up the initialized prefix. No partial tensor escapes.
    pub fn try_from_fn<E, F>(
        shape: S,
        order: Order,
        alignment: usize,
        mut init: F,
    ) -> Result<Self, TensorBuildError<E>>
    where
        F: FnMut(&[usize]) -> Result<T, E>,
    {
        let layout = Layout::contiguous(shape, order).map_err(TensorError::from)?;
        let mut coords: SmallVec<[usize; 6]> = core::iter::repeat_n(0, layout.rank()).collect();
        let storage = Storage::<T, CpuBuffer<T>>::try_from_fn_fallible(
            layout.numel(),
            alignment,
            |linear| {
                unravel(linear, layout.shape().dims(), order, coords.as_mut_slice());
                init(coords.as_slice())
            },
        )?;
        Self::from_host_storage(storage, layout).map_err(TensorBuildError::from)
    }

    /// Allocate a canonical tensor initialized by cloning one value.
    /// Returns layout, alignment, extent or allocation errors; takes O(numel).
    pub fn filled(shape: S, order: Order, alignment: usize, value: T) -> Result<Self, TensorError>
    where
        T: Clone,
    {
        let layout = Layout::contiguous(shape, order)?;
        let storage = Storage::<T, CpuBuffer<T>>::try_filled(layout.numel(), alignment, value)?;
        Self::from_host_storage(storage, layout)
    }

    /// Allocate a canonical tensor initialized with T::default().
    /// Returns layout, alignment, extent or allocation errors; takes O(numel).
    pub fn defaulted(shape: S, order: Order, alignment: usize) -> Result<Self, TensorError>
    where
        T: Default,
    {
        let layout = Layout::contiguous(shape, order)?;
        let storage = Storage::<T, CpuBuffer<T>>::try_default(layout.numel(), alignment)?;
        Self::from_host_storage(storage, layout)
    }

    /// Moves physical backing contents. This is NOT logical-order flattening
    /// for sliced/transposed tensors. Use `to_owned_contiguous` for that.
    pub fn into_storage_vec(self) -> Vec<T> {
        self.storage.into_vec()
    }
}
