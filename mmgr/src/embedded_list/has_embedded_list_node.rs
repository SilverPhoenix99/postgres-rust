
pub(crate) trait HasEmbeddedListNode<Wrapper, Native>
where
    Wrapper: NativeWrapper<Native>
{
    fn list_node(&self) -> &EmbeddedListNode<Wrapper, Native>;

    fn list_node_mut(&mut self) -> &mut EmbeddedListNode<Wrapper, Native>;
}

use crate::embedded_list::EmbeddedListNode;
use crate::embedded_list::NativeWrapper;
