use crate::error::CheckError;
use crate::graph_ir::graph_ir::{GraphIRNodeType, ModuleGraph, NodeIx};
use petgraph::graph::{NodeIndex, UnGraph};
use petgraph::visit::Dfs;
use petgraph::{Directed, Graph};
use std::collections::HashSet;

pub fn weakly_connected_components<N: Clone, E: Clone>(
    g: Graph<N, E, Directed>,
) -> Vec<HashSet<NodeIndex>> {
    let g = g;
    let mut ug: UnGraph<N, E> = UnGraph::new_undirected();
    // convert to undirected graph
    for n in g.node_indices() {
        ug.add_node(g.node_weight(n).unwrap().clone());
    }
    for e in g.edge_indices() {
        let (src, dst) = g.edge_endpoints(e).unwrap();
        ug.add_edge(src, dst, g.edge_weight(e).unwrap().clone());
    }

    fn component_from_node<N: Clone, E: Clone>(
        g: &UnGraph<N, E>,
        n: NodeIndex,
    ) -> HashSet<NodeIndex> {
        let mut visited = HashSet::new();
        let mut dfs = Dfs::new(&g, n);
        while let Some(nx) = dfs.next(&g) {
            visited.insert(nx);
        }
        visited
    }

    let mut components = Vec::new();
    let mut visited = HashSet::new();
    for n in ug.node_indices() {
        if !visited.contains(&n) {
            let component = component_from_node(&ug, n);
            components.push(component.clone());
            visited.extend(component);
        }
    }

    components
}
pub trait WithCheckReferences {
    fn reference_to_predecessors(&self) -> Vec<NodeIx>;
    fn reference_to_successors(&self) -> Vec<NodeIx>;
}

impl WithCheckReferences for GraphIRNodeType {
    fn reference_to_predecessors(&self) -> Vec<NodeIx> {
        match self {
            GraphIRNodeType::Input => vec![],
            GraphIRNodeType::Output => vec![],
            GraphIRNodeType::Constant(_) => vec![],
            GraphIRNodeType::Wire => vec![],
            GraphIRNodeType::Register => vec![],
            GraphIRNodeType::Op(op) => op.reference_to_predecessors(),
            GraphIRNodeType::Scatter(bits) => vec![],
            GraphIRNodeType::Gather(bits) => bits.clone(),
            GraphIRNodeType::Inst(i) => i.reference_to_predecessors(),
            _ => panic!("not implemented"),
        }
    }

    fn reference_to_successors(&self) -> Vec<NodeIx> {
        match self {
            GraphIRNodeType::Input => vec![],
            GraphIRNodeType::Output => vec![],
            GraphIRNodeType::Constant(_) => vec![],
            GraphIRNodeType::Wire => vec![],
            GraphIRNodeType::Register => vec![],
            GraphIRNodeType::Op(op) => vec![],
            GraphIRNodeType::Scatter(bits) => bits.clone(),
            GraphIRNodeType::Gather(bits) => vec![],
            GraphIRNodeType::Inst(i) => i.reference_to_successors(),
            _ => panic!("not implemented"),
        }
    }
}

#[cfg(debug_assertions)]
pub fn check_reference_ok(mod_g: &ModuleGraph) -> Result<(), CheckError> {
    // iterate through all nodes
    for n in mod_g.graph.node_indices() {
        let node = mod_g.node_weight(n).unwrap();
        let ref_predecessors = node.node_type.reference_to_predecessors();
        let graph_predecessors: Vec<_> = mod_g
            .graph
            .neighbors_directed(n, petgraph::Incoming)
            .collect();
        for r in ref_predecessors.clone() {
            if !graph_predecessors.contains(&r) {
                return Err(CheckError::new(format!(
                    "Node {} has reference to non-existent predecessor {}. reference: {:?}, graph: {:?}",
                    n.index(),
                    r.index(),
                    ref_predecessors,
                    graph_predecessors
                )));
            }
        }

        let ref_successors = node.node_type.reference_to_successors();
        let graph_successors: Vec<_> = mod_g
            .graph
            .neighbors_directed(n, petgraph::Outgoing)
            .collect();
        for r in ref_successors.clone() {
            if !graph_successors.contains(&r) {
                return Err(CheckError::new(format!(
                    "Node {} has reference to non-existent successor {}. reference: {:?}, graph: {:?}",
                    n.index(),
                    r.index(),
                    ref_successors,
                    graph_successors
                )));
            }
        }
    }
    Ok(())
}
