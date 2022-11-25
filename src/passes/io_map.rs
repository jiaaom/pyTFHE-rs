use crate::error::MapError;
use crate::frontends::firrtl::ir::Type::UInt;
use crate::ir::graph_ir::{GraphIRNode, GraphIRNodeType, ModuleGraph, NodeIx};
use crate::passes::wire_map::{get_gather_bits, get_scatter_bits};

pub fn io_map(mod_g: &mut ModuleGraph) -> Result<(), MapError> {
    let input_nodes = mod_g
        .graph
        .node_indices()
        .filter(|n| mod_g.node_weight(*n).unwrap().node_type == GraphIRNodeType::Input)
        .collect::<Vec<NodeIx>>();

    for i in input_nodes {
        let node = mod_g.node_weight(i).unwrap().clone();
		if node.id == "zero_in" {
			continue
		}
        // input successor
        let inuput_scatter = mod_g
            .graph
            .neighbors_directed(i, petgraph::Outgoing)
            .next()
            .unwrap_or_else(|| panic!("Input node {} has no successor", node.id));
        let input_bits = get_scatter_bits(mod_g, inuput_scatter)?;

        let i_name = node.id.clone();
        // enumerate over input_bits
        for (i, bit) in input_bits.iter().enumerate() {
            let bit_name = format!("{}.{}", i_name, i);
            let one_bit_i = mod_g.add_node(GraphIRNode {
                id: bit_name,
                node_type: GraphIRNodeType::Input,
                tpe: UInt(1),
            });
            mod_g.add_edge(one_bit_i, *bit);
        }
        mod_g.remove_node(i);
        mod_g.remove_node(inuput_scatter);
    }

    let output_nodes = mod_g
        .graph
        .node_indices()
        .filter(|n| mod_g.node_weight(*n).unwrap().node_type == GraphIRNodeType::Output)
        .collect::<Vec<NodeIx>>();
    for i in output_nodes {
        let node = mod_g.node_weight(i).unwrap().clone();
        // output predecessor
        let output_gather = mod_g
            .graph
            .neighbors_directed(i, petgraph::Incoming)
            .next()
            .unwrap();
        let output_bits = get_gather_bits(mod_g, output_gather)?;

        let i_name = node.id.clone();
        // enumerate over output_bits
        for (i, bit) in output_bits.iter().enumerate() {
            let bit_name = format!("{}[{}]", i_name, i);
            let one_bit_i = mod_g.add_node(GraphIRNode {
                id: bit_name.clone(),
                node_type: GraphIRNodeType::Output,
                tpe: UInt(1),
            });
            // if (bit_name == "io_sumOut[31]") {
            //     println!("here");
            //     println!("bit: {:?}", bit);
            //     println!("one_bit_i: {:?}", one_bit_i);
            // }
            mod_g.add_edge(*bit, one_bit_i);
        }
        mod_g.remove_node(i);
        mod_g.remove_node(output_gather);
    }

    // remove unused gather node
    let gather_nodes = mod_g
        .graph
        .node_indices()
        .filter(|n| {
            matches!(
                mod_g.node_weight(*n).unwrap().node_type,
                GraphIRNodeType::Gather(_)
            )
        })
        .collect::<Vec<NodeIx>>();
    for i in gather_nodes {
        if mod_g
            .graph
            .neighbors_directed(i, petgraph::Incoming)
            .count()
            == 0
        {
            mod_g.remove_node(i);
        }
        mod_g.remove_node(i);
    }

    Ok(())
}
