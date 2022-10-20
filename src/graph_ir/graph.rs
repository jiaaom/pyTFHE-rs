use petgraph::Directed;
use petgraph::graph::NodeIndex;
use crate::firrtl::ir::Type;

pub enum GraphIRNodeType {
    Input(Type),
    Output(Type),
    Wire,
    Register,
    Op,
}

pub struct GraphIRNode {
    id: String,
    node_type: GraphIRNodeType,
}

pub struct GraphIREdge {
    priority: u64,
}

pub type GraphIR = petgraph::Graph<GraphIRNode, GraphIREdge, Directed>;
