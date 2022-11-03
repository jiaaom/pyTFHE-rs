use crate::backends::aiger::aiger::{AigerGraph, SignalIx};
use crate::backends::lut::lut_asm_gen::WithConvertToLUTAsm;
use crate::common::bimap::BiHashMap;
use crate::error::SimulationError;
use crate::graph_ir::graph_ir::GraphIRNodeType::{Inst, Op};
use crate::graph_ir::graph_ir::{GraphIRNodeType, Instance, ModuleGraph, NodeIx};
use crate::pyfunction;
use crate::runner::scheduler::greedy_scheduler;
use crate::runner::simulate::aig_sim::get_to_compute;
use crate::runner::simulate::fuzzing::RandomInputGen;
use crate::runner::simulate::lut_sim::graph_ir_get_to_compute;
use crate::runner::simulate::signal_state::SignalState;
use crate::runner::simulate::signal_state::SignalState::{Known, Unknown};
use petgraph::visit::EdgeRef;
use std::collections::{HashMap, HashSet};
use std::os::linux::raw::stat;

pub fn lut_greedy_scheduler(
    mod_g: &mut ModuleGraph,
    nid_to_aid: BiHashMap<NodeIx, usize>,
) -> Result<Vec<Vec<(usize, usize, usize, u64)>>, SimulationError> {
    let mut state: HashMap<NodeIx, SignalState<bool>> = HashMap::new();
    let mut ready_state: HashMap<NodeIx, u8> = HashMap::new();
    for nix in mod_g.graph.node_indices() {
        state.insert(nix, SignalState::Unknown);
        let node = mod_g.graph.node_weight(nix).unwrap();
        match &node.node_type {
            Inst(Instance {
                instance_name: i, ..
            }) => {
                assert_eq!(i, "lut");
                ready_state.insert(nix, 2);
            }
            GraphIRNodeType::Input => {
                ready_state.insert(nix, 0);
            }
            GraphIRNodeType::Output => {
                ready_state.insert(nix, 1);
            }
            _ => panic!("not implemented"),
        }
    }
    let input_nodes = mod_g.graph.node_indices().filter(|nix| {
        let node = mod_g.graph.node_weight(*nix).unwrap();
        match &node.node_type {
            GraphIRNodeType::Input => true,
            _ => false,
        }
    });
    for signal in input_nodes.clone() {
        state.insert(signal, Unknown);
    }
    let input_nodes_set = input_nodes.collect::<HashSet<NodeIx>>();

    let counter = 0;
    let mut to_compute = graph_ir_get_to_compute(&mod_g, &mut ready_state, input_nodes_set);

    let mut schedule = Vec::new();

    while !to_compute.is_empty() {
        let mut this_schedule = Vec::new();
        for n in &to_compute {
            let node = mod_g.graph.node_weight(*n).unwrap();
            match &node.node_type {
                Inst(i) => {
                    assert_eq!(i.instance_name, "lut");
                    let lut = i.parameters.get("lut").unwrap();
                    let in_a = i.inputs[0];
                    let in_b = i.inputs[1];
                    let lut_val = lut.parse::<u64>().unwrap();
                    let out = SignalState::Unknown;
                    state.insert(*n, out);
                    let one_schedule = (
                        *nid_to_aid.get(n).unwrap(),
                        *nid_to_aid.get(&in_a).unwrap(),
                        *nid_to_aid.get(&in_b).unwrap(),
                        lut_val,
                    );
                    this_schedule.push(one_schedule);
                }
                GraphIRNodeType::Input => {}
                GraphIRNodeType::Output => {
                    let predecessors: Vec<_> = mod_g
                        .graph
                        .edges_directed(*n, petgraph::Direction::Incoming)
                        .collect();
                    assert_eq!(predecessors.len(), 1);
                    let unique_predecessor = predecessors[0].source();
                }
                _ => panic!("not implemented"),
            };
        }
        schedule.push(this_schedule);
        to_compute = graph_ir_get_to_compute(
            &mod_g,
            &mut ready_state,
            to_compute.clone().into_iter().collect(),
        );
    }

    Ok(schedule)
}

#[pyfunction]
pub fn py_lut_greedy_scheduler(aig_bytes: Vec<u8>) -> Vec<Vec<(usize, usize, usize, u64)>> {
    let mut mod_g_with_map = ModuleGraph::from_lut_asm_bytes(&*aig_bytes);
    let mut mod_g = mod_g_with_map.mod_g;
    let node_ix_map = mod_g_with_map.node_ix_map;
    let schedule = lut_greedy_scheduler(&mut mod_g, node_ix_map).unwrap();
    schedule
}
