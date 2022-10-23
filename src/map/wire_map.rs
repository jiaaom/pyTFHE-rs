use petgraph::graph::NodeIndex;
use crate::firrtl::ir::Type::{SInt, UInt};
use crate::firrtl::op::PrimOp;
use crate::graph_ir::graph::{GraphIRNode, GraphIRNodeType, ModuleGraph};

pub fn wire_map(mod_g: &mut ModuleGraph) {
    // iterate through nodes
    for node_idx in mod_g.graph.node_indices() {
        let node = mod_g.node_weight(node_idx).unwrap().clone();
        match node.node_type {
            GraphIRNodeType::Output => continue,
            GraphIRNodeType::Constant(_) => continue,
            _ => ()
        }

        let node_width = node.tpe.get_width();

        let successors = mod_g.graph.neighbors_directed(node_idx, petgraph::Outgoing).collect::<Vec<NodeIndex>>();
        let bits_nodes = (0..node_width).map(|bit| {
            let node_ir = GraphIRNode{
                node_type: GraphIRNodeType::Wire,
                tpe: UInt(1),
                id: node.id.clone(),
            };
            mod_g.add_node(node_ir)
        }).collect::<Vec<NodeIndex>>();

        let scatter_node_weight = GraphIRNode{
            node_type: GraphIRNodeType::Scatter(bits_nodes.clone()),
            tpe: node.tpe.clone(),
            id: node.id.clone(),
        };
        let scatter_node = mod_g.add_node(scatter_node_weight);

        let gather_node_weight = GraphIRNode{
            node_type: GraphIRNodeType::Gather(bits_nodes.clone()),
            tpe: node.tpe.clone(),
            id: node.id.clone(),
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
    }
}