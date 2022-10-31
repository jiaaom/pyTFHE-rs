use crate::aiger::aiger::AigInstruction::Unknown;
use crate::aiger::aiger::{AigerGraph, AigerGraphGen, SignalIx};
use crate::common::bimap::BiHashMap;
use crate::error::MapError;
use crate::graph_ir::graph_ir::{GraphIR, GraphIRNodeType, ModuleGraph, NodeIx};

fn aig_map(gir: &mut ModuleGraph) -> Result<AigerGraph, MapError> {
    let mut aig = AigerGraph::new();
    let mut idx_coounter = 1;
    let mut get_next_idx = || -> usize {
        let idx = idx_coounter;
        idx_coounter += 1;
        idx
    };

    // traverse all nodes
    let node_indices = gir.graph.node_indices().collect::<Vec<_>>();
    for i in node_indices {
        let node = gir.node_weight(i).unwrap().clone();
        aig.add_node(get_next_idx(), Unknown);
    }

    // add inpus and outputs

    return Ok(aig);
}
