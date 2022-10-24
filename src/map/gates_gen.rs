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
