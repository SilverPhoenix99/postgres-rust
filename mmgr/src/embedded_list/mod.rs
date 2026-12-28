pg_basics::reexport! { pub(crate)
    embedded_list_node,
    has_embedded_list_node,
    native_wrapper,
}

#[repr(C)]
pub(crate) struct EmbeddedList<Wrapper, Native>
where
    Wrapper: NativeWrapper<Native> + HasEmbeddedListNode<Wrapper, Native>
{
    /// The `tail` is tracked via `head.previous`, to not waste struct size with an extra redundant pointer.
    ///
    /// In a single element list, `tail` will be `head`, to keep the invariant.
    head: Option<NonNull<Native>>,
    _boo: PhantomData<Wrapper>
}

const _: () = assert!(size_of::<usize>() == size_of::<Option<NonNull<()>>>());

impl<Wrapper, Native> Default for EmbeddedList<Wrapper, Native>
where
    Wrapper: NativeWrapper<Native> + HasEmbeddedListNode<Wrapper, Native>
{
    fn default() -> Self {
        Self {
            head: None,
            _boo: PhantomData
        }
    }
}

impl<Wrapper, Native> EmbeddedList<Wrapper, Native>
where
    Wrapper: NativeWrapper<Native> + HasEmbeddedListNode<Wrapper, Native>
{
    /// # Safety
    ///
    /// The list must not change (e.g.: `push`/`pop`/`remove`) during the iterator's lifetime.
    /// The iterator reads `next` pointers, so changing the list can cause the iterator to yield stale data.
    pub fn iter(&self) -> Iter<Wrapper, Native> {
        Iter::new(self.head)
    }

    pub fn is_empty(&self) -> bool {
        self.head.is_none()
    }

    pub fn first(&self) -> Option<Wrapper> {
        self.head.map(Wrapper::from)
    }

    pub fn last(&self) -> Option<Wrapper> {
        self.first()?.list_node().previous()
    }

    pub fn push_first<T>(&mut self, value: T)
    where
        T: Into<Wrapper>
    {
        let mut new_head = value.into();

        debug_assert!(
            new_head.list_node().previous().is_none()
            &&
            new_head.list_node().next().is_none(),
            "node already linked"
        );

        let Some(mut old_head) = self.first() else {
            self.push_empty(new_head);
            return
        };

        let tail = self.last();

        new_head.list_node_mut()
            .set_previous(tail)
            .set_next(Some(old_head));

        old_head.list_node_mut().set_previous(Some(new_head));

        self.head = Some(new_head.into());
    }

    pub fn pop_first(&mut self) -> Option<Wrapper> {
        let head = self.first()?;
        self.remove(head);
        Some(head)
    }

    pub fn push_last<T>(&mut self, value: T)
    where
        T: Into<Wrapper>
    {
        let mut new_tail = value.into();

        debug_assert!(
            new_tail.list_node().previous().is_none()
            &&
            new_tail.list_node().next().is_none(),
            "node already linked"
        );

        let Some(mut old_tail) = self.last() else {
            self.push_empty(new_tail);
            return
        };

        let mut head = self.first().expect("if tail exists, head also exists");

        // Update tail
        head.list_node_mut().set_previous(Some(new_tail));

        old_tail.list_node_mut().set_next(Some(new_tail));

        new_tail.list_node_mut()
            .set_previous(Some(old_tail))
            .set_next(None);
    }

    pub fn pop_last(&mut self) -> Option<Wrapper> {
        let tail = self.last()?;
        self.remove(tail);
        Some(tail)
    }

    /// Called when the list is empty, and adding a new element
    fn push_empty(&mut self, mut new_node: Wrapper) {

        debug_assert!(self.is_empty());

        let tail = Some(new_node);
        new_node.list_node_mut()
            .set_previous(tail)
            .set_next(None);

        self.head = Some(new_node.into());
    }

    /// # Safety
    ///
    /// The method doesn't verify if this list owns `value`.
    ///
    /// It only checks if `value` is the head ([`#first()`](Self::first())) of this list
    /// and update the list's head when that's the case.
    ///
    /// If this list doesn't contain `value`,
    /// it will still be removed from that list `value` belongs to,
    /// but [`#first()`](Self::first()) will be outdated on that list.
    pub fn remove<T>(&mut self, value: T)
    where
        T: Into<Wrapper>
    {
        let Some(mut head) = self.first() else {
            return
        };

        let mut node = value.into();

        debug_assert!(
            self.iter()
                .find(|c| c.eq(&node))
                .is_some()
        );


        let orig_prev = node.list_node().previous();
        let orig_next = node.list_node().next();

        node.list_node_mut()
            .set_previous(None)
            .set_next(None);

        if head == node {

            self.head = orig_next.map(Wrapper::into);

            // Update tail
            if let Some(mut new_head) = orig_next {
                new_head.list_node_mut().set_previous(orig_prev);
            }

            return
        }

        if let Some(mut prev) = orig_prev {
            prev.list_node_mut().set_next(orig_next);
        }

        // If `next` is None, then `node` was the tail, and `head.previous` needs to be updated,
        // otherwise, it's a simple relink of `next.prev = prev`.
        let mut next = orig_next.unwrap_or(head);

        next.list_node_mut().set_previous(orig_prev);
    }
}

pub(crate) struct Iter<Wrapper, Native>
where
    Wrapper: NativeWrapper<Native> + HasEmbeddedListNode<Wrapper, Native>
{
    next: Option<Wrapper>,
    _boo: PhantomData<Native>
}

impl<Wrapper, Native> Iter<Wrapper, Native>
where
    Wrapper: NativeWrapper<Native> + HasEmbeddedListNode<Wrapper, Native>
{
    fn new(head: Option<NonNull<Native>>) -> Self {
        Self {
            next: head.map(Wrapper::from),
            _boo: PhantomData
        }
    }
}

impl<Wrapper, Native> Iterator for Iter<Wrapper, Native>
where
    Wrapper: NativeWrapper<Native> + HasEmbeddedListNode<Wrapper, Native>
{
    type Item = Wrapper;

    fn next(&mut self) -> Option<Self::Item> {
        let next = self.next?;
        self.next = next.list_node().next();
        Some(next)
    }
}

use core::marker::PhantomData;
use core::ptr::NonNull;
