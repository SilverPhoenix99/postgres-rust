
const MAX_BYTES_PER_CHUNK: usize = 32 * MemoryChunk::SLICE_BYTES;

#[derive(Default)]
pub(crate) struct MemoryChunkPool {
    used_chunks: Option<MemoryChunk>,
    free_chunks: Option<MemoryChunk>,
}

impl MemoryChunkPool {

    pub fn new() -> Self {
        Default::default()
    }

    pub fn allocate(&mut self, num_bytes: usize) -> Result<NonNull<u8>, AllocError> {

        debug_assert!(num_bytes <= MAX_BYTES_PER_CHUNK);

        let slices = num_bytes / MemoryChunk::SLICE_BYTES;

        let mut chunk = self.find_chunk(slices)?;

        let Some(block) = chunk.allocate(slices as u8) else {
            unreachable!("chunk has enough space to allocate")
        };

        Ok(block)
    }

    fn find_chunk(&mut self, slices: usize) -> Result<MemoryChunk, AllocError> {

        let chunk = self.find_available_used_chunk(slices);
        if let Some(chunk) = chunk {
            return Ok(chunk)
        }

        let chunk = self.take_free_chunk().map_or_else(MemoryChunk::new, Ok)?;

        self.prepend_used_chunk(chunk);

        Ok(chunk)
    }

    fn find_available_used_chunk(&mut self, slices: usize) -> Option<MemoryChunk> {

        self.used_chunks.iter()
            .flat_map(MemoryChunk::iter)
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

        let mut free_chunk = self.free_chunks.take()?;

        // A free chunk is available, so it needs to be removed from free_chunks.

        self.free_chunks = free_chunk.next();
        if let Some(mut head_chunk) = self.free_chunks {
            head_chunk.set_previous(None);
        }

        free_chunk.set_next(None);

        Some(free_chunk)
    }

    fn prepend_used_chunk(&mut self, mut new_chunk: MemoryChunk) {

        if let Some(mut head_chunk) = self.used_chunks {
            head_chunk.set_previous(Some(new_chunk));
        }

        new_chunk.set_previous(None);
        new_chunk.set_next(self.used_chunks);

        self.used_chunks = Some(new_chunk);
    }
}

use crate::memory_chunk::MemoryChunk;
use core::alloc::AllocError;
use core::ptr::NonNull;
