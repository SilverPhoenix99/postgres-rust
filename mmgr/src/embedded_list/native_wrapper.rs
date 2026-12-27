
pub(crate) trait NativeWrapper<Native>: Copy + Clone + PartialEq + From<NonNull<Native>> + Into<NonNull<Native>> {}

impl<T, Native> NativeWrapper<Native> for T
where
    T: Copy + Clone + PartialEq + From<NonNull<Native>> + Into<NonNull<Native>>
{}

use core::ptr::NonNull;
