
#[repr(transparent)]
#[derive(Copy, Clone)]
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

    pub fn iter(&self) -> Iter {
        Iter::new(*self)
    }

    pub fn allocate(&mut self, slices: u8) -> Option<NonNull<u8>> {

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

    fn previous(&self) -> Option<MemoryChunk> {
        self.chunk().header.previous
    }

    pub fn set_previous(&mut self, value: Option<MemoryChunk>) -> &mut Self {
        self.chunk_mut().header.previous = value;
        self
    }

    pub fn next(&self) -> Option<MemoryChunk> {
        self.chunk().header.next
    }

    pub fn set_next(&mut self, value: Option<MemoryChunk>) -> &mut Self {
        self.chunk_mut().header.next = value;
        self
    }

    fn chunk(&self) -> &MemoryChunkNative {
        unsafe { self.0.as_ref() }
    }

    fn chunk_mut(&mut self) -> &mut MemoryChunkNative {
        unsafe { self.0.as_mut() }
    }
}

pub(in crate::memory_chunk) struct Iter {
    next: Option<MemoryChunk>
}

impl Iter {
    fn new(next: MemoryChunk) -> Self {
        Iter {
            next: Some(next)
        }
    }
}

impl Iterator for Iter {
    type Item = MemoryChunk;

    fn next(&mut self) -> Option<Self::Item> {
        let chunk = self.next.take()?;
        self.next = chunk.next();
        Some(chunk)
    }
}

impl DoubleEndedIterator for Iter {
    fn next_back(&mut self) -> Option<Self::Item> {
        let chunk = self.next.take()?;
        self.next = chunk.previous();
        Some(chunk)
    }
}

use crate::KiB;
use crate::memory_chunk::MemoryChunkNative;
use core::alloc::AllocError;
use core::ptr::NonNull;
