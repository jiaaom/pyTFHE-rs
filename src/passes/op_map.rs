use crate::error::MapError;

use crate::frontends::firrtl::op::PrimOp;
use crate::graph_ir::graph_ir::{GraphIRNodeType, ModuleGraph, NodeIx};
use crate::passes::gates_gen::GateGen;
use crate::passes::wire_map::{get_gather_bits, get_scatter_bits};

/*
 * Nodes that will be mapped to gates and wires:
 *     - All OP Nodes
 */
pub fn op_map(mod_g: &mut ModuleGraph) -> Result<(), MapError> {
    fn clean_op_node(mod_g: &mut ModuleGraph, node_idx: NodeIx) -> Result<(), MapError> {
        // get predecessors
        let predecessors = mod_g
            .graph
            .neighbors_directed(node_idx, petgraph::Incoming)
            .collect::<Vec<NodeIx>>();
        // get successors
        let successors = mod_g
            .graph
            .neighbors_directed(node_idx, petgraph::Outgoing)
            .collect::<Vec<NodeIx>>();
        // remove node and its predecessors and successors
        mod_g.remove_node(node_idx);
        predecessors.iter().for_each(|p| {
            mod_g.remove_node(*p);
        });
        successors.iter().for_each(|s| {
            mod_g.remove_node(*s);
        });
        Ok(())
    }

    fn add_map(
        mod_g: &mut ModuleGraph,
        a_bits: Vec<NodeIx>,
        b_bits: Vec<NodeIx>,
        out_bits: Vec<NodeIx>,
    ) -> Result<(), MapError> {
        assert_eq!(a_bits.len(), b_bits.len());
        assert_eq!(a_bits.len() + 1, out_bits.len());
        // cascade fadd and connect to out_bits
        let carry_out = a_bits.iter().zip(b_bits.iter()).zip(out_bits.iter()).fold(
            mod_g.zero(),
            |carry, ((a, b), out)| {
                let (out_bit, carry_out) = mod_g.fadd(*a, *b, carry);
                mod_g.add_edge(out_bit, *out);
                carry_out
            },
        );
        // connect carry_out to last out_bit
        mod_g.add_edge(carry_out, *out_bits.last().unwrap());
        Ok(())
    }

    fn not_map(
        mod_g: &mut ModuleGraph,
        a_bits: Vec<NodeIx>,
        out_bits: Vec<NodeIx>,
    ) -> Result<(), MapError> {
        assert_eq!(a_bits.len(), out_bits.len());
        let a_not_nodes = a_bits
            .iter()
            .map(|a_bit| mod_g.not(*a_bit))
            .collect::<Vec<NodeIx>>();
        // connect a_not_nodes to out_bits
        a_not_nodes
            .iter()
            .zip(out_bits.iter())
            .for_each(|(a_not_node, out_bit)| {
                mod_g.add_edge(*a_not_node, *out_bit);
            });
        Ok(())
    }

    let node_to_map: Vec<NodeIx> = mod_g
        .graph
        .node_indices()
        .filter_map(|n| {
            let node = mod_g.graph.node_weight(n).unwrap().clone();
            match node.node_type {
                GraphIRNodeType::Op(_) => Some(n),
                _ => None,
            }
        })
        .collect();

    for node_idx in node_to_map {
        let node = mod_g.graph.node_weight(node_idx).unwrap().clone();
        let op = match node.node_type {
            GraphIRNodeType::Op(op) => op,
            _ => panic!("Should not happen"),
        };
        match op {
            PrimOp::Add(a, b) => {
                let a_bits = get_gather_bits(mod_g, a)?;
                let b_bits = get_gather_bits(mod_g, b)?;
                let unique_successor = mod_g
                    .graph
                    .neighbors_directed(node_idx, petgraph::Outgoing)
                    .collect::<Vec<NodeIx>>()[0];
                let out_bits = get_scatter_bits(mod_g, unique_successor)?;
                add_map(mod_g, a_bits, b_bits, out_bits)?;
                clean_op_node(mod_g, node_idx)?;
            }
            PrimOp::Not(a) => {
                let a_bits = get_gather_bits(mod_g, a)?;
                let unique_successor = mod_g
                    .graph
                    .neighbors_directed(node_idx, petgraph::Outgoing)
                    .collect::<Vec<NodeIx>>()[0];
                let out_bits = get_scatter_bits(mod_g, unique_successor)?;
                not_map(mod_g, a_bits, out_bits)?;
                clean_op_node(mod_g, node_idx)?;
            }
            _ => {
                return Err(MapError::new(
                    format!("Op Not Implemented: {}", op),
                    node.id,
                ))
            }
        }
    }
    Ok(())
}
