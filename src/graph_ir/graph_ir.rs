use num::BigInt;
use std::collections::HashMap;
use std::fmt::Display;
use petgraph::dot::{Config, Dot};

use crate::firrtl::ir::Type;
use crate::firrtl::op::PrimOp;
use petgraph::graph::{EdgeIndex, NodeIndex};

use petgraph::stable_graph::StableDiGraph;

#[derive(Debug)]
pub enum GraphIRNodeType {
    Input,
    Output,
    Wire,
    Constant(BigInt),
    Register,
    Op(PrimOp<NodeIx>),

    // Used for Mapping
    Scatter(Vec<NodeIx>),
    Gather(Vec<NodeIx>),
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
            GraphIRNodeType::Op(op) => GraphIRNodeType::Op(*op),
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
            Type::Clock => writeln!(f, "Clock"),
            Type::AsyncReset => writeln!(f, "AsyncReset"),
            Type::Reset => writeln!(f, "Reset"),
            Type::UInt(i) => writeln!(f, "UInt<{}>", i),
            Type::SInt(i) => writeln!(f, "SInt<{}>", i),
            Type::Const(i) => writeln!(f, "Const<{}>", i),
            Type::Unknown => writeln!(f, "Unknown"),
        }
        .expect("Internal Error: Failed to write to file");
        match &self.node_type {
            GraphIRNodeType::Input => write!(f, "input {}", self.id),
            GraphIRNodeType::Output => write!(f, "output {}", self.id),
            GraphIRNodeType::Wire => write!(f, "wire {}", self.id),
            GraphIRNodeType::Constant(i) => write!(f, "constant {}", i),
            GraphIRNodeType::Register => write!(f, "reg {}", self.id),
            GraphIRNodeType::Op(op) => write!(f, "{}", op),
            GraphIRNodeType::Scatter(_bits) => write!(f, "scatter {}", self.id),
            GraphIRNodeType::Gather(_bits) => write!(f, "gather {}", self.id),
        }
    }
}

pub type NodeIxDatatype = usize;
pub type NodeIx = NodeIndex<NodeIxDatatype>;
pub type EdgeIx = EdgeIndex<NodeIxDatatype>;
pub type GraphIR = StableDiGraph<GraphIRNode, GraphIREdge, NodeIxDatatype>;
pub type Namespace = HashMap<String, NodeIx>;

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
            graph: GraphIR::default(),
            namespace: Namespace::new(),
        }
    }

    pub fn add_node(&mut self, node: GraphIRNode) -> NodeIx {
        let name = node.id.clone();
        let node_index = self.graph.add_node(node);
        self.namespace.insert(name, node_index);
        node_index
    }

    pub fn add_edge(&mut self, src: NodeIx, dst: NodeIx) {
        self.graph.add_edge(src, dst, GraphIREdge {});
    }

    pub fn update_type(&mut self, id: NodeIx, new_type: Type) {
        self.graph[id].tpe = new_type;
    }

    pub fn node_weight(&self, id: NodeIx) -> Option<&GraphIRNode> {
        self.graph.node_weight(id)
    }

    pub fn remove_node(&mut self, id: NodeIx) {
        self.namespace.remove(&self.graph[id].id);
        self.graph.remove_node(id);
    }

    pub fn update_successors_reference(&mut self, id: NodeIx, old_ref: NodeIx, new_ref: NodeIx) {
        let successors = self
            .graph
            .neighbors_directed(id, petgraph::Outgoing)
            .collect::<Vec<NodeIx>>();
        for succ in successors {
            let succ_node = self.graph.node_weight_mut(succ).unwrap();
            match &mut succ_node.node_type {
                GraphIRNodeType::Op(op) => {
                    op.update_reference(old_ref, new_ref);
                }
                GraphIRNodeType::Scatter(_bits) => {
                    todo!()
                }
                GraphIRNodeType::Gather(_bits) => {
                    todo!()
                }
                _ => (),
            }
        }
    }

    pub fn to_dot(&self) -> String {
        let dot_str = format!("{}", Dot::with_config(&self.graph, &[Config::EdgeNoLabel]));
        dot_str
    }
}
