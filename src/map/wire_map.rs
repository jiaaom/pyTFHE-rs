use petgraph::graph::NodeIndex;
use crate::firrtl::ir::Type::{SInt, UInt};
use crate::firrtl::op::PrimOp;
use crate::graph_ir::graph::{GraphIRNode, GraphIRNodeType, ModuleGraph};

pub fn wire_map(mod_g: &mut ModuleGraph) {
    fn get_bundle_wires(mod_g: &ModuleGraph) -> Vec<NodeIndex> {
        mod_g.graph.node_indices().filter_map(|n| {
            let node = mod_g.graph.node_weight(n).unwrap().clone();
            match node.clone().node_type {
                GraphIRNodeType::Wire => {
                    match node.tpe {
                        UInt(i) => if i > 1 { Some(n) } else { None },
                        SInt(num) => if num > 1 { Some(n) } else { None },
                        _ => None,
                    }
                },
                _ => None,
            }
        }).collect()
    }

    fn wire_map_to_bits(mod_g: &mut ModuleGraph, node_idx: NodeIndex) {
        let node = mod_g.node_weight(node_idx).unwrap().clone();
        let num_bits = match node.tpe {
            UInt(i) => i,
            SInt(i) => i,
            _ => panic!("Wire should be a bundle"),
        };

        let predecessors: Vec<NodeIndex> = mod_g.graph.neighbors_directed(node_idx, petgraph::Incoming).collect();
        assert_eq!(predecessors.len(), 1);
        let predecessor = predecessors[0];

        let base_name = node.clone().id;
        let new_nodes: Vec<NodeIndex> = (0..num_bits).map(|i| {
            let new_node = GraphIRNode {
                id: format!("{}.{}", base_name, i),
                node_type: GraphIRNodeType::Wire,
                tpe: UInt(1),
            };
            let n = mod_g.add_node(new_node);
            mod_g.add_edge(n, n);
            n
        }).collect();
    }

    let bundle_wires = get_bundle_wires(mod_g);
    println!("bundle_wires: {}", bundle_wires.len());

    for wire in bundle_wires {
        wire_map_to_bits(mod_g, wire);
    }
}