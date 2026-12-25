
static CHUNK_LAYOUT: Layout = Layout::new::<MemoryChunkNative>();
const _: () = assert!(CHUNK_LAYOUT.size() == MemoryChunk::SLICE_BYTES * (MemoryChunk::SLICES_PER_CHUNK + 1));
const _: () = assert!(CHUNK_LAYOUT.align() == MemoryChunk::SLICE_BYTES * (MemoryChunk::SLICES_PER_CHUNK + 1));

#[repr(C, align(65536))]
pub(in crate::memory_chunk) struct MemoryChunkNative {
    pub header: MemoryChunkHeader,
    pub slices: [[u8; MemoryChunk::SLICE_BYTES]; MemoryChunk::SLICES_PER_CHUNK]
}

impl Default for MemoryChunkNative {
    fn default() -> Self {
        MemoryChunkNative {
            header: Default::default(),
            slices: [[Default::default(); MemoryChunk::SLICE_BYTES]; MemoryChunk::SLICES_PER_CHUNK],
        }
    }
}

impl MemoryChunkNative {
    pub fn new() -> Result<NonNull<MemoryChunkNative>, AllocError> {
        unsafe {

            let chunk =  alloc(CHUNK_LAYOUT) as *mut MemoryChunkNative;
            if chunk.is_null() {
                return Err(AllocError)
            }

            // SAFETY: Passed null check.
            chunk.write(Default::default());

            // SAFETY: Passed null check.
            let chunk = NonNull::new_unchecked(chunk);
            Ok(chunk)
        }
    }
}

use crate::memory_chunk::MemoryChunk;
use crate::memory_chunk::MemoryChunkHeader;
use alloc::alloc::alloc;
use core::alloc::AllocError;
use core::alloc::Layout;
use core::ptr::NonNull;
