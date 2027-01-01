
#[repr(C, align(65536))]
pub(in crate::memory_chunk) struct MemoryChunk {
    header: MemoryChunkHeader,
    slices: [[MaybeUninit<u8>; Self::SLICE_BYTES]; Self::MAX_SLICES_PER_CHUNK]
}

impl MemoryChunk {

    pub const LAYOUT: Layout = Layout::new::<MemoryChunk>();

    const _LAYOUT_SIZE: () = assert! {
        Self::LAYOUT.size() == Self::SLICE_BYTES * (Self::MAX_SLICES_PER_CHUNK + 1)
    };

    const _LAYOUT_ALIGN: () = assert! {
        Self::LAYOUT.align() == Self::SLICE_BYTES * (Self::MAX_SLICES_PER_CHUNK + 1)
    };

    pub const SLICE_BYTES: usize = KiB;
    pub const MAX_SLICES_PER_CHUNK: usize = 63;
    pub const MAX_BYTES_PER_CHUNK: usize = Self::MAX_SLICES_PER_CHUNK * Self::SLICE_BYTES;

    pub fn new() -> Result<NonNull<MemoryChunk>, AllocError> {

        let chunk = Global.allocate(Self::LAYOUT)?.cast::<MemoryChunk>();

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

    pub unsafe fn state(ptr: NonNull<Self>) -> CollectionState {
        unsafe {
            Self::header(ptr).as_ref().state()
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
    /// If allocated, the allocation size will be `num_slices * 1KiB` bytes.
    ///
    /// # Safety
    /// `ptr` must be valid, aligned, and initialized.
    ///
    /// `num_slices` must be between `1..=63`.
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

            // Narrow block to the allocated slices so callers cannot access `header` or sibling slices.
            // `Self::new()` exposed the 64 KiB provenance so `free()` can recover the header via masking.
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

    /// # Safety
    /// * `block` must be the base pointer of a block returned by `MemoryChunk::allocate()`
    ///   from a currently live `MemoryChunk`.
    /// * The allocation starting at `block` must not have been freed already, and no part of
    ///   it may be accessed after this call.
    /// * The caller must have exclusive access to the owning `MemoryChunk`'s header (no live
    ///   references to `MemoryChunk`, `MemoryChunkHeader`, or its `EmbeddedListNode`, and no
    ///   concurrent operations on the same chunk).
    #[must_use]
    pub unsafe fn free(block: NonNull<MaybeUninit<u8>>) -> NonNull<MemoryChunk> {

        let block_addr = block.addr().get();

        // Ensures `block_addr` is aligned to 1 KiB.
        debug_assert! { block_addr & (Self::SLICE_BYTES - 1) == 0 }

        // Guarantees that `chunk_addr` is not farther than `MAX_BYTES_PER_CHUNK` from `block_addr`.
        // Because it turns off bits, it also guarantees that `chunk_addr <= block_addr`.
        let chunk_addr = block_addr & !(Self::LAYOUT.align() - 1);
        debug_assert! { chunk_addr != 0 }

        // Guarantee that `block_addr` is not at the chunk header.
        debug_assert! { chunk_addr + Self::SLICE_BYTES <= block_addr }

        // Safe to do due to guarantees above.
        let block_offset = block_addr - chunk_addr;

        // `block_offset` is aligned to 1 KiB, so the division returns a whole number.
        let slice = (block_offset / Self::SLICE_BYTES) as u8;

        // "slice" 0 is the header. This means the offset will start at "slice" 1.
        // -1 is to account for the header.
        let slice = slice - 1;

        let chunk = with_exposed_provenance_mut::<MemoryChunk>(chunk_addr);
        let chunk = unsafe { NonNull::new_unchecked(chunk) };

        let header = unsafe { Self::header(chunk).as_mut() };

        header.free(slice);

        chunk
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::embedded_list::EmbeddedList;

    struct ChunkGuard(NonNull<MemoryChunk>);

    impl Drop for ChunkGuard {
        fn drop(&mut self) {
            unsafe {
                Global.deallocate(self.0.cast(), MemoryChunk::LAYOUT)
            }
        }
    }

    #[test]
    fn test_chunk_allocation() {
        unsafe {

            let chunk = ChunkGuard(MemoryChunk::new().expect("alloc chunk"));

            assert_eq!(chunk.0.addr().get() % MemoryChunk::LAYOUT.align(), 0, "chunk must be 64 KiB aligned");

            assert_eq!(
                MemoryChunk::num_free_slices(chunk.0),
                MemoryChunk::MAX_SLICES_PER_CHUNK as u8,
                "a newly created chunk must have all slices free"
            );
        }
    }

    /// Test that interleaved allocations don't interfere with each other.
    #[test]
    fn test_interleaved_allocations() {
        unsafe {

            let chunk = ChunkGuard(MemoryChunk::new().expect("alloc chunk"));

            let num_slices_a: u8 = 5;
            let num_slices_b: u8 = 2;

            let mut a = MemoryChunk::allocate(chunk.0, num_slices_a).unwrap();

            {
                assert_eq!(
                    a.addr().get() % MemoryChunk::SLICE_BYTES,
                    0,
                    "allocated slices must be 1 KiB aligned"
                );

                assert_eq!(
                    a.addr().get(),
                    chunk.0.addr().get() + MemoryChunk::SLICE_BYTES,
                    "first chunk is always allocated exactly 1KiB past the chunk's header"
                );

                assert_eq!(a.len(), num_slices_a as usize * MemoryChunk::SLICE_BYTES);

                assert_eq!(
                    MemoryChunk::num_free_slices(chunk.0),
                    MemoryChunk::MAX_SLICES_PER_CHUNK as u8 - num_slices_a
                );

                write_and_verify(a, 0xAA);
            }

            // Second allocation must not invalidate `a`'s provenance/borrow tag
            let b = MemoryChunk::allocate(chunk.0, num_slices_b).unwrap();

            {
                assert_eq!(
                    b.addr().get() % MemoryChunk::SLICE_BYTES,
                    0,
                    "allocated slices must be 1 KiB aligned"
                );

                assert_eq!(b.len(), num_slices_b as usize * MemoryChunk::SLICE_BYTES);

                assert_eq!(
                    MemoryChunk::num_free_slices(chunk.0),
                    MemoryChunk::MAX_SLICES_PER_CHUNK as u8 - num_slices_a - num_slices_b
                );

                write_and_verify(b, 0xBB);
            }

            assert_eq!(
                b.addr().get(),
                a.addr().get() + a.len()
            );

            {
                // Re-access `a`, both read and write, after `b` was allocated

                assert_eq!(a.as_ref()[0].assume_init(), 0xAA);

                a.as_mut()[0] = MaybeUninit::new(0xCC);

                assert_eq!(b.as_ref()[0].assume_init(), 0xBB);
            }

            let masked_addr = b.cast::<u8>().addr().get() & !(MemoryChunk::LAYOUT.align() - 1);
            assert_eq!(masked_addr, chunk.0.addr().get(), "masked address must match chunk's address");

            // `with_exposed_provenance_mut` recovers the header without invalidating `a` or `b`
            {
                let recovered = with_exposed_provenance_mut::<MemoryChunk>(masked_addr);
                let recovered = NonNull::new(recovered).unwrap();

                assert_eq!(
                    MemoryChunk::num_free_slices(recovered),
                    MemoryChunk::MAX_SLICES_PER_CHUNK as u8 - num_slices_a - num_slices_b
                );

                write_and_verify(a, 0xDD);
            }
        }
    }

    #[test]
    fn test_free_in_order() {
        unsafe {

            let chunk = ChunkGuard(MemoryChunk::new().expect("alloc chunk"));

            let num_slices_a: u8 = 7;
            let num_slices_b: u8 = 9;

            let a = MemoryChunk::allocate(chunk.0, num_slices_a).unwrap();
            let b = MemoryChunk::allocate(chunk.0, num_slices_b).unwrap();

            free_and_verify(a, chunk.0, MemoryChunk::MAX_SLICES_PER_CHUNK as u8 - num_slices_b);
            free_and_verify(b, chunk.0, MemoryChunk::MAX_SLICES_PER_CHUNK as u8);
        }
    }

    #[test]
    fn test_free_in_reverse_order() {
        unsafe {

            let chunk = ChunkGuard(MemoryChunk::new().expect("alloc chunk"));

            let num_slices_a: u8 = 4;
            let num_slices_b: u8 = 5;

            let a = MemoryChunk::allocate(chunk.0, num_slices_a).unwrap();
            let b = MemoryChunk::allocate(chunk.0, num_slices_b).unwrap();

            write_and_verify(a, 0x11);

            free_and_verify(b, chunk.0, MemoryChunk::MAX_SLICES_PER_CHUNK as u8 - num_slices_a);

            write_and_verify(a, 0x22);

            free_and_verify(a, chunk.0, MemoryChunk::MAX_SLICES_PER_CHUNK as u8);
        }
    }

    #[test]
    fn test_fully_allocated_chunk() {
        unsafe {

            let chunk = ChunkGuard(MemoryChunk::new().expect("alloc chunk"));

            let mut all = MemoryChunk::allocate(chunk.0, MemoryChunk::MAX_SLICES_PER_CHUNK as u8)
                .expect("whole chunk");

            assert_eq!(all.len(), MemoryChunk::MAX_BYTES_PER_CHUNK);

            assert_eq!(MemoryChunk::num_free_slices(chunk.0), 0);
            assert!(MemoryChunk::allocate(chunk.0, 1).is_none(), "chunk is fully allocated");

            let slice = all.as_mut();

            // Boundary checks
            slice[0] = MaybeUninit::new(0x11);
            slice[slice.len() - 1] = MaybeUninit::new(0x22);

            free_and_verify(all, chunk.0, MemoryChunk::MAX_SLICES_PER_CHUNK as u8);
        }
    }

    #[test]
    fn test_end_boundary() {
        unsafe {

            let chunk = ChunkGuard(MemoryChunk::new().expect("alloc chunk"));

            let num_slices_a: u8 = MemoryChunk::MAX_SLICES_PER_CHUNK as u8 - 1;
            let num_slices_b: u8 = 1;

            let a = MemoryChunk::allocate(chunk.0, num_slices_a).unwrap();
            let b = MemoryChunk::allocate(chunk.0, num_slices_b).unwrap();

            write_and_verify(b, 0xBB);
            free_and_verify(b, chunk.0, num_slices_b);

            free_and_verify(a, chunk.0, MemoryChunk::MAX_SLICES_PER_CHUNK as u8);
        }
    }

    #[test]
    fn test_reuse_chunk_holes() {
        unsafe {

            let chunk = ChunkGuard(MemoryChunk::new().expect("alloc chunk"));

            let num_slices_a: u8 = 2;
            let num_slices_b: u8 = 3;
            let num_slices_c: u8 = 1;
            let num_slices_d: u8 = MemoryChunk::MAX_SLICES_PER_CHUNK as u8 - num_slices_a - num_slices_b - num_slices_c;

            let a = MemoryChunk::allocate(chunk.0, num_slices_a).unwrap();
            let b = MemoryChunk::allocate(chunk.0, num_slices_b).unwrap();
            let c = MemoryChunk::allocate(chunk.0, num_slices_c).unwrap();
            let _ = MemoryChunk::allocate(chunk.0, num_slices_d).unwrap();

            write_and_verify(a, 0xA1);
            write_and_verify(c, 0xC1);

            let _ = MemoryChunk::free(b.cast());

            assert!(MemoryChunk::allocate(chunk.0, num_slices_b + 1).is_none());
            assert_eq!(MemoryChunk::num_free_slices(chunk.0), num_slices_b);

            let b2 = MemoryChunk::allocate(chunk.0, num_slices_b).unwrap();

            assert_eq!(b2.addr(), b.addr());

            write_and_verify(b2, 0xBB);

            verify(a, 0xA1);
            verify(c, 0xC1);

            write_and_verify(a, 0xA2);
            write_and_verify(c, 0xC2);
        }
    }

    #[test]
    fn test_fragmentation() {
        unsafe {

            let chunk = ChunkGuard(MemoryChunk::new().expect("alloc chunk"));

            let num_slices_a: u8 = 2;
            let num_slices_b: u8 = 3;
            let num_slices_c: u8 = 2;
            let num_slices_d: u8 = MemoryChunk::MAX_SLICES_PER_CHUNK as u8 - num_slices_a - num_slices_b - num_slices_c;

            let a = MemoryChunk::allocate(chunk.0, num_slices_a).unwrap();
            let _ = MemoryChunk::allocate(chunk.0, num_slices_b).unwrap();
            let c = MemoryChunk::allocate(chunk.0, num_slices_c).unwrap();
            let _ = MemoryChunk::allocate(chunk.0, num_slices_d).unwrap();

            let _ = MemoryChunk::free(a.cast());
            let _ = MemoryChunk::free(c.cast());

            assert!(MemoryChunk::allocate(chunk.0, num_slices_a + 1).is_none());
        }
    }

    #[test]
    fn test_embedded_list_access_doesnt_invalidate_chunk() {
        unsafe {

            let chunk = ChunkGuard(MemoryChunk::new().expect("alloc chunk"));

            let mut list = EmbeddedList::<MemoryChunk>::default();
            list.push_first(chunk.0);

            let num_slices_a: u8 = 1;
            let num_slices_b: u8 = 1;

            let a = MemoryChunk::allocate(chunk.0, num_slices_a).unwrap();
            let b = MemoryChunk::allocate(chunk.0, num_slices_b).unwrap();

            free_and_verify(a, chunk.0, MemoryChunk::MAX_SLICES_PER_CHUNK as u8 - num_slices_b);

            let same_chunk = list.pop_first().unwrap();
            assert_eq!(same_chunk, chunk.0);

            write_and_verify(b, 0xBB);
        }
    }

    unsafe fn write_and_verify(mut block: NonNull<[MaybeUninit<u8>]>, expected: u8) {
        unsafe {

            let slice = block.as_mut();

            slice.fill(MaybeUninit::new(expected));

            verify(block, expected);
        }
    }

    unsafe fn verify(block: NonNull<[MaybeUninit<u8>]>, expected: u8) {
        unsafe {

            let slice = block.as_ref();

            for byte in slice.iter() {
                assert_eq!(byte.assume_init(), expected);
            }
        }
    }

    unsafe fn free_and_verify(block: NonNull<[MaybeUninit<u8>]>, chunk: NonNull<MemoryChunk>, expected_free_slices: u8) {
        unsafe {

            let recovered = MemoryChunk::free(block.cast::<MaybeUninit<u8>>());

            // `free()` recovers block's chunk.
            assert_eq!(recovered, chunk);

            assert_eq!(
                MemoryChunk::num_free_slices(chunk),
                expected_free_slices
            );
        }
    }
}

use crate::KiB;
use crate::embedded_list::EmbeddedListNode;
use crate::embedded_list::HasEmbeddedListNode;
use crate::memory_chunk::CollectionState;
use crate::memory_chunk::MemoryChunkHeader;
use alloc::alloc::Global;
use core::alloc::AllocError;
use core::alloc::Allocator;
use core::alloc::Layout;
use core::mem::MaybeUninit;
use core::ptr::NonNull;
use core::ptr::addr_of_mut;
use core::ptr::with_exposed_provenance_mut;
use core::slice::from_raw_parts_mut;
