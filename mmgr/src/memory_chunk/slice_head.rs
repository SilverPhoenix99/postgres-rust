
#[repr(transparent)]
#[derive(Copy, Clone, PartialEq, Eq)]
pub(in crate::memory_chunk) struct SliceHead(u8);

impl SliceHead {

    const FREE_MARK: u8 = u8::MAX;

    pub fn is_allocated(&self) -> bool {
        !self.is_free()
    }

    pub fn is_free(&self) -> bool {
        self.0 == Self::FREE_MARK
    }

    pub fn get(&self) -> u8 {

        debug_assert! {
            self.0 != Self::FREE_MARK
        };

        self.0
    }

    pub fn set(&mut self, value: u8) -> &mut Self {

        debug_assert! {
            value < MemoryChunk::MAX_SLICES_PER_CHUNK as u8
        };

        self.0 = value;
        self
    }

    pub fn free(&mut self) {
        self.0 = Self::FREE_MARK;
    }
}

impl Default for SliceHead {
    fn default() -> Self {
        Self(Self::FREE_MARK)
    }
}

use crate::memory_chunk::MemoryChunk;
