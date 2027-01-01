
#[repr(C, align(1024))]
pub(in crate::memory_chunk) struct MemoryChunkHeader {
    list_node: EmbeddedListNode<MemoryChunk>,
    allocated: AllocationBitmap,
    slice_heads: [SliceHead; MemoryChunk::MAX_SLICES_PER_CHUNK],
}

const _: () = assert!(size_of::<MemoryChunkHeader>() == MemoryChunk::SLICE_BYTES);
const _: () = assert!(align_of::<MemoryChunkHeader>() == crate::KiB);

// Avoid `Default` and `new()`, otherwise it might place 1 KiB on the stack,
// due to the alignment,
// even though the header itself looks like a small struct.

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

    pub fn free(&mut self, slice: u8) {

        let slice = slice as usize;

        debug_assert! { slice < MemoryChunk::MAX_SLICES_PER_CHUNK }

        let slice_head = self.slice_heads[slice];

        debug_assert!(slice_head.is_allocated(), "double-free");

        let start = slice_head.get();
        let mut end = start as usize;
        debug_assert!(end == slice, "`slice` is not the first of the allocated block");

        while end < MemoryChunk::MAX_SLICES_PER_CHUNK && self.slice_heads[end] == slice_head {
            self.slice_heads[end].free();
            end += 1;
        }

        let end = end as u8 - 1;
        let range = start..=end;

        self.allocated.free(range.into());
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

use crate::embedded_list::EmbeddedListNode;
use crate::embedded_list::HasEmbeddedListNode;
use crate::memory_chunk::AllocationBitmap;
use crate::memory_chunk::MemoryChunk;
use crate::memory_chunk::SliceHead;
use core::ptr::NonNull;
use core::ptr::addr_of_mut;
use core::range::RangeInclusive;
