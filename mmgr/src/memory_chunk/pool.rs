#[derive(Default)]
pub(crate) struct MemoryChunkPool {
    partial: EmbeddedList<MemoryChunk>,
    free_count: usize,
    free: EmbeddedList<MemoryChunk>,
}

impl MemoryChunkPool {

    const MAX_CACHED_FREE_CHUNKS: usize = 4;

    pub fn new() -> Self {
        Default::default()
    }

    /// # Safety
    /// `num_bytes` must be between `1Byte..=63KiB`.
    ///
    /// The returned block of memory will be a multiple of 1KiB, equal or greater than `num_bytes`.
    pub unsafe fn allocate(&mut self, num_bytes: usize) -> Result<NonNull<[MaybeUninit<u8>]>, AllocError> {
        unsafe {

            debug_assert! {
                (1..=MemoryChunk::MAX_BYTES_PER_CHUNK).contains(&num_bytes)
            }

            let num_slices = num_bytes.div_ceil(MemoryChunk::SLICE_BYTES) as u8;
            debug_assert! {
                (1..=MemoryChunk::MAX_SLICES_PER_CHUNK).contains(&(num_slices as usize))
            }

            let existing = self.allocate_first_fit(num_slices);
            if let Some(block) = existing {
                return Ok(block)
            }

            let chunk = self.take_free_chunk()
                .map_or_else(MemoryChunk::new, Ok)?;

            // SAFETY: The chunk is empty, so there's enough space to allocate.
            let block = MemoryChunk::allocate(chunk, num_slices)
                .expect("chunk has enough space to allocate");

            self.partial.push_first(chunk);

            Ok(block)
        }
    }

    unsafe fn allocate_first_fit(&mut self, num_slices: u8) -> Option<NonNull<[MaybeUninit<u8>]>> {
        unsafe {
            self.partial.iter()
                .find_map(|chunk|
                    // SAFETY: Returning `Some(_)` proves `chunk` has enough space
                    MemoryChunk::allocate(chunk, num_slices)
                )
        }
    }

    unsafe fn take_free_chunk(&mut self) -> Option<NonNull<MemoryChunk>> {
        unsafe {

            let free_chunk = self.free.pop_first()?;
            self.free_count -= 1;

            debug_assert_eq!(MemoryChunk::state(free_chunk), CollectionState::Free);

            Some(free_chunk)
        }
    }

    /// # Safety
    /// * `block` must be the base pointer of a block returned by this (`self`) instance's `allocate()`
    ///   from a currently live `MemoryChunk`.
    /// * The allocation starting at `block` must not have been freed already, and no part of
    ///   it may be accessed after this call.
    pub unsafe fn free(&mut self, block: NonNull<MaybeUninit<u8>>) {
        unsafe {

            let chunk = MemoryChunk::free(block);

            if MemoryChunk::state(chunk) != CollectionState::Free {
                // It's still partially allocated, so no need to move it.
                return
            }

            // Remove from partial list, and add it to free list.

            self.partial.remove(chunk);

            // Pushed as the 1st chunk, so it stays warm and ready to be reused.
            self.free.push_first(chunk);

            if self.free_count < Self::MAX_CACHED_FREE_CHUNKS {
                // Cache isn't full yet, so count can increment.
                self.free_count += 1;
                return
            }

            // Cache is already full.
            // Remove the oldest free chunk to keep the cache size constant.
            let old_free_chunk = self.free.pop_last().unwrap();
            Global.deallocate(old_free_chunk.cast(), MemoryChunk::LAYOUT)
        }
    }
}

