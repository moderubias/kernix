//! Storage.
use super::*;

impl<T> Storage<T, CpuBuffer<T>> {
    /// Adopt initialized Vec elements without copies; reject zero-sized element types
    /// and CPU byte extents exceeding isize::MAX.
    pub fn try_from_vec(values: Vec<T>) -> Result<Self, StorageError> {
        CpuBuffer::try_from_vec(values).map(Self::from_buffer)
    }
    /// Adopt a boxed slice without copies, checking element type and CPU byte extent.
    pub fn try_from_box(values: Box<[T]>) -> Result<Self, StorageError> {
        CpuBuffer::try_from_box(values).map(Self::from_buffer)
    }
    /// Adopt physical values, moving into an aligned allocation when needed.
    /// Reject invalid alignment/extent or allocation failure; runs in O(len) when moving.
    pub fn try_from_vec_aligned(values: Vec<T>, alignment: usize) -> Result<Self, StorageError> {
        CpuBuffer::try_from_vec_aligned(values, alignment).map(Self::from_buffer)
    }
    /// Allocate and initialize elements using a fallible callback. On the first error,
    /// return its physical index and clean up the initialized prefix. No partial tensor escapes.
    pub fn try_from_fn<F>(len: usize, alignment: usize, init: F) -> Result<Self, StorageError>
    where
        F: FnMut(usize) -> T,
    {
        CpuBuffer::try_from_fn(len, alignment, init).map(Self::from_buffer)
    }
    /// Allocate aligned storage with a fallible per-slot initializer.
    /// Return the first error and drop the initialized prefix exactly once, including on panic.
    pub fn try_from_fn_fallible<E, F>(
        len: usize,
        alignment: usize,
        init: F,
    ) -> Result<Self, StorageBuildError<E>>
    where
        F: FnMut(usize) -> Result<T, E>,
    {
        CpuBuffer::try_from_fn_fallible(len, alignment, init).map(Self::from_buffer)
    }
    /// Allocate aligned storage initialized by cloning a value.
    /// Reject invalid alignment, zero-sized types, extent overflow or allocation failure.
    pub fn try_filled(len: usize, alignment: usize, value: T) -> Result<Self, StorageError>
    where
        T: Clone,
    {
        CpuBuffer::try_filled(len, alignment, value).map(Self::from_buffer)
    }
    /// Allocate aligned storage initialized with T::default().
    /// Reject invalid alignment, zero-sized types, extent overflow or allocation failure.
    pub fn try_default(len: usize, alignment: usize) -> Result<Self, StorageError>
    where
        T: Default,
    {
        CpuBuffer::try_default(len, alignment).map(Self::from_buffer)
    }
    /// Consume storage into physical-order Vec elements. Vec-backed storage is moved
    /// without copying; explicitly aligned storage moves elements into a new Vec allocation.
    pub fn into_vec(self) -> Vec<T> {
        self.into_buffer().into_vec()
    }
    /// Return the allocation alignment guarantee in bytes. For empty allocations,
    /// this records the requirement rather than guaranteeing an over-aligned pointer.
    pub fn alignment(&self) -> usize {
        self.buffer().alignment()
    }
    /// Test live pointer alignment; reject zero/non-power-of-two alignments.
    /// Empty storage satisfies every valid alignment without making a pointer guarantee.
    pub fn is_aligned_to(&self, alignment: usize) -> bool {
        self.buffer().is_aligned_to(alignment)
    }
}

impl<T> TryFrom<Vec<T>> for Storage<T, CpuBuffer<T>> {
    type Error = StorageError;
    fn try_from(values: Vec<T>) -> Result<Self, Self::Error> {
        Self::try_from_vec(values)
    }
}

impl<T> TryFrom<Box<[T]>> for Storage<T, CpuBuffer<T>> {
    type Error = StorageError;
    fn try_from(values: Box<[T]>) -> Result<Self, Self::Error> {
        Self::try_from_box(values)
    }
}
