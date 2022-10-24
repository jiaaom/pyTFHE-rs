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
use petgraph::stable_graph::StableGraph;

#[derive(Debug)]
pub enum GraphIRNodeType {
    Input,
    Output,
    Wire,
    Constant(BigInt),
    Register,
    Op(PrimOp<NodeIndex>),

    // Used for Mapping
    Scatter(Vec<NodeIndex>),
    Gather(Vec<NodeIndex>),
}

impl Display for GraphIRNodeType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            GraphIRNodeType::Input => write!(f, "Input"),
            GraphIRNodeType::Output => write!(f, "Output"),
            GraphIRNodeType::Wire => write!(f, "Wire"),
            GraphIRNodeType::Constant(i) => write!(f, "Constant<{}>", i),
            GraphIRNodeType::Register => write!(f, "Register"),
            GraphIRNodeType::Op(op) => write!(f, "Op<{}>", op),
            GraphIRNodeType::Scatter(v) => write!(f, "Scatter{}", v.len()),
            GraphIRNodeType::Gather(v) => write!(f, "Gather{}", v.len()),
        }
    }
}


impl Clone for GraphIRNodeType {
    fn clone(&self) -> Self {
        match self {
            GraphIRNodeType::Input => GraphIRNodeType::Input,
            GraphIRNodeType::Output => GraphIRNodeType::Output,
            GraphIRNodeType::Wire => GraphIRNodeType::Wire,
            GraphIRNodeType::Constant(i) => GraphIRNodeType::Constant(i.clone()),
            GraphIRNodeType::Register => GraphIRNodeType::Register,
            GraphIRNodeType::Op(op) => GraphIRNodeType::Op(op.clone()),
            GraphIRNodeType::Scatter(bits) => GraphIRNodeType::Scatter(bits.clone()),
            GraphIRNodeType::Gather(bits) => GraphIRNodeType::Gather(bits.clone()),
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
pub struct GraphIREdge {}

impl Clone for GraphIREdge {
    fn clone(&self) -> Self {
        GraphIREdge {}
    }
}

impl Display for GraphIREdge {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "")
    }
}

impl Display for GraphIRNode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self.tpe {
            Type::Clock => write!(f, "Clock\n"),
            Type::AsyncReset => write!(f, "AsyncReset\n"),
            Type::Reset => write!(f, "Reset\n"),
            Type::UInt(i) => write!(f, "UInt<{}>\n", i),
            Type::SInt(i) => write!(f, "SInt<{}>\n", i),
            Type::Const(i) => write!(f, "Const<{}>\n", i),
            Type::Unknown => write!(f, "Unknown\n"),
        }.expect("Internal Error: Failed to write to file");
        match &self.node_type {
            GraphIRNodeType::Input => write!(f, "input {}", self.id),
            GraphIRNodeType::Output => write!(f, "output {}", self.id),
            GraphIRNodeType::Wire => write!(f, "wire {}", self.id),
            GraphIRNodeType::Constant(i) => write!(f, "constant {}", i),
            GraphIRNodeType::Register => write!(f, "reg {}", self.id),
            GraphIRNodeType::Op(op) => write!(f, "{}", op),
            GraphIRNodeType::Scatter(bits) => write!(f, "scatter {}", self.id),
            GraphIRNodeType::Gather(bits) => write!(f, "gather {}", self.id),
        }
    }
}

pub type GraphIR = StableGraph<GraphIRNode, GraphIREdge, Directed>;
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

    pub fn update_type(&mut self, id: NodeIndex, new_type: Type) {
        self.graph[id].tpe = new_type;
    }

    pub fn node_weight(&self, id: NodeIndex) -> Option<&GraphIRNode> {
        self.graph.node_weight(id)
    }

    pub fn remove_node(&mut self, id: NodeIndex) {
        self.namespace.remove(&self.graph[id].id);
        self.graph.remove_node(id);
    }

    pub fn update_successors_reference(&mut self, id: NodeIndex, old_ref: NodeIndex, new_ref: NodeIndex) {
        let successors = self.graph.neighbors_directed(id, petgraph::Outgoing).collect::<Vec<NodeIndex>>();
        for succ in successors {
            let succ_node = self.graph.node_weight_mut(succ).unwrap();
            match &mut succ_node.node_type {
                GraphIRNodeType::Op(op) => {
                    println!("Updating Op");
                    println!("Old: {:?}", op);
                    op.update_reference(old_ref, new_ref);
                    println!("New: {:?}", op);
                }
                GraphIRNodeType::Scatter(bits) => {
                    todo!()
                }
                GraphIRNodeType::Gather(bits) => {
                    todo!()
                }
                _ => (),
            }
        }
    }
}
