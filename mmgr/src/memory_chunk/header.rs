
#[repr(C)]
pub(in crate::memory_chunk) struct MemoryChunkHeader {
    pub previous: Option<MemoryChunk>,
    pub next: Option<MemoryChunk>,
    pub slice_heads: [SliceHead; MemoryChunk::SLICES_PER_CHUNK],
    _padding: [u8; 945] // Force 1kb
}

const _: () = assert!(size_of::<MemoryChunkHeader>() == MemoryChunk::SLICE_BYTES);

impl Default for MemoryChunkHeader {
    fn default() -> Self {
        MemoryChunkHeader {
            previous: Default::default(),
            next: Default::default(),
            slice_heads: [Default::default(); MemoryChunk::SLICES_PER_CHUNK],
            _padding: [Default::default(); 945],
        }
    }
}

impl MemoryChunkHeader {

    pub fn reset(&mut self) {
        self.previous = Default::default();
        self.next = Default::default();
        self.slice_heads = [Default::default(); MemoryChunk::SLICES_PER_CHUNK];
    }

    pub fn num_free(&self) -> usize {
        self.slice_heads
            .iter()
            .copied()
            .filter(SliceHead::is_free)
            .count()
    }

    pub fn allocate(&mut self, slices: usize) -> Option<RangeInclusive<usize>> {

        let range = self.find_free_contiguous_slices(slices)?;
        let slice_head = *range.start();

        for i in range.clone() {
            self.slice_heads[i].set(slice_head as u8);
        }

        Some(range)
    }

    fn find_free_contiguous_slices(&self, slices: usize) -> Option<RangeInclusive<usize>> {

        let mut n = 0;
        let range = 0..=(MemoryChunk::SLICES_PER_CHUNK - slices);

        for slice_end in range {

            let slice = self.slice_heads[slice_end];
            if slice.is_allocated() {
                n = 0;
                continue;
            }

            n += 1;
            if n == slices {
                let slice_start = slice_end + 1 - slices;
                return Some(slice_start..=slice_end);
            }
        }

        None
    }
}

use crate::memory_chunk::MemoryChunk;
use crate::memory_chunk::SliceHead;
use core::ops::RangeInclusive;
