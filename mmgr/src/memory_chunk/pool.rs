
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

    pub fn allocate(&mut self, num_bytes: usize) -> Result<NonNull<u8>, AllocError> {

        debug_assert!((1..=MemoryChunk::MAX_BYTES).contains(&num_bytes));

        let slices = num_bytes.div_ceil(MemoryChunk::SLICE_BYTES);

        let mut chunk = self.find_chunk(slices)?;

        // SAFETY: If we received a chunk, then find_chunk found a chunk with enough space,
        // thus it has enough space to allocate.
        let block = unsafe { chunk.allocate(slices as u8) };
        let block = block.expect("chunk has enough space to allocate");

        Ok(block)
    }

    fn find_chunk(&mut self, slices: usize) -> Result<MemoryChunk, AllocError> {

        let chunk = self.find_available_used_chunk(slices);
        if let Some(chunk) = chunk {
            return Ok(chunk)
        }

        let chunk = self.take_free_chunk().map_or_else(MemoryChunk::new, Ok)?;

        self.used.push_first(chunk);

        Ok(chunk)
    }

    fn find_available_used_chunk(&mut self, slices: usize) -> Option<MemoryChunk> {

        unsafe { self.used.iter() }
            .filter(|chunk|
                // Must be a chunk with enough space
                chunk.num_free() >= slices
            )
            .max_by_key(|chunk|
                // Find the emptiest chunk
                chunk.num_free()
            )
    }

    fn take_free_chunk(&mut self) -> Option<MemoryChunk> {

        let mut free_chunk = self.free.pop_first()?;
        self.free_count -= 1;

        // Ensure it's reset properly
        free_chunk.reset();

        Some(free_chunk)
    }
}

use crate::embedded_list::EmbeddedList;
use crate::memory_chunk::MemoryChunk;
use crate::memory_chunk::native::MemoryChunkNative;
use core::alloc::AllocError;
use core::ptr::NonNull;
