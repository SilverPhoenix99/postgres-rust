
static CHUNK_LAYOUT: Layout = Layout::new::<MemoryChunkNative>();
const _: () = assert!(CHUNK_LAYOUT.size() == MemoryChunk::SLICE_BYTES * (MemoryChunk::MAX_SLICES_PER_CHUNK + 1));
const _: () = assert!(CHUNK_LAYOUT.align() == MemoryChunk::SLICE_BYTES * (MemoryChunk::MAX_SLICES_PER_CHUNK + 1));

#[repr(C, align(65536))]
pub(in crate::memory_chunk) struct MemoryChunkNative {
    pub header: MemoryChunkHeader,
    pub slices: [[MaybeUninit<u8>; MemoryChunk::SLICE_BYTES]; MemoryChunk::MAX_SLICES_PER_CHUNK]
}

impl MemoryChunkNative {

    /// # Safety
    ///
    /// The returned pointer is strongly typed, allocated, and initialized.
    pub fn new() -> Result<NonNull<MemoryChunkNative>, AllocError> {

        let chunk = Global.allocate(CHUNK_LAYOUT)?.cast::<MemoryChunkNative>();

        // SAFETY: Passed null check.
        unsafe {
            let header = addr_of_mut!((*chunk.as_ptr()).header);
            MemoryChunkHeader::init_ptr(header);
            Ok(chunk)
        }
    }
}

use crate::memory_chunk::MemoryChunk;
use crate::memory_chunk::MemoryChunkHeader;
use alloc::alloc::Global;
use core::alloc::AllocError;
use core::alloc::Allocator;
use core::alloc::Layout;
use core::mem::MaybeUninit;
use core::ptr::NonNull;
use core::ptr::addr_of_mut;
