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
    /// The list must not change during the iterator's lifetime.
    pub unsafe fn iter(&self) -> Iter<Wrapper, Native> {
        Iter::new(self.head)
    }

    pub fn is_empty(&self) -> bool {
        self.head.is_none()
    }

    pub fn first(&self) -> Option<Wrapper> {
        self.head.map(Wrapper::from)
    }

    pub fn last(&self) -> Option<Wrapper> {
        Wrapper::from(self.head?).list_node().previous()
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

        match self.first() {

            None => {

                // Set tail
                let tail = Some(new_head);
                new_head.list_node_mut()
                    .set_previous(tail)
                    .set_next(None);
            }

            Some(mut old_head) => {

                let tail = self.last();

                new_head.list_node_mut()
                    .set_previous(tail)
                    .set_next(Some(old_head));

                old_head.list_node_mut().set_previous(Some(new_head));
            }
        }

        self.head = Some(new_head.into());
    }

    pub fn pop_first(&mut self) -> Option<Wrapper> {

        let head = self.first()?;

        // SAFETY: The list owns `head`
        unsafe { self.remove(head); }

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

            // Empty list, so it's the same as pushing as the 1st.
            self.push_first(new_tail);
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

        let last = self.last()?;

        // SAFETY: The list owns `tail`
        unsafe { self.remove(last); }

        Some(last)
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
    pub unsafe fn remove<T>(&mut self, value: T)
    where
        T: Into<Wrapper>
    {
        let Some(head) = self.first() else {
            return
        };

        let mut node = value.into();
        let prev = node.list_node().previous();
        let next = node.list_node().next();

        node.list_node_mut()
            .set_previous(None)
            .set_next(None);

        if head == node {

            self.head = next.map(Wrapper::into);

            // Update tail
            if let Some(mut new_head) = next {
                new_head.list_node_mut().set_previous(prev);
            }

            return
        }

        if let Some(mut prev) = prev {
            prev.list_node_mut().set_next(next);
        }

        let mut next = next.unwrap_or(head);
        next.list_node_mut().set_previous(prev);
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
