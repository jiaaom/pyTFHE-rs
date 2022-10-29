use petgraph::graph::{NodeIndex, UnGraph};
use petgraph::visit::Dfs;
use petgraph::{Directed, Graph};
use std::collections::HashSet;

pub fn weakly_connected_components<N: Clone, E: Clone>(
    g: Graph<N, E, Directed>,
) -> Vec<HashSet<NodeIndex>> {
    let g = g.clone();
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
    ) -> HashSet<petgraph::graph::NodeIndex> {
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
