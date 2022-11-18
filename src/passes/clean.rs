use crate::error::MapError;
use crate::frontends::firrtl::ir::Type::UInt;
use crate::ir::graph_ir::{GraphIRNodeType, ModuleGraph};

pub fn clean_wires(mod_g: &mut ModuleGraph) -> Result<(), MapError> {
    // traverse all nodes
    let node_indices = mod_g.graph.node_indices().collect::<Vec<_>>();
    for n in node_indices {
        let node = mod_g.node_weight(n).unwrap().clone();
        match node.node_type {
            GraphIRNodeType::Wire => {
                if node.tpe != UInt(1) {
                    continue;
                }
                let predecessors = mod_g.graph.neighbors_directed(n, petgraph::Incoming);
                let count = predecessors.clone().count();
                if count == 0 {
                    // println!("{} has no predecessors", node.id);
                    // mod_g.remove_node(n);
                    continue;
                } else if count == 1 {
                    let unique_predecessor = predecessors.into_iter().next().unwrap();
                    let successors: Vec<_> = mod_g
                        .graph
                        .neighbors_directed(n, petgraph::Outgoing)
                        .collect();
                    for s in successors {
                        mod_g.add_edge(unique_predecessor, s);
                        mod_g.update_references(s, n, unique_predecessor);
                        mod_g.update_references(unique_predecessor, n, s);
                    }
                    mod_g.remove_node(n);
                } else if count > 1 {
                    return Err(MapError::new(
                        "Wire has more than one predecessor".to_string(),
                        node.id, /* std::string::String */
                    ));
                }
            }
            _ => continue,
        }
    }

    Ok(())
}

pub fn clean_io(mod_g: &mut ModuleGraph) -> Result<(), MapError> {
    let node_indices = mod_g.graph.node_indices().collect::<Vec<_>>();
    for n in node_indices {
        let node = mod_g.node_weight(n).unwrap().clone();
        match node.node_type {
            GraphIRNodeType::Output => {
                let node_name = node.id.clone();
                let predecessors = mod_g.graph.neighbors_directed(n, petgraph::Incoming);
                let count = predecessors.clone().count();
                if (node_name == "io_sumOut[31]") {
                    println!("Found io_sumOut[31]");
                    println!("Count: {}", count);
                }
                if (count == 0) {
                    mod_g.remove_node(n);
                } else if (count > 1) {
                    return Err(MapError::new(
                        "Output has more than one predecessor".to_string(),
                        node.id, /* std::string::String */
                    ));
                }
            }
            _ => continue,
        }
    }

    Ok(())
}
