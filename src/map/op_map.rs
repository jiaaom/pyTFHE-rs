use std::iter::Map;
use petgraph::stable_graph::NodeIndex;
use crate::error::MapError;
use crate::firrtl::ir::Module;
use crate::firrtl::op::PrimOp;
use crate::graph_ir::graph::{GraphIRNodeType, ModuleGraph};
use crate::map::wire_map::{get_gather_bits, get_scatter_bits};

/*
 * Nodes that will be mapped to gates and wires:
 *     - All OP Nodes
 */
pub fn op_map(mod_g: &mut ModuleGraph) -> Result<(), MapError> {
    fn add_map(mod_g: &mut ModuleGraph, a_bits: Vec<NodeIndex>, b_bits: Vec<NodeIndex>, out_bits: Vec<NodeIndex>) -> Result<(), MapError> {
        todo!()
    }

    let node_to_map: Vec<NodeIndex> = mod_g.graph.node_indices().filter_map(|n| {
        let node = mod_g.graph.node_weight(n).unwrap().clone();
        match node.node_type {
            GraphIRNodeType::Op(_) => Some(n),
            _ => None,
        }
    }).collect();

    for node_idx in node_to_map {
        let node = mod_g.graph.node_weight(node_idx).unwrap().clone();
        let op = match node.node_type { GraphIRNodeType::Op(op) => op, _ => panic!("Should not happen") };
        match op {
            PrimOp::Add(a, b) => {
                let a_bits = get_gather_bits(mod_g, a)?;
                let b_bits = get_gather_bits(mod_g, b)?;
                let unique_successor = mod_g.graph.neighbors_directed(node_idx, petgraph::Outgoing).collect::<Vec<NodeIndex>>()[0];
                let out_bits = get_scatter_bits(mod_g, unique_successor)?;
                add_map(mod_g, a_bits, b_bits, out_bits)?;
            },
            _ => return Err(MapError::new(format!("Op Not Implemented: {}", op), node.id.to_string()))
        }
    }
    Ok(())
}