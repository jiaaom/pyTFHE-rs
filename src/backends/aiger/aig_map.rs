use crate::backends::aiger::aiger_data_structure::AigInstruction::Unknown;
use crate::backends::aiger::aiger_data_structure::{
    AigInstruction, AigerGraph, AigerGraphGen, SignalSource,
};
use crate::common::bimap::BiHashMap;
use crate::error::MapError;
use crate::frontends::firrtl::op::PrimOp::*;
use crate::translate::graph_ir::{GraphIRNodeType, ModuleGraph, NodeIx};

pub fn aig_map(gir: &mut ModuleGraph) -> Result<AigerGraph, MapError> {
    let mut aig = AigerGraph::new();
    let mut idx_counter = 1;
    let mut get_next_idx = || -> usize {
        let idx = idx_counter;
        idx_counter += 1;
        idx
    };

    let mut gir_aid_to_aig_nid: BiHashMap<NodeIx, NodeIx> = BiHashMap::new();
    // traverse all nodes
    let node_indices = gir.graph.node_indices().collect::<Vec<_>>();
    for i in node_indices.clone() {
        let aig_nid = aig.add_node(get_next_idx(), Unknown);
        gir_aid_to_aig_nid.insert(i, aig_nid);
    }

    for i in node_indices {
        let node = gir.node_weight(i).unwrap().clone();
        let aig_nid = gir_aid_to_aig_nid.get(&i).unwrap();
        let aig_sid = aig.id_to_node.get_rev(aig_nid).unwrap();

        let aig_inst = aig.id_map.get_mut(aig_sid).unwrap();
        match node.node_type {
            GraphIRNodeType::Input => {
                *aig_inst = AigInstruction::Input;
            }
            GraphIRNodeType::Output => {
                let unique_pred = gir
                    .graph
                    .neighbors_directed(i, petgraph::Incoming)
                    .next()
                    .unwrap();
                let aig_pred = gir_aid_to_aig_nid.get(&unique_pred).unwrap();
                let pred_sid = aig.id_to_node.get_rev(aig_pred).unwrap();
                *aig_inst = AigInstruction::Output(SignalSource {
                    idx: *pred_sid,
                    invert: false,
                });
                aig.add_edge(*aig_pred, *aig_nid);
            }
            GraphIRNodeType::Op(And(_lhs, _rhs)) => {
                // And Gate
                let predecessors = gir
                    .graph
                    .neighbors_directed(i, petgraph::Incoming)
                    .collect::<Vec<_>>();
                assert_eq!(predecessors.len(), 2);
                let aig_lhs = gir_aid_to_aig_nid.get(&predecessors[0]).unwrap();
                let aig_rhs = gir_aid_to_aig_nid.get(&predecessors[1]).unwrap();
                let lhs_sid = aig.id_to_node.get_rev(aig_lhs).unwrap();
                let rhs_sid = aig.id_to_node.get_rev(aig_rhs).unwrap();
                *aig_inst = AigInstruction::And(
                    SignalSource {
                        idx: *lhs_sid,
                        invert: false,
                    },
                    SignalSource {
                        idx: *rhs_sid,
                        invert: false,
                    },
                );
                aig.add_edge(*aig_lhs, *aig_nid);
                aig.add_edge(*aig_rhs, *aig_nid);
            }
            GraphIRNodeType::Op(Not(_lhs)) => {
                // Not Gate
                let predecessors = gir
                    .graph
                    .neighbors_directed(i, petgraph::Incoming)
                    .collect::<Vec<_>>();
                assert_eq!(predecessors.len(), 1);
                let aig_lhs = gir_aid_to_aig_nid.get(&predecessors[0]).unwrap();
                let lhs_sid = aig.id_to_node.get_rev(aig_lhs).unwrap();
                let rhs_sid = aig.id_to_node.get_rev(aig_lhs).unwrap();
                *aig_inst = AigInstruction::And(
                    SignalSource {
                        idx: *lhs_sid,
                        invert: true,
                    },
                    SignalSource {
                        idx: *rhs_sid,
                        invert: true,
                    },
                );
                aig.add_edge(*aig_lhs, *aig_nid);
            }
            GraphIRNodeType::Op(op) => {
                panic!(
                    "Operations other than And, Or, and Not are not supported: {}",
                    op
                );
            }
            GraphIRNodeType::Wire => {
                panic!("Wire node should have been removed");
            }
            _ => {}
        }
    }
    Ok(aig)
}
