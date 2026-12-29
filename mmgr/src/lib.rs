#![no_std]

extern crate alloc;

mod embedded_list;
mod memory_chunk;

#[allow(non_upper_case_globals)]
const KiB: usize = 1024;
