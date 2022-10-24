use std::ops;
use petgraph::stable_graph::NodeIndex;

trait NodeIndexExt {
    fn not(&self) -> NodeIndex;
}

impl NodeIndexExt for NodeIndex {
    fn not(&self) -> NodeIndex {
        todo!()
    }
}

impl ops::Add<NodeIndex> for NodeIndex {
    type Output = NodeIndex;

    fn add(self, rhs: NodeIndex) -> Self::Output {
        todo!()
    }
}
