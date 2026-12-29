
/// # Safety
/// `ptr` and return value must be valid, aligned, and initialized.
pub(crate) unsafe trait HasEmbeddedListNode<R> {

    /// # Safety
    /// `ptr` and return value must be valid, aligned, and initialized.
    unsafe fn list_node_ptr(ptr: NonNull<Self>) -> NonNull<EmbeddedListNode<R>>;
}

use crate::embedded_list::EmbeddedListNode;
use core::ptr::NonNull;
