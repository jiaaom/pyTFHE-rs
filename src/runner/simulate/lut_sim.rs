use crate::backends::aiger::aiger::{AigerGraph, SignalIx};
use crate::error::SimulationError;
use crate::graph_ir::graph_ir::GraphIRNodeType::{Inst, Op};
use crate::graph_ir::graph_ir::{GraphIRNodeType, Instance, ModuleGraph, NodeIx};
use crate::runner::simulate::aig_sim::get_to_compute;
use crate::runner::simulate::signal_state::SignalState;
use petgraph::visit::EdgeRef;
use std::collections::{HashMap, HashSet};
use std::os::linux::raw::stat;

pub fn graph_ir_get_to_compute(
    aig: &ModuleGraph,
    ready_state: &mut HashMap<NodeIx, u8>,
    to_fire_nodes: HashSet<NodeIx>,
) -> Vec<NodeIx> {
    // println!("to_fire_nodes: {:?}", to_fire_nodes);
    let mut successors: HashSet<NodeIx> = HashSet::new();
    // traverse all successors
    for signal in to_fire_nodes {
        for succ in aig
            .graph
            .edges_directed(signal, petgraph::Direction::Outgoing)
        {
            let succ_node = succ.target();
            // println!("succ: {:?}", succ);
            successors.insert(succ_node);
            let not_ready_count = ready_state.get_mut(&succ_node).unwrap();
            *not_ready_count -= 1;
        }
    }

    let mut to_compute: Vec<NodeIx> = vec![];
    for signal in successors {
        if ready_state.get(&signal).unwrap() == &0 {
            to_compute.push(signal);
        }
    }

    to_compute
}

fn lookup(in_a: SignalState<bool>, in_b: SignalState<bool>, lut: u64) -> SignalState<bool> {
    let o00: bool = (lut >> 3) != 0;
    let o01 = (lut >> 2) != 0;
    let o10 = (lut >> 1) != 0;
    let o11 = (lut >> 0) != 0;
    match (in_a, in_b) {
        (SignalState::Known { value: a }, SignalState::Known { value: b }) => {
            if a && b {
                SignalState::Known { value: o11 }
            } else if a && !b {
                SignalState::Known { value: o10 }
            } else if !a && b {
                SignalState::Known { value: o01 }
            } else {
                SignalState::Known { value: o00 }
            }
        }
        _ => SignalState::Unknown,
    }
}

pub fn lut_sim(
    mod_g: &mut ModuleGraph,
    input_states: HashMap<NodeIx, SignalState<bool>>,
) -> Result<HashMap<NodeIx, SignalState<bool>>, SimulationError> {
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
    for (signal, val) in &input_states {
        state.insert(*signal, *val);
    }

    let counter = 0;
    let mut to_compute = graph_ir_get_to_compute(
        &mod_g,
        &mut ready_state,
        input_states.keys().cloned().collect(),
    );

    while !to_compute.is_empty() {
        for n in &to_compute {
            let node = mod_g.graph.node_weight(*n).unwrap();
            match &node.node_type {
                Inst(i) => {
                    assert_eq!(i.instance_name, "lut");
                    let lut = i.parameters.get("lut").unwrap();
                    let in_a = i.inputs[0];
                    let in_b = i.inputs[1];
                    let lut_val = lut.parse::<u64>().unwrap();
                    let out = lookup(state[&in_a], state[&in_b], lut_val);
                    state.insert(*n, out);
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
        to_compute = graph_ir_get_to_compute(
            &mod_g,
            &mut ready_state,
            to_compute.clone().into_iter().collect(),
        );
    }
    Ok(state)
}
