
#[repr(transparent)]
#[derive(Default, Copy, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(in crate::memory_chunk) struct SliceHead(u8);

impl SliceHead {

    pub fn is_allocated(&self) -> bool {
        !self.is_free()
    }

    pub fn is_free(&self) -> bool {
        self.0 == 0u8
    }

    pub fn set(&mut self, value: u8) -> &mut Self {
        debug_assert!(value <= MemoryChunk::SLICES_PER_CHUNK as u8);
        self.0 = value;
        self
    }
}

use crate::memory_chunk::MemoryChunk;
