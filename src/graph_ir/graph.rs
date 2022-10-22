use std::cmp::Ordering;
use std::collections::HashMap;
use std::fmt::Display;
use std::hash::{Hash, Hasher};
use num::BigInt;
use petgraph::Directed;
use petgraph::graph::{DiGraph, EdgeIndex, NodeIndex};
use crate::firrtl::ir::{Type};
use crate::firrtl::op::PrimOp;
use petgraph::graphmap::{DiGraphMap, NodeTrait};
use petgraph::Graph;

#[derive(Debug)]
pub enum GraphIRNodeType {
    Input(Type),
    Output(Type),
    Wire(Type),
    Constant(Type, BigInt),
    Register(Type),
    Op(PrimOp<NodeIndex>),
}

impl Clone for GraphIRNodeType {
    fn clone(&self) -> Self {
        match self {
            GraphIRNodeType::Input(t) => GraphIRNodeType::Input(t.clone()),
            GraphIRNodeType::Output(t) => GraphIRNodeType::Output(t.clone()),
            GraphIRNodeType::Wire(t) => GraphIRNodeType::Wire(t.clone()),
            GraphIRNodeType::Constant(t, v) => GraphIRNodeType::Constant(t.clone(), v.clone()),
            GraphIRNodeType::Register(t) => GraphIRNodeType::Register(t.clone()),
            GraphIRNodeType::Op(op) => GraphIRNodeType::Op(op.clone()),
        }
    }
}

#[derive(Debug)]
pub struct GraphIRNode {
    pub id: String,
    pub node_type: GraphIRNodeType,
    pub tpe: Type,
}

impl Clone for GraphIRNode {
    fn clone(&self) -> Self {
        GraphIRNode {
            id: self.id.clone(),
            node_type: self.node_type.clone(),
            tpe: self.tpe.clone(),
        }
    }
}

#[derive(Debug)]
pub struct GraphIREdge {
}

impl Clone for GraphIREdge {
    fn clone(&self) -> Self {
        GraphIREdge {
        }
    }
}

impl Display for GraphIREdge {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "")
    }
}

impl Display for GraphIRNode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self.node_type {
            GraphIRNodeType::Input(t) => write!(f, "in {}:{}", &self.id, t),
            GraphIRNodeType::Output(t) => write!(f, "out {}:{}", &self.id, t),
            GraphIRNodeType::Wire(t) => write!(f, "wire {}:{}", &self.id, t),
            GraphIRNodeType::Constant(t, i) => write!(f, "const {}:{}", i, t),
            GraphIRNodeType::Register(t) => write!(f, "reg {}:{}", &self.id, t),
            GraphIRNodeType::Op(op) => write!(f, "{}", op),
        }
    }
}


// impl Hash for GraphIRNode {
//     fn hash<H: Hasher>(&self, state: &mut H) {
//         todo!()
//     }
// }

pub type GraphIR = DiGraph<GraphIRNode, GraphIREdge>;
pub type Namespace = HashMap<String, NodeIndex>;

#[derive(Debug)]
pub struct ModuleGraph {
    pub module_name: String,
    pub graph: GraphIR,
    pub namespace: Namespace,
}

impl ModuleGraph {
    pub fn new(mod_name: String) -> Self {
        ModuleGraph {
            module_name: mod_name,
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

    pub fn add_edge(&mut self, src: NodeIndex, dst: NodeIndex) {
        self.graph.add_edge(src, dst, GraphIREdge {});
    }

    pub fn update_type(&mut self, id: &NodeIndex, new_type: Type) {
        match &mut self.graph[*id].node_type {
            GraphIRNodeType::Input(t) => *t = new_type,
            GraphIRNodeType::Output(t) => *t = new_type,
            GraphIRNodeType::Wire(t) => *t = new_type,
            GraphIRNodeType::Constant(t, _) => *t = new_type,
            GraphIRNodeType::Register(t) => *t = new_type,
            GraphIRNodeType::Op(_) => panic!("Cannot update type of Op"),
        }
    }
}
