use crate::core::{buffer::Buffer, slot::Slot};

pub(crate) struct ArrayBuf<const N: usize, S> {
    inner: [S; N],
}

#[cfg(any(feature = "pool", loom, echeneis))]
impl<const N: usize, S: Default> ArrayBuf<N, S> {
    pub(crate) fn new() -> Self {
        Self {
            inner: core::array::from_fn(|_| S::default()),
        }
    }
}

impl<const N: usize, S: Slot> ArrayBuf<N, S> {
    /// Const version of `new` for slots.
    #[cfg(not(any(loom, echeneis)))]
    pub(crate) const fn new_slots() -> Self {
        Self {
            inner: [S::CONST_NEW; N],
        }
    }

    #[cfg(any(loom, echeneis))]
    pub(crate) fn new_slots() -> Self {
        Self::new()
    }
}

impl<const N: usize, S> Buffer for ArrayBuf<N, S> {
    type Slot = S;

    fn capacity(&self) -> usize {
        N
    }

    fn inner(&self) -> &[Self::Slot] {
        &self.inner
    }
}
