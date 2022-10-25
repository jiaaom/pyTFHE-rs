use petgraph::Graph;
use petgraph::prelude::StableDiGraph;
use crate::graph_ir::graph::NodeIx;

pub enum Gate {
    And,
    Not
}

type AigerGraph = StableDiGraph<Gate, (), NodeIx>;

pub trait AigerGraphGen {
    fn new() -> AigerGraph;
}

impl AigerGraphGen for AigerGraph {
    fn new() -> AigerGraph {
        AigerGraph::default()
    }
}
