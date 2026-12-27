
#[repr(transparent)]
#[derive(Copy, Clone, PartialEq, Eq)]
pub(crate) struct MemoryChunk(NonNull<MemoryChunkNative>);

impl MemoryChunk {

    pub(crate) const SLICE_BYTES: usize = KiB;
    pub(crate) const SLICES_PER_CHUNK: usize = 63;
    pub(crate) const MAX_BYTES: usize = Self::SLICES_PER_CHUNK * Self::SLICE_BYTES;

    pub fn new() -> Result<MemoryChunk, AllocError> {
        let chunk = MemoryChunkNative::new()?;
        Ok(MemoryChunk(chunk))
    }

    pub fn reset(&mut self) {
        self.header_mut().reset()
    }

    pub fn num_free_slices(&self) -> usize {
        self.header().num_free_slices()
    }

    pub fn find_free_contiguous_slices(&self, num_slices: u8) -> Option<RangeInclusive<u8>> {
        self.header().find_free_contiguous_slices(num_slices)
    }

    /// # Safety
    ///
    /// This function does not return the size limit.
    /// The caller is responsible for not going past the end of the memory block.
    pub unsafe fn allocate(&mut self, slices: u8) -> Option<NonNull<u8>> {

        debug_assert!((1..=MemoryChunk::SLICES_PER_CHUNK as u8).contains(&slices));

        let header = self.header_mut();

        let slice_range = header.allocate(slices)?;

        // SAFETY: The pointer is from inside the MemoryChunk.
        let start_ptr = unsafe {
            addr_of_mut!((*self.0.as_ptr()).slices)
                .cast::<MaybeUninit<u8>>()
                .add(*slice_range.start() as usize * Self::SLICE_BYTES)
        };

        let len = slice_range.count() * Self::SLICE_BYTES;

        // SAFETY: The length won't get past MemoryChunk's memory.
        let subslice: &mut [MaybeUninit<u8>] = unsafe { from_raw_parts_mut(start_ptr, len) };

        let block: NonNull<u8> = NonNull::from(subslice).cast::<u8>();

        Some(block)
    }

    fn header(&self) -> &MemoryChunkHeader {
        unsafe { &*addr_of!((*self.0.as_ptr()).header) }
    }

    fn header_mut(&mut self) -> &mut MemoryChunkHeader {
        unsafe { &mut *addr_of_mut!((*self.0.as_ptr()).header) }
    }
}

impl HasEmbeddedListNode<MemoryChunk, MemoryChunkNative> for MemoryChunk {

    fn list_node(&self) -> &EmbeddedListNode<MemoryChunk, MemoryChunkNative> {
        self.header().list_node()
    }

    fn list_node_mut(&mut self) -> &mut EmbeddedListNode<MemoryChunk, MemoryChunkNative> {
        self.header_mut().list_node_mut()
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
use crate::memory_chunk::MemoryChunkHeader;
use crate::memory_chunk::MemoryChunkNative;
use core::alloc::AllocError;
use core::mem::MaybeUninit;
use core::ops::RangeInclusive;
use core::ptr::NonNull;
use core::ptr::addr_of;
use core::ptr::addr_of_mut;
use core::slice::from_raw_parts_mut;
