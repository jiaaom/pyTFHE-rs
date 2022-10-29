use crate::firrtl::ir::Type::UInt;
use crate::graph_ir::graph::{GraphIRNode, GraphIRNodeType, ModuleGraph, NodeIx};

pub fn remove_wires(mod_g: &mut ModuleGraph) {
    let to_rm_indices: Vec<NodeIx> = mod_g
        .graph
        .node_indices()
        .filter_map(|n| {
            let node = mod_g.graph.node_weight(n).unwrap().clone();
            match node.node_type {
                GraphIRNodeType::Wire => Some(n),
                _ => None,
            }
        })
        .collect();
    let to_rm_nodes: Vec<NodeIx> = to_rm_indices
        .into_iter()
        .filter_map(|n| {
            let node = mod_g.graph.node_weight(n).unwrap().clone();
            match node.clone().node_type {
                GraphIRNodeType::Wire => {
                    let pred_nodes: Vec<NodeIx> = mod_g
                        .graph
                        .neighbors_directed(n, petgraph::Incoming)
                        .collect();
                    assert_eq!(
                        pred_nodes.len(),
                        1,
                        "Wire {} should have exactly one predecessor, but have: {}",
                        node.id,
                        pred_nodes.len()
                    );
                    let pred_node = pred_nodes[0];
                    let succ_nodes: Vec<NodeIx> = mod_g
                        .graph
                        .neighbors_directed(n, petgraph::Outgoing)
                        .collect();
                    mod_g.update_successors_reference(n, n, pred_node);
                    succ_nodes.iter().for_each(|succ_node| {
                        mod_g.add_edge(pred_node, *succ_node);
                    });
                    Some(n)
                }
                _ => None,
            }
        })
        .collect();

    for node in to_rm_nodes {
        mod_g.graph.remove_node(node);
    }
    ()
}

pub fn connection_map(mod_g: &mut ModuleGraph) {
    // iterate through nodes
    let node_indices: Vec<NodeIx> = mod_g.graph.node_indices().collect();
    for node_idx in node_indices.into_iter() {
        let node = mod_g.node_weight(node_idx).unwrap().clone();
        match node.node_type {
            GraphIRNodeType::Output => continue,
            GraphIRNodeType::Constant(_) => continue,
            _ => (),
        }

        let node_width = node.tpe.get_width();

        let successors = mod_g
            .graph
            .neighbors_directed(node_idx, petgraph::Outgoing)
            .collect::<Vec<NodeIx>>();
        let bits_nodes = (0..node_width)
            .map(|bit| {
                let node_ir = GraphIRNode {
                    node_type: GraphIRNodeType::Wire,
                    tpe: UInt(1),
                    id: node.id.clone() + "_" + &bit.to_string(),
                };
                mod_g.add_node(node_ir)
            })
            .collect::<Vec<NodeIx>>();

        let scatter_node_weight = GraphIRNode {
            node_type: GraphIRNodeType::Scatter(bits_nodes.clone()),
            tpe: node.tpe.clone(),
            id: node.id.clone() + "_scatter",
        };
        let scatter_node = mod_g.add_node(scatter_node_weight);

        let gather_node_weight = GraphIRNode {
            node_type: GraphIRNodeType::Gather(bits_nodes.clone()),
            tpe: node.tpe.clone(),
            id: node.id.clone() + "_gather",
        };
        let gather_node = mod_g.add_node(gather_node_weight);

        // iterate through bits
        for bit_node in bits_nodes {
            mod_g.add_edge(scatter_node, bit_node);
            mod_g.add_edge(bit_node, gather_node);
        }

        mod_g.add_edge(node_idx, scatter_node);

        for succ in successors {
            let edge_idx = mod_g.graph.find_edge(node_idx, succ).unwrap();
            mod_g.graph.remove_edge(edge_idx);
            mod_g.add_edge(gather_node, succ);
        }

        mod_g.update_successors_reference(gather_node, node_idx, gather_node);
    }
}
