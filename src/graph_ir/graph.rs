use petgraph::Directed;
use petgraph::graph::{EdgeIndex, NodeIndex};
use crate::firrtl::ir::{PrimOp, Type};

#[derive(Debug)]
pub enum GraphIRNodeType {
    Input(Type),
    Output(Type),
    Wire(u64),
    Register(u64),
    Op(PrimOp<EdgeIndex>),
}

#[derive(Debug)]
pub struct GraphIRNode {
    id: String,
    node_type: GraphIRNodeType,
}

// #[derive(Debug)]
// pub struct GraphIREdge {
//     priority: u64,
// }

pub type GraphIR = petgraph::Graph<GraphIRNode, (), Directed>;

