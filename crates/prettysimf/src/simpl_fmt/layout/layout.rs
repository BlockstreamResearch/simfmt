use std::fmt::Debug;

use tracing::trace;

use super::{Output, Space};

/// One way to lay out a node.
pub(crate) trait Layout<Node>: Debug {
    /// Whether `node` can be written this way in the space that is left.
    fn accepts(&self, node: &Node, space: Space) -> bool;

    fn write(&self, node: &Node, space: Space, out: &mut Output);
}

/// Uses the first layout that accepts `node`. The last one must accept everything.
pub(crate) fn write_first<Node>(layouts: &[&dyn Layout<Node>], node: &Node, space: Space, out: &mut Output) {
    let layout = layouts
        .iter()
        .find(|layout| layout.accepts(node, space))
        .expect("the last layout accepts everything");
    trace!(?layout, "layout chosen");

    layout.write(node, space, out);
}
