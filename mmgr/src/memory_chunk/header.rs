
#[repr(C)]
pub(in crate::memory_chunk) struct MemoryChunkHeader {
    list_node: EmbeddedListNode<MemoryChunk, MemoryChunkNative>,
    slice_heads: [SliceHead; MemoryChunk::MAX_SLICES_PER_CHUNK],
    _padding: MaybeUninit<[u8; 945]> // Force 1kb
}

const _: () = assert!(size_of::<MemoryChunkHeader>() == MemoryChunk::SLICE_BYTES);

impl HasEmbeddedListNode<MemoryChunk, MemoryChunkNative> for MemoryChunkHeader {

    fn list_node(&self) -> &EmbeddedListNode<MemoryChunk, MemoryChunkNative> {
        &self.list_node
    }

    fn list_node_mut(&mut self) -> &mut EmbeddedListNode<MemoryChunk, MemoryChunkNative> {
        &mut self.list_node
    }
}

impl MemoryChunkHeader {

    /// # Safety
    /// `ptr` must be valid for writes and properly aligned.
    pub unsafe fn init_ptr(ptr: *mut Self) {
        unsafe {
            addr_of_mut!((*ptr).list_node).write(Default::default());
            addr_of_mut!((*ptr).slice_heads).write([Default::default(); MemoryChunk::MAX_SLICES_PER_CHUNK]);
        }
    }

    pub fn reset(&mut self) {
        self.list_node = Default::default();
        self.slice_heads = [Default::default(); MemoryChunk::MAX_SLICES_PER_CHUNK];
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

use crate::embedded_list::EmbeddedListNode;
use crate::embedded_list::HasEmbeddedListNode;
use crate::memory_chunk::MemoryChunk;
use crate::memory_chunk::MemoryChunkNative;
use crate::memory_chunk::SliceHead;
use core::mem::MaybeUninit;
use core::ptr::addr_of_mut;
use core::range::RangeInclusive;
