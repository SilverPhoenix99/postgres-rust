pg_basics::reexport! { pub(crate)
    embedded_list_node,
    has_embedded_list_node,
}

#[repr(C)]
pub(crate) struct EmbeddedList<T> {
    /// The `tail` is tracked via `head.previous`, to not waste struct size with an extra redundant pointer.
    ///
    /// In a single element list, `tail` will be `head`, to keep the invariant.
    head: Option<NonNull<T>>
}

const _: () = assert!(size_of::<usize>() == size_of::<Option<NonNull<()>>>());

impl<T> Default for EmbeddedList<T> {
    fn default() -> Self {
        Self {
            head: None
        }
    }
}

impl<T> EmbeddedList<T> {

    pub fn first(&self) -> Option<NonNull<T>> {
        self.head
    }

    pub fn is_empty(&self) -> bool {
        self.head.is_none()
    }
}

impl<T> EmbeddedList<T>
where
    T: HasEmbeddedListNode<T>
{
    /// # Safety
    /// Links from `self` nodes must either be valid pointers, i.e., aligned and initialized, or `None`.
    /// If that's the case, then the return value is a valid node pointer.
    pub unsafe fn last(&self) -> Option<NonNull<T>> {
        unsafe {
            self.list_node(self.first()?).previous()
        }
    }

    /// # Safety
    /// Links from `self` nodes and `new_head` node must either be valid pointers,
    /// i.e., aligned and initialized, or `None`.
    /// If that's the case, then `self` will remain valid.
    ///
    /// `new_head` must be unlinked, otherwise it could cause cycles or corrupt the other list.
    pub unsafe fn push_first(&mut self, new_head: NonNull<T>) -> &mut Self {
        unsafe {
            debug_assert!(
                self.list_node(new_head).previous().is_none()
                &&
                self.list_node(new_head).next().is_none(),
                "node already linked"
            );

            let Some(old_head) = self.first() else {
                self.push_empty(new_head);
                return self
            };

            let tail = self.last();

            self.list_node(new_head)
                .set_previous(tail)
                .set_next(Some(old_head));

            self.list_node(old_head).set_previous(Some(new_head));

            self.head = Some(new_head);
        }

        self
    }

    /// # Safety
    /// Links from `self` nodes must either be valid pointers, i.e., aligned and initialized, or `None`.
    /// If that's the case, then the return value is a valid node pointer.
    pub unsafe fn pop_first(&mut self) -> Option<NonNull<T>> {
        unsafe {
            let head = self.first()?;
            self.remove(head);
            Some(head)
        }
    }

    /// # Safety
    /// Links from `self` nodes and `new_tail` node must either be valid pointers,
    /// i.e., aligned and initialized, or `None`.
    /// If that's the case, then `self` will remain valid.
    ///
    /// `new_tail` must be unlinked, otherwise it could cause cycles or corrupt the other list.
    pub unsafe fn push_last(&mut self, new_tail: NonNull<T>) -> &mut Self {
        unsafe {
            debug_assert!(
                self.list_node(new_tail).previous().is_none()
                &&
                self.list_node(new_tail).next().is_none(),
                "node already linked"
            );

            let Some(old_tail) = self.last() else {
                self.push_empty(new_tail);
                return self
            };

            let head = self.first().expect("if tail exists, head also exists");

            // Update tail
            self.list_node(head).set_previous(Some(new_tail));

            self.list_node(old_tail).set_next(Some(new_tail));

            self.list_node(new_tail)
                .set_previous(Some(old_tail))
                .set_next(None);
        }

        self
    }

    /// # Safety
    /// Links from `self` nodes must either be valid pointers, i.e., aligned and initialized, or `None`.
    /// If that's the case, then the return value is a valid node pointer.
    pub unsafe fn pop_last(&mut self) -> Option<NonNull<T>> {
        unsafe {
            let tail = self.last()?;
            self.remove(tail);
            Some(tail)
        }
    }

    /// # Safety
    /// Links from `self` nodes and `value` must either be valid pointers, i.e., aligned and initialized, or `None`.
    /// If that's the case, then `self` will remain valid.
    ///
    /// `value` must belong to this list, otherwise, `last()` might become corrupted.
    pub unsafe fn remove(&mut self, value: NonNull<T>) {
        unsafe {
            let Some(head) = self.first() else {
                return
            };

            debug_assert!(
                self.iter()
                    .find(|c| c.eq(&value))
                    .is_some()
            );

            let value_list = self.list_node(value);
            let orig_prev = value_list.previous();
            let orig_next = value_list.next();

            value_list.set_previous(None)
                .set_next(None);

            if head == value {

                self.head = orig_next;

                // Update tail
                if let Some(new_head) = orig_next {
                    self.list_node(new_head).set_previous(orig_prev);
                }

                return
            }

            if let Some(prev) = orig_prev {
                self.list_node(prev).set_next(orig_next);
            }

            // If `next` is None, then `node` was the tail, and `head.previous` needs to be updated,
            // otherwise, it's a simple relink of `next.prev = prev`.
            let next = orig_next.unwrap_or(head);

            self.list_node(next).set_previous(orig_prev);
        }
    }

    /// # Safety
    /// Links from `self` nodes must either be valid pointers, i.e., aligned and initialized, or `None`.
    pub unsafe fn iter(&self) -> Iter<'_, T> {
        Iter::new(self)
    }

    /// Called when the list is empty, and adding a new element
    unsafe fn push_empty(&mut self, new_node: NonNull<T>) {

        debug_assert!(self.is_empty());

        self.head = Some(new_node);

        unsafe {
            self.list_node(new_node)
                .set_previous(Some(new_node))
                .set_next(None);
        }
    }

    /// Binds output reference lifetime to self.
    #[inline]
    unsafe fn list_node(&self, ptr: NonNull<T>) -> &EmbeddedListNode<T> {
        unsafe {
            T::list_node_ptr(ptr).as_ref()
        }
    }
}

pub(crate) struct Iter<'a, T>
where
    T: HasEmbeddedListNode<T>
{
    next: Option<NonNull<T>>,
    _boo: PhantomData<&'a EmbeddedList<T>>,
}

impl<'a, T> Iter<'a, T>
where
    T: HasEmbeddedListNode<T>
{
    fn new(list: &'a EmbeddedList<T>) -> Self {
        Self {
            next: list.head,
            _boo: PhantomData
        }
    }
}

impl<T> Iterator for Iter<'_, T>
where
    T: HasEmbeddedListNode<T>
{
    type Item = NonNull<T>;

    fn next(&mut self) -> Option<Self::Item> {
        let next = self.next?;
        self.next = unsafe { T::list_node_ptr(next).as_ref().next() };
        Some(next)
    }
}

use core::marker::PhantomData;
use core::ptr::NonNull;
