#[repr(transparent)]
#[derive(Copy, Clone)]
pub(in crate::memory_chunk) struct AllocationBitmap(u64);

impl AllocationBitmap {

    // There's only 63 slices, so there's 1 bit left, and it's used as a sentinel.
    // It's marked as `1` as a fake "allocation", which is the header "slice" itself.
    const SENTINEL: u64 = 1u64 << MemoryChunk::MAX_SLICES_PER_CHUNK;

    pub fn state(self) -> CollectionState {

        const MAX_SLICES: u8 = MemoryChunk::MAX_SLICES_PER_CHUNK as u8;

        match self.num_free_slices() {
            0 => CollectionState::Full,
            MAX_SLICES => CollectionState::Free,
            _ => CollectionState::Partial,
        }
    }

    pub fn find_free_contiguous_slices(self, num_slices: u8) -> Option<RangeInclusive<u8>> {

        debug_assert! {
            (1..=MemoryChunk::MAX_SLICES_PER_CHUNK).contains(&(num_slices as usize))
        }

        if self.num_free_slices() < num_slices {
            return None
        }

        let num_slices = num_slices as u32;

        // Invert the bits, so `1` means free slice, and `0` means allocated slice.
        // Bit 63 will always be `0` in this variable.
        let mut free = !self.0;

        // First slice location
        let mut start = 0u8;

        while free != 0 {

            // Skip contiguous allocated block of slices
            let allocated_length = free.trailing_zeros();
            free >>= allocated_length;
            start += allocated_length as u8;

            // Get the number of contiguous free slices
            let free_length = free.trailing_ones();
            if free_length < num_slices {
                // The block doesn't have enough space, so skip it
                free >>= free_length;
                start += free_length as u8;
                continue
            }

            // This contiguous block of free slices has enough space
            let end = start + num_slices as u8 - 1;
            let range = start..=end;
            return Some(range.into())
        }

        None
    }

    pub fn num_free_slices(self) -> u8 {
        self.0.count_zeros() as u8
    }

    pub fn allocate(&mut self, slice_range: RangeInclusive<u8>) {

        let mask = range_mask(slice_range);

        debug_assert! {
            self.0 & mask == 0,
            "slices already allocated"
        }

        self.0 |= mask;
    }

    pub fn free(&mut self, slice_range: RangeInclusive<u8>) {

        let mask = range_mask(slice_range);

        debug_assert! {
            self.0 & mask == mask,
            "slices already free"
        }

        self.0 &= !mask;
    }
}

#[inline]
fn range_mask(slice_range: RangeInclusive<u8>) -> u64 {

    debug_assert! {
        slice_range.start <= slice_range.last
            && (slice_range.last as usize) < MemoryChunk::MAX_SLICES_PER_CHUNK
    };

    // Ranges implement ExactSizeIterator trait, so len() is O(1)
    let len = slice_range.iter().len();

    let mask = (1u64 << len) - 1;
    mask << slice_range.start
}

impl Default for AllocationBitmap {
    fn default() -> Self {
        Self(Self::SENTINEL)
    }
}

use crate::memory_chunk::CollectionState;
use crate::memory_chunk::MemoryChunk;
use core::range::RangeInclusive;
