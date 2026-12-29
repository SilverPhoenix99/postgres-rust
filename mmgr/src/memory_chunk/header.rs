
#[repr(C, align(1024))]
pub(in crate::memory_chunk) struct MemoryChunkHeader {
    list_node: EmbeddedListNode<MemoryChunk>,
    slice_heads: [SliceHead; MemoryChunk::MAX_SLICES_PER_CHUNK],
}

const _: () = assert!(size_of::<MemoryChunkHeader>() == MemoryChunk::SLICE_BYTES);

impl MemoryChunkHeader {

    /// # Safety
    /// `ptr` must be valid, but not necessarily initialized.
    pub unsafe fn init_ptr(ptr: NonNull<Self>) {
        unsafe {
            Self::list_node_ptr(ptr).write(Default::default());

            let slice_heads = addr_of_mut!((*ptr.as_ptr()).slice_heads);
            slice_heads.write([Default::default(); _]);
        }
    }

    // Avoid `Default` and `new()`, otherwise it might place 1 KiB on the stack,
    // due to the alignment,
    // even though the header itself looks like a small struct.
    pub fn reset(&mut self) {
        self.slice_heads = [Default::default(); _];
    }

    pub fn num_free_slices(&self) -> usize {
        self.slice_heads
            .iter()
            .copied()
            .filter(SliceHead::is_free)
            .count()
    }

    pub fn allocate(&mut self, slices: u8) -> Option<RangeInclusive<u8>> {

        let range = self.find_free_contiguous_slices(slices)?;
        let slice_head = range.start;

        for i in range {
            self.slice_heads[i as usize].set(slice_head);
        }

        Some(range)
    }

    pub fn find_free_contiguous_slices(&self, slices: u8) -> Option<RangeInclusive<u8>> {

        debug_assert! {
            (1..=MemoryChunk::MAX_SLICES_PER_CHUNK).contains(&(slices as usize))
        }

        let slices = slices as usize;
        let mut n: usize = 0;

        for (slice_end, slice) in self.slice_heads.iter().enumerate() {

            if slice.is_allocated() {
                n = 0;
                continue
            }

            if n + MemoryChunk::MAX_SLICES_PER_CHUNK - slice_end < slices {
                break
            }

            n += 1;
            if n == slices {
                let slice_end = slice_end as u8;
                let slice_start = slice_end + 1 - slices as u8;
                return Some((slice_start..=slice_end).into())
            }
        }

        None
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
use crate::memory_chunk::MemoryChunk;
use crate::memory_chunk::SliceHead;
use core::ptr::NonNull;
use core::ptr::addr_of_mut;
use core::range::RangeInclusive;
