use num::ToPrimitive;

use crate::error::MapError;
use crate::firrtl::op::PrimOp::*;
use crate::graph_ir::graph::{GraphIRNodeType, ModuleGraph, NodeIx};

pub fn get_gather_bits(mod_g: &ModuleGraph, gather_node: NodeIx) -> Result<Vec<NodeIx>, MapError> {
    let gather_node = mod_g.node_weight(gather_node).unwrap();
    match gather_node.node_type {
        GraphIRNodeType::Gather(ref bits) => Ok(bits.clone()),
        _ => Err(MapError::new(
            format!("Node {} is not a gather node", gather_node.id),
            gather_node.id.to_string(),
        )),
    }
}

pub fn get_scatter_bits(
    mod_g: &ModuleGraph,
    scatter_node: NodeIx,
) -> Result<Vec<NodeIx>, MapError> {
    let scatter_node = mod_g.node_weight(scatter_node).unwrap();
    match scatter_node.node_type {
        GraphIRNodeType::Scatter(ref bits) => Ok(bits.clone()),
        _ => Err(MapError::new(
            format!("Node {} is not a scatter node", scatter_node.id),
            scatter_node.id.to_string(),
        )),
    }
}

/*
 * Op Nodes that will be mapped to gates and wires:
 *     - Tail
 *     - Head
 *     - Bits
 *     - Cat
 *     - Pad
 */
pub fn wire_map(mod_g: &mut ModuleGraph) -> Result<(), MapError> {
    fn tail_map(mod_g: &mut ModuleGraph, node_idx: NodeIx) -> Result<(), MapError> {
        let node = mod_g.node_weight(node_idx).unwrap().clone();
        let (in_node, tail_param) = match node.node_type {
            GraphIRNodeType::Op(Tail(in_hw_node, tail_param)) => (in_hw_node, tail_param),
            _ => {
                return Err(MapError::new(
                    format!("Tail Map need to take Tail Node"),
                    node.id.to_string(),
                ))
            }
        };
        let tail_param_weight = mod_g.node_weight(tail_param).unwrap().clone();
        let _predecessors = mod_g
            .graph
            .neighbors_directed(node_idx, petgraph::Incoming)
            .collect::<Vec<NodeIx>>();

        let tail_p = match tail_param_weight.node_type {
            GraphIRNodeType::Constant(tail_param) => tail_param,
            _ => {
                return Err(MapError::new(
                    format!(
                        "Expect constant for tail Op parameter, however got {}, {}",
                        tail_param_weight.node_type, tail_param_weight.tpe
                    ),
                    node.id.to_string(),
                ))
            }
        };
        let successors = mod_g
            .graph
            .neighbors_directed(node_idx, petgraph::Outgoing)
            .collect::<Vec<NodeIx>>();
        assert_eq!(successors.len(), 1);
        let unique_successor = successors[0];
        let in_bits = get_gather_bits(mod_g, in_node)?;
        let out_bits = get_scatter_bits(mod_g, unique_successor)?;

        // Connect Tail with tail_p
        // (tail_p.to_usize().unwrap()..in_bits.len()).for_each(|i| {
        //     mod_g.add_edge(in_bits[i], out_bits[i - tail_p.to_usize().unwrap()]);
        // });
        (tail_p.to_usize().unwrap()..out_bits.len()).for_each(|i| {
            mod_g.add_edge(in_bits[i], out_bits[i]);
        });

        // remove nodes
        mod_g.remove_node(node_idx);
        mod_g.remove_node(tail_param);
        mod_g.remove_node(in_node);
        mod_g.remove_node(unique_successor);

        Ok(())
    }

    let node_to_map = mod_g
        .graph
        .node_indices()
        .filter_map(|n| {
            let node = mod_g.graph.node_weight(n).unwrap();
            match node.clone().node_type {
                GraphIRNodeType::Op(Tail(_, _)) => Some(n),
                GraphIRNodeType::Op(Head(_, _)) => Some(n),
                GraphIRNodeType::Op(Bits(_, _, _)) => Some(n),
                GraphIRNodeType::Op(Cat(..)) => Some(n),
                GraphIRNodeType::Op(Pad(_, _)) => Some(n),
                _ => None,
            }
        })
        .collect::<Vec<NodeIx>>();

    for node_idx in node_to_map {
        let node = mod_g.graph.node_weight(node_idx).unwrap();
        match node.clone().node_type {
            GraphIRNodeType::Op(Tail(_, _)) => tail_map(mod_g, node_idx)?,
            GraphIRNodeType::Op(Head(_, _)) => todo!(),
            GraphIRNodeType::Op(Bits(_, _, _)) => todo!(),
            GraphIRNodeType::Op(Cat(..)) => todo!(),
            GraphIRNodeType::Op(Pad(_, _)) => todo!(),
            _ => {
                return Err(MapError::new(
                    format!("Cannot map node"),
                    node.id.to_string(),
                ))
            }
        }
    }
    Ok(())
}
