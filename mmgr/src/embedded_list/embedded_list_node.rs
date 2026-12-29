#[repr(C)]
pub(crate) struct EmbeddedListNode<T> {
    previous: Cell<Option<NonNull<T>>>,
    next: Cell<Option<NonNull<T>>>,
    _pin: PhantomPinned,
}

impl<T> EmbeddedListNode<T> {

    pub const fn new() -> Self {
        Self {
            previous: Cell::new(None),
            next: Cell::new(None),
            _pin: PhantomPinned,
        }
    }

    pub fn previous(&self) -> Option<NonNull<T>> {
        self.previous.get()
    }

    pub fn set_previous(&self, value: Option<NonNull<T>>) -> &Self {
        self.previous.set(value);
        self
    }

    pub fn next(&self) -> Option<NonNull<T>> {
        self.next.get()
    }

    pub fn set_next(&self, value: Option<NonNull<T>>) -> &Self {
        self.next.set(value);
        self
    }
}

impl<T> Default for EmbeddedListNode<T> {
    fn default() -> Self {
        Self::new()
    }
}

use core::cell::Cell;
use core::marker::PhantomPinned;
use core::ptr::NonNull;
