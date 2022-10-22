use std::collections::HashMap;
use petgraph::graph::NodeIndex;
use petgraph::visit::NodeFiltered;
use crate::firrtl::ir::Type;
use crate::firrtl::ir::Type::Unknown;
use crate::graph_ir::graph::{GraphIRNode, GraphIRNodeType, ModuleGraph};

pub fn infer_width(mod_g: &mut ModuleGraph) {
    // iterate through nodes
    let unknown_nodes: Vec<GraphIRNode> = mod_g.graph.node_indices().filter_map(|n| {
        let node = mod_g.graph.node_weight(n).unwrap().clone();
        match node.clone().node_type {
            GraphIRNodeType::Input(Unknown) => Some(node),
            GraphIRNodeType::Output(Unknown) => Some(node),
            GraphIRNodeType::Wire(Unknown) => Some(node),
            GraphIRNodeType::Constant(Unknown, _) => Some(node),
            GraphIRNodeType::Register(Unknown) => Some(node),
            GraphIRNodeType::Op(_) => None,
            _ => None,
        }
    }).collect();

    fn infer_width_from(mod_g: &mut ModuleGraph, node_idx: NodeIndex) -> Type {
        let node = mod_g.graph.node_weight(node_idx).unwrap().clone();
        match node.node_type {
            GraphIRNodeType::Input(t) => t,
            GraphIRNodeType::Output(t) => t,
            GraphIRNodeType::Wire(t) => t,
            GraphIRNodeType::Constant(t, _) => t,
            GraphIRNodeType::Register(t) => t,
            GraphIRNodeType::Op(op) => {
                Unknown
            }
        }
    }
    println!("unknown nodes: {}", unknown_nodes.len());
}