impl Drop for MemoryChunkPool {
    fn drop(&mut self) {
        unsafe {

            while let Some(chunk) = self.free.pop_first() {
                debug_assert_eq!(MemoryChunk::state(chunk), CollectionState::Free);
                Global.deallocate(chunk.cast(), MemoryChunk::LAYOUT)
            }

            debug_assert!(self.partial.is_empty());

            // Defensive drain to prevent memory leaks.
            while let Some(chunk) = self.partial.pop_first() {
                Global.deallocate(chunk.cast(), MemoryChunk::LAYOUT)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec::Vec;
    use test_case::test_matrix;

    #[test]
    fn test_initial_state() {

        let pool = MemoryChunkPool::new();

        assert!(pool.partial.is_empty());
        assert_eq!(pool.free_count, 0);
        assert!(pool.free.is_empty());
    }

    #[test_matrix(1 => (crate::KiB, 1); "allocate 1 byte")]
    #[test_matrix(crate::KiB => (crate::KiB, 1); "allocate 1 KiB")]
    #[test_matrix(crate::KiB + 1 => (2 * crate::KiB, 2); "allocate 1 byte past 1 KiB")]
    #[test_matrix(MemoryChunk::MAX_BYTES_PER_CHUNK =>
        (
            MemoryChunk::MAX_SLICES_PER_CHUNK * crate::KiB,
            MemoryChunk::MAX_SLICES_PER_CHUNK as u8
        );
        "allocate max bytes"
    )]
    fn test_allocate(num_bytes: usize) -> (usize, u8) {
        unsafe {
            let mut pool = MemoryChunkPool::new();

            let block = pool.allocate(num_bytes).unwrap();
            let block_len = block.len();

            let chunk = pool.partial.first().unwrap();

            let num_allocated = MemoryChunk::MAX_SLICES_PER_CHUNK as u8 - MemoryChunk::num_free_slices(chunk);

            // Memory must be freed, or it'll trigger the debug_assert during Drop.
            // This is why asserting `!pool.partial.is_empty()` is not needed.
            pool.free(block.cast());

            (block_len, num_allocated)
        }
    }

    #[test]
    fn test_first_fit() {
        unsafe {
            let mut pool = MemoryChunkPool::new();

            // chunk #1 (21 is 1/3 of 63)
            let a1 = pool.allocate(21 * crate::KiB).unwrap();
            let b1 = pool.allocate(21 * crate::KiB).unwrap();
            let c1 = pool.allocate(21 * crate::KiB).unwrap();
            let chunk1 = pool.partial.first().unwrap();

            assert_eq!(MemoryChunk::state(chunk1), CollectionState::Full);

            // chunk #2 (newer chunks are put at the beginning of the list)
            let a2 = pool.allocate(60 * crate::KiB).unwrap();
            let chunk2 = pool.partial.first().unwrap();

            assert_ne!(chunk1, chunk2);

            assert_eq!(MemoryChunk::state(chunk2), CollectionState::Partial);

            pool.free(b1.cast());
            assert_eq!(MemoryChunk::state(chunk1), CollectionState::Partial);

            let b2 = pool.allocate(21 * crate::KiB).unwrap();
            assert_eq!(MemoryChunk::state(chunk1), CollectionState::Full);

            pool.free(a2.cast());

            pool.free(c1.cast());
            pool.free(b2.cast());
            pool.free(a1.cast());
        }
    }

    #[test]
    fn test_freeing_a_chunk() {
        unsafe {
            let mut pool = MemoryChunkPool::new();

            let a = pool.allocate(crate::KiB).unwrap();
            let b = pool.allocate(crate::KiB).unwrap();

            let chunk = pool.partial.first().unwrap();
            assert_eq!(MemoryChunk::state(chunk), CollectionState::Partial);

            pool.free(a.cast());

            assert_eq!(MemoryChunk::state(chunk), CollectionState::Partial);
            assert!(pool.free.is_empty());

            pool.free(b.cast());

            assert_eq!(MemoryChunk::state(chunk), CollectionState::Free);
            assert!(pool.partial.is_empty());
            assert!(!pool.free.is_empty());
            assert_eq!(pool.free_count, 1);
        }
    }

    #[test]
    fn test_free_cache_reuse() {
        unsafe {
            let mut pool = MemoryChunkPool::new();

            let a = pool.allocate(crate::KiB).unwrap();
            let addr = a.addr();

            let chunk = pool.partial.first().unwrap();

            pool.free(a.cast());
            assert!(!pool.free.is_empty());
            assert_eq!(pool.free_count, 1);
            assert!(pool.partial.is_empty());

            assert_eq!(chunk, pool.free.first().unwrap());

            let b = pool.allocate(crate::KiB).unwrap();
            assert_eq!(b.addr(), addr);

            assert!(pool.free.is_empty());
            assert_eq!(pool.free_count, 0);

            assert_eq!(chunk, pool.partial.first().unwrap());

            pool.free(b.cast());
        }
    }

    #[test]
    fn test_max_free_chunk_cache() {
        unsafe {
            let mut pool = MemoryChunkPool::new();

            let blocks: Vec<_> = (0..MemoryChunkPool::MAX_CACHED_FREE_CHUNKS + 2)
                .map(|_|
                    pool.allocate(MemoryChunk::MAX_BYTES_PER_CHUNK).unwrap()
                )
                .collect();

            let chunks: Vec<_> = pool.partial.iter().collect();
            assert_eq!(chunks.len(), blocks.len());

            for block in blocks.iter().take(MemoryChunkPool::MAX_CACHED_FREE_CHUNKS) {
                pool.free(block.cast());
            }

            assert_eq!(pool.free_count, MemoryChunkPool::MAX_CACHED_FREE_CHUNKS);
            assert_eq!(pool.free.iter().count(), MemoryChunkPool::MAX_CACHED_FREE_CHUNKS);
            assert_eq!(pool.partial.iter().count(), blocks.len() - MemoryChunkPool::MAX_CACHED_FREE_CHUNKS);

            for block in blocks.iter().skip(MemoryChunkPool::MAX_CACHED_FREE_CHUNKS) {

                pool.free(block.cast());

                // Max doesn't change
                assert_eq!(pool.free_count, MemoryChunkPool::MAX_CACHED_FREE_CHUNKS);
                assert_eq!(pool.free.iter().count(), MemoryChunkPool::MAX_CACHED_FREE_CHUNKS);
            }

            let free_chunks: Vec<_> = pool.free.iter().collect();
            assert_eq!(free_chunks[..], chunks[0..MemoryChunkPool::MAX_CACHED_FREE_CHUNKS]);
        }
    }

    #[test]
    fn test_reuse_free_chunk_cache() {
        unsafe {
            let mut pool = MemoryChunkPool::new();

            let blocks: Vec<_> = (0..MemoryChunkPool::MAX_CACHED_FREE_CHUNKS)
                .map(|_|
                    pool.allocate(MemoryChunk::MAX_BYTES_PER_CHUNK).unwrap()
                )
                .collect();

            for block in &blocks {
                pool.free(block.cast());
            }

            assert_eq!(pool.free_count, MemoryChunkPool::MAX_CACHED_FREE_CHUNKS);
            assert_eq!(pool.free.iter().count(), MemoryChunkPool::MAX_CACHED_FREE_CHUNKS);
            assert!(pool.partial.is_empty());

            let free_chunks: Vec<_> = pool.free.iter().collect();

            // Reallocate all blocks again
            let blocks: Vec<_> = (0..MemoryChunkPool::MAX_CACHED_FREE_CHUNKS)
                .map(|_|
                    pool.allocate(MemoryChunk::MAX_BYTES_PER_CHUNK).unwrap()
                )
                .collect();

            assert_eq!(pool.free_count, 0);
            assert!(pool.free.is_empty());
            assert_eq!(pool.partial.iter().count(), MemoryChunkPool::MAX_CACHED_FREE_CHUNKS);

            let mut allocated_chunks: Vec<_> = pool.partial.iter().collect();
            allocated_chunks.reverse();

            assert_eq!(allocated_chunks, free_chunks);

            // Deallocate all again, to keep Miri happy.
            for block in blocks {
                pool.free(block.cast());
            }
        }
    }

    /// Test to ensure that `MemoryChunkPool` doesn't create `&MemoryChunk` nor `&mut MemoryChunk`.
    #[test]
    #[cfg(miri)]
    fn test_provenance() {
        unsafe {
            let mut pool = MemoryChunkPool::new();

            let mut a = pool.allocate(crate::KiB).unwrap();
            let mut b = pool.allocate(crate::KiB).unwrap();
            let mut c = pool.allocate(crate::KiB).unwrap();

            let a_bytes = a.as_mut();
            a_bytes[0] = MaybeUninit::new(0x11);
            a_bytes[crate::KiB - 1] = MaybeUninit::new(0x11);

            let b_bytes = b.as_mut();
            b_bytes[0] = MaybeUninit::new(0x21);
            b_bytes[crate::KiB - 1] = MaybeUninit::new(0x21);

            let c_bytes = c.as_mut();
            c_bytes[0] = MaybeUninit::new(0x31);
            c_bytes[crate::KiB - 1] = MaybeUninit::new(0x31);

            let mut d = pool.allocate(crate::KiB).unwrap();

            let d_bytes = d.as_mut();
            d_bytes[0] = MaybeUninit::new(0x41);
            d_bytes[crate::KiB - 1] = MaybeUninit::new(0x41);

            pool.free(b.cast());

            a_bytes[0] = MaybeUninit::new(0x12);
            a_bytes[crate::KiB - 1] = MaybeUninit::new(0x12);

            c_bytes[0] = MaybeUninit::new(0x32);
            c_bytes[crate::KiB - 1] = MaybeUninit::new(0x32);

            d_bytes[0] = MaybeUninit::new(0x42);
            d_bytes[crate::KiB - 1] = MaybeUninit::new(0x42);

            pool.free(c.cast());
            pool.free(a.cast());
            pool.free(d.cast());
        }
    }

    #[test]
    #[should_panic]
    fn test_invalid_0_allocation() {
        unsafe {
            let mut pool = MemoryChunkPool::new();

            let _ = pool.allocate(0);
        }
    }

    #[test]
    #[should_panic]
    fn test_invalid_overflow_allocation() {
        unsafe {
            let mut pool = MemoryChunkPool::new();

            let _ = pool.allocate(MemoryChunk::MAX_BYTES_PER_CHUNK + 1);
        }
    }
}

use crate::embedded_list::EmbeddedList;
use crate::memory_chunk::CollectionState;
use crate::memory_chunk::MemoryChunk;
use alloc::alloc::Global;
use core::alloc::AllocError;
use core::alloc::Allocator;
use core::mem::MaybeUninit;
use core::ptr::NonNull;
