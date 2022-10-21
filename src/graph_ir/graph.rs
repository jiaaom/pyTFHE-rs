use std::cmp::Ordering;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use num::BigInt;
use petgraph::Directed;
use petgraph::graph::{DiGraph, EdgeIndex, NodeIndex};
use crate::firrtl::ir::{PrimOp, Type};
use petgraph::graphmap::{DiGraphMap, NodeTrait};
use petgraph::Graph;

#[derive(Debug)]
pub enum GraphIRNodeType {
    Input(Type),
    Output(Type),
    Wire(Type),
    Constant(Type, BigInt),
    Register(Type),
    Op(PrimOp<EdgeIndex>),
}

#[derive(Debug)]
pub struct GraphIRNode {
    pub id: String,
    pub node_type: GraphIRNodeType,
}

impl Hash for GraphIRNode {
    fn hash<H: Hasher>(&self, state: &mut H) {
        todo!()
    }
}


pub type GraphIR = DiGraph<GraphIRNode, ()>;
pub type Namespace = HashMap<String, NodeIndex>;

#[derive(Debug)]
pub struct ModuleGraph {
    pub graph: GraphIR,
    pub namespace: Namespace,
}

impl ModuleGraph {
    pub fn new() -> Self {
        ModuleGraph {
            graph: GraphIR::new(),
            namespace: Namespace::new(),
        }
    }

    pub fn add_node(&mut self, node: GraphIRNode) -> NodeIndex {
        let name = node.id.clone();
        let node_index = self.graph.add_node(node);
        self.namespace.insert(name, node_index);
        node_index
    }
}
