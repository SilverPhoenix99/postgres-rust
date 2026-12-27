
#[repr(transparent)]
#[derive(Copy, Clone, PartialEq, Eq)]
pub(crate) struct MemoryChunk(NonNull<MemoryChunkNative>);

impl MemoryChunk {

    pub(crate) const SLICE_BYTES: usize = KiB;
    pub(crate) const SLICES_PER_CHUNK: usize = 63;
    pub(crate) const MAX_BYTES: usize = (Self::SLICES_PER_CHUNK - 1) * Self::SLICE_BYTES;

    pub fn new() -> Result<MemoryChunk, AllocError> {
        let chunk = MemoryChunkNative::new()?;
        Ok(MemoryChunk(chunk))
    }

    pub fn reset(&mut self) {
        self.chunk_mut().header.reset()
    }

    pub fn num_free(&self) -> usize {
        self.chunk().header.num_free()
    }

    /// # Safety
    ///
    /// This function does not return the size limit.
    /// The caller is responsible for not going past the end of the memory block.
    pub unsafe fn allocate(&mut self, slices: u8) -> Option<NonNull<u8>> {

        debug_assert!((1..=MemoryChunk::SLICES_PER_CHUNK as u8).contains(&slices));

        let chunk = self.chunk_mut();

        let slice_range = chunk.header.allocate(slices as usize)?;
        let slice_start = *slice_range.start();

        // SAFETY: The pointer is from inside the MemoryChunk.
        let slice = &mut chunk.slices[slice_start];

        // SAFETY: The pointer was fetched directly from inside the MemoryChunk.
        let block = unsafe { NonNull::new_unchecked(slice as *mut u8) };

        Some(block)
    }

    fn chunk(&self) -> &MemoryChunkNative {
        unsafe { self.0.as_ref() }
    }

    fn chunk_mut(&mut self) -> &mut MemoryChunkNative {
        unsafe { self.0.as_mut() }
    }
}

impl HasEmbeddedListNode<MemoryChunk, MemoryChunkNative> for MemoryChunk {

    fn list_node(&self) -> &EmbeddedListNode<MemoryChunk, MemoryChunkNative> {
        self.chunk().header.list_node()
    }

    fn list_node_mut(&mut self) -> &mut EmbeddedListNode<MemoryChunk, MemoryChunkNative> {
        self.chunk_mut().header.list_node_mut()
    }
}

impl From<NonNull<MemoryChunkNative>> for MemoryChunk {
    fn from(value: NonNull<MemoryChunkNative>) -> Self {
        Self(value)
    }
}

impl From<MemoryChunk> for NonNull<MemoryChunkNative> {
    fn from(value: MemoryChunk) -> Self {
        value.0
    }
}

use crate::KiB;
use crate::embedded_list::EmbeddedListNode;
use crate::embedded_list::HasEmbeddedListNode;
use crate::memory_chunk::MemoryChunkNative;
use core::alloc::AllocError;
use core::ptr::NonNull;
