pg_basics::reexport! { pub(crate)
    pool
}

pg_basics::reexport! {
    allocation_bitmap,
    chunk,
    header,
    slice_head,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CollectionState {
    Free,
    Partial,
    Full,
}
