
#[derive(Default)]
pub(crate) struct MemoryChunkPool {
    used: EmbeddedList<MemoryChunk, MemoryChunkNative>,
    free_count: usize,
    free: EmbeddedList<MemoryChunk, MemoryChunkNative>,
}

impl MemoryChunkPool {

    pub fn new() -> Self {
        Default::default()
    }

    /// # Safety
    ///
    /// `num_bytes` must be between `1..=MemoryChunk::MAX_BYTES`.
    pub unsafe fn allocate(&mut self, num_bytes: usize) -> Result<NonNull<u8>, AllocError> {

        debug_assert!((1..=MemoryChunk::MAX_BYTES_PER_CHUNK).contains(&num_bytes));

        let num_slices = num_bytes.div_ceil(MemoryChunk::SLICE_BYTES) as u8;

        let mut chunk = self.find_chunk(num_slices)?;

        // SAFETY: If we received a chunk, then find_chunk found a chunk with enough space,
        // thus it has enough space to allocate.
        let block = unsafe { chunk.allocate(num_slices) };
        let block = block.expect("chunk has enough space to allocate");

        Ok(block)
    }

    fn find_chunk(&mut self, num_slices: u8) -> Result<MemoryChunk, AllocError> {

        let chunk = self.used.find_most_empty(num_slices);
        if let Some(chunk) = chunk {
            return Ok(chunk)
        }

        let chunk = self.take_free_chunk().map_or_else(MemoryChunk::new, Ok)?;

        self.used.push_first(chunk);

        Ok(chunk)
    }

    fn take_free_chunk(&mut self) -> Option<MemoryChunk> {

        let mut free_chunk = self.free.pop_first()?;
        self.free_count -= 1;

        // Ensure it's reset properly
        free_chunk.reset();

        Some(free_chunk)
    }
}

impl EmbeddedList<MemoryChunk, MemoryChunkNative> {

    fn find_most_empty(&self, num_slices: u8) -> Option<MemoryChunk> {

        self.iter()
            .filter(|chunk|
                // Must be a chunk with enough space
                chunk.num_free_slices() >= num_slices as usize
            )
            .filter(|chunk|
                // Must be a chunk with a large enough contiguous block of memory
                chunk.find_free_contiguous_slices(num_slices).is_some()
            )
            .max_by_key(|chunk|
                // Find the emptiest chunk with enough space
                chunk.num_free_slices()
            )
    }
}

use crate::embedded_list::EmbeddedList;
use crate::memory_chunk::MemoryChunk;
use crate::memory_chunk::native::MemoryChunkNative;
use core::alloc::AllocError;
use core::ptr::NonNull;
