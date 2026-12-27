
#[repr(C)]
pub(crate) struct EmbeddedListNode<Wrapper, Native>
where
    Wrapper: NativeWrapper<Native>
{
    previous: Option<NonNull<Native>>,
    next: Option<NonNull<Native>>,
    _boo: PhantomData<Wrapper>
}

impl<Wrapper, Native> EmbeddedListNode<Wrapper, Native>
where
    Wrapper: NativeWrapper<Native>
{
    pub const fn new() -> Self {
        Self {
            previous: None,
            next: None,
            _boo: PhantomData
        }
    }

    pub fn previous(&self) -> Option<Wrapper> {
        self.previous.map(Into::into)
    }

    pub fn set_previous(&mut self, value: Option<Wrapper>) -> &mut Self {
        self.previous = value.map(Into::into);
        self
    }

    pub fn next(&self) -> Option<Wrapper> {
        self.next.map(Into::into)
    }

    pub fn set_next(&mut self, value: Option<Wrapper>) -> &mut Self {
        self.previous = value.map(Into::into);
        self
    }
}

impl<Wrapper, Native> Default for EmbeddedListNode<Wrapper, Native>
where
    Wrapper: NativeWrapper<Native>
{
    fn default() -> Self {
        Self::new()
    }
}

impl<Wrapper, Native> Copy for EmbeddedListNode<Wrapper, Native>
where
    Wrapper: NativeWrapper<Native>
{}

impl<Wrapper, Native> Clone for EmbeddedListNode<Wrapper, Native>
where
    Wrapper: NativeWrapper<Native>
{
    fn clone(&self) -> Self {
        *self
    }
}

use crate::embedded_list::NativeWrapper;
use core::marker::PhantomData;
use core::ptr::NonNull;
