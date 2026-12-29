#[derive(Default)]
pub(crate) struct MemoryChunkPool {
    used: EmbeddedList<MemoryChunk>,
    free_count: usize,
    free: EmbeddedList<MemoryChunk>,
}

impl MemoryChunkPool {

    pub fn new() -> Self {
        Default::default()
    }

    /// # Safety
    /// `num_bytes` must be between `1Byte..=63KiB`.
    pub unsafe fn allocate(&mut self, num_bytes: usize) -> Result<NonNull<[MaybeUninit<u8>]>, AllocError> {

        debug_assert! {
            (1..=MemoryChunk::MAX_BYTES_PER_CHUNK).contains(&num_bytes)
        }

        let num_slices = num_bytes.div_ceil(MemoryChunk::SLICE_BYTES) as u8;
        debug_assert! {
            (1..=MemoryChunk::MAX_SLICES_PER_CHUNK).contains(&(num_slices as usize))
        }

        let existing = unsafe {
            self.allocate_first_fit(num_slices)
        };
        if let Some(block) = existing {
            return Ok(block)
        }

        let chunk = self.take_free_chunk()
            .map_or_else(MemoryChunk::new, Ok)?;

        // SAFETY: The chunk is empty, so there's enough space to allocate.
        let block = unsafe {
            MemoryChunk::allocate(chunk, num_slices)
                .expect("chunk has enough space to allocate")
        };

        unsafe {
            self.used.push_first(chunk);
        }

        Ok(block)
    }

    unsafe fn allocate_first_fit(&mut self, num_slices: u8) -> Option<NonNull<[MaybeUninit<u8>]>> {
        unsafe {
            self.used.iter()
                .find_map(|chunk| unsafe {
                    // SAFETY: Returning `Some(_)` proves `chunk` has enough space
                    MemoryChunk::allocate(chunk, num_slices)
                })
        }
    }

    fn take_free_chunk(&mut self) -> Option<NonNull<MemoryChunk>> {

        let free_chunk = unsafe { self.free.pop_first()? };
        self.free_count -= 1;

        unsafe {
            // Ensures it's reset properly before returning it
            MemoryChunk::header(free_chunk).as_mut().reset();
        }

        Some(free_chunk)
    }
}

use crate::embedded_list::EmbeddedList;
use crate::memory_chunk::MemoryChunk;
use core::alloc::AllocError;
use core::mem::MaybeUninit;
use core::ptr::NonNull;
