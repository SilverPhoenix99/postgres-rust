
#[repr(C, align(65536))]
pub(in crate::memory_chunk) struct MemoryChunk {
    header: MemoryChunkHeader,
    slices: [[MaybeUninit<u8>; Self::SLICE_BYTES]; Self::MAX_SLICES_PER_CHUNK]
}

const LAYOUT: Layout = Layout::new::<MemoryChunk>();
const _: () = assert!(LAYOUT.size() == MemoryChunk::SLICE_BYTES * (MemoryChunk::MAX_SLICES_PER_CHUNK + 1));
const _: () = assert!(LAYOUT.align() == MemoryChunk::SLICE_BYTES * (MemoryChunk::MAX_SLICES_PER_CHUNK + 1));

impl MemoryChunk {

    pub const SLICE_BYTES: usize = KiB;
    pub const MAX_SLICES_PER_CHUNK: usize = 63;
    pub const MAX_BYTES_PER_CHUNK: usize = Self::MAX_SLICES_PER_CHUNK * Self::SLICE_BYTES;

    pub fn new() -> Result<NonNull<MemoryChunk>, AllocError> {

        let chunk = Global.allocate(LAYOUT)?.cast::<MemoryChunk>();

        // Register 64KiB provenance.
        // Allows retrieving this chunk's address when deallocating.
        let _ = chunk.as_ptr().expose_provenance();

        // SAFETY: Passed null check.
        unsafe {
            // SAFETY: The next call initializes the header.
            let header = Self::header(chunk);
            MemoryChunkHeader::init_ptr(header);
        }

        Ok(chunk)
    }

    /// # Safety
    /// If `ptr` is valid, then the return value is valid.
    pub unsafe fn header(ptr: NonNull<Self>) -> NonNull<MemoryChunkHeader> {
        unsafe {
            let header = addr_of_mut!((*ptr.as_ptr()).header);
            NonNull::new_unchecked(header)
        }
    }

    /// # Safety
    /// `ptr` must be valid, aligned, and initialized.
    pub unsafe fn num_free_slices(ptr: NonNull<Self>) -> u8 {
        unsafe {
            Self::header(ptr).as_ref().num_free_slices()
        }
    }

    /// # Return
    /// If allocated, the allocation size will be `slices * 1KiB` bytes.
    ///
    /// # Safety
    /// `ptr` must be valid, aligned, and initialized.
    ///
    /// `slices` must be between `1..=63`.
    #[must_use]
    pub unsafe fn allocate(ptr: NonNull<Self>, num_slices: u8) -> Option<NonNull<[MaybeUninit<u8>]>> {
        unsafe {
            debug_assert! {
                (1..=Self::MAX_SLICES_PER_CHUNK as u8).contains(&num_slices)
            }

            let slice_range = Self::header(ptr).as_mut().allocate(num_slices)?;

            debug_assert! {
                slice_range.start <= slice_range.last
                && (slice_range.last as usize) < Self::MAX_SLICES_PER_CHUNK
            };

            // SAFETY: `header.allocate()` returns the 1KiB aligned location inside MemoryChunk,
            //         then the pointer is advanced by 1KiB alignment inside the MemoryChunk.
            let start_ptr = Self::slices(ptr)
                .add(slice_range.start as usize * Self::SLICE_BYTES);

            // Ranges implement ExactSizeIterator trait, so len() is O(1)
            let len = slice_range.iter().len() * Self::SLICE_BYTES;

            // Narrow provenance to the allocated slices so callers cannot access `header` or sibling slices.
            // `Self::new()` exposed the 64 KiB provenance so `deallocate()` can recover the header via masking.
            let block: &mut [MaybeUninit<u8>] = from_raw_parts_mut(start_ptr.as_ptr(), len);
            let block = NonNull::from(block);

            Some(block)
        }
    }

    unsafe fn slices(ptr: NonNull<Self>) -> NonNull<MaybeUninit<u8>> {
        unsafe {
            let slices = addr_of_mut!((*ptr.as_ptr()).slices).cast();
            NonNull::new_unchecked(slices)
        }
    }
}

unsafe impl HasEmbeddedListNode<MemoryChunk> for MemoryChunk {
    unsafe fn list_node_ptr(ptr: NonNull<Self>) -> NonNull<EmbeddedListNode<MemoryChunk>> {
        unsafe {
            let header = Self::header(ptr);
            MemoryChunkHeader::list_node_ptr(header)
        }
    }
}

use crate::KiB;
use crate::embedded_list::EmbeddedListNode;
use crate::embedded_list::HasEmbeddedListNode;
use crate::memory_chunk::MemoryChunkHeader;
use alloc::alloc::Global;
use core::alloc::AllocError;
use core::alloc::Allocator;
use core::alloc::Layout;
use core::mem::MaybeUninit;
use core::ptr::NonNull;
use core::ptr::addr_of_mut;
use core::slice::from_raw_parts_mut;
