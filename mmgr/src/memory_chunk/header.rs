
#[repr(C, align(1024))]
pub(in crate::memory_chunk) struct MemoryChunkHeader {
    list_node: EmbeddedListNode<MemoryChunk>,
    allocated: AllocationBitmap,
    slice_heads: [SliceHead; MemoryChunk::MAX_SLICES_PER_CHUNK],
}

const _: () = assert!(size_of::<MemoryChunkHeader>() == MemoryChunk::SLICE_BYTES);

impl MemoryChunkHeader {

    /// # Safety
    /// `ptr` must be valid, but not necessarily initialized.
    pub unsafe fn init_ptr(ptr: NonNull<Self>) {
        unsafe {
            Self::list_node_ptr(ptr).write(Default::default());

            let allocated = addr_of_mut!((*ptr.as_ptr()).allocated);
            allocated.write(Default::default());

            let slice_heads = addr_of_mut!((*ptr.as_ptr()).slice_heads);
            slice_heads.write([Default::default(); _]);
        }
    }

    // Avoid `Default` and `new()`, otherwise it might place 1 KiB on the stack,
    // due to the alignment,
    // even though the header itself looks like a small struct.
    pub fn reset(&mut self) {
        self.allocated = Default::default();
        self.slice_heads = [Default::default(); _];
    }

    pub fn num_free_slices(&self) -> u8 {
        self.allocated.num_free_slices()
    }

    pub fn allocate(&mut self, slices: u8) -> Option<RangeInclusive<u8>> {

        let range = self.find_free_contiguous_slices(slices)?;
        let slice_head = range.start;

        for i in range {
            self.slice_heads[i as usize].set(slice_head);
        }

        self.allocated.allocate(range);

        Some(range)
    }

    pub fn find_free_contiguous_slices(&self, num_slices: u8) -> Option<RangeInclusive<u8>> {
        self.allocated.find_free_contiguous_slices(num_slices)
    }
}

unsafe impl HasEmbeddedListNode<MemoryChunk> for MemoryChunkHeader {

    unsafe fn list_node_ptr(ptr: NonNull<Self>) -> NonNull<EmbeddedListNode<MemoryChunk>> {
        unsafe {
            let list_node = addr_of_mut!((*ptr.as_ptr()).list_node);
            NonNull::new_unchecked(list_node)
        }
    }
}

#[repr(transparent)]
#[derive(Copy, Clone)]
struct AllocationBitmap(u64);

impl AllocationBitmap {

    // There's only 63 slices, so there's 1 bit left, and it's used as a sentinel.
    // It's marked as `1` as a fake "allocation", which is the header "slice" itself.
    const SENTINEL: u64 = 1u64 << MemoryChunk::MAX_SLICES_PER_CHUNK;

    fn num_free_slices(self) -> u8 {
        self.0.count_zeros() as u8
    }

    fn find_free_contiguous_slices(self, num_slices: u8) -> Option<RangeInclusive<u8>> {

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

    fn allocate(&mut self, slice_range: RangeInclusive<u8>) {

        let mask = range_mask(slice_range);

        debug_assert! {
            self.0 & mask == 0,
            "slices already allocated"
        }

        self.0 |= mask;
    }

    fn free(&mut self, slice_range: RangeInclusive<u8>) {

        let mask = range_mask(slice_range);

        debug_assert! {
            self.0 & mask == mask,
            "slices already free"
        }

        self.0 &= !mask;
    }
}

impl Default for AllocationBitmap {
    fn default() -> Self {
        Self(Self::SENTINEL)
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

use crate::embedded_list::EmbeddedListNode;
use crate::embedded_list::HasEmbeddedListNode;
use crate::memory_chunk::MemoryChunk;
use crate::memory_chunk::SliceHead;
use core::ptr::NonNull;
use core::ptr::addr_of_mut;
use core::range::RangeInclusive;
