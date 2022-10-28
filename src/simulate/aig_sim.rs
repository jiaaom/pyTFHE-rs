use std::borrow::Borrow;
use crate::aiger::aiger::*;
use std::collections::{HashMap, HashSet};
use std::fmt::Debug;
use std::ops::Sub;
use petgraph::visit::EdgeRef;
use crate::simulate::signal_state::{SignalState, WithBooleanLogic};

pub fn aig_simulate<S: Clone + Debug>(aig: AigerGraph, inputs: HashMap<SignalIx, SignalState<S>>) -> HashMap<SignalIx, SignalState<S>>
where
    SignalState<S>: WithBooleanLogic,
{
    let mut state: HashMap<SignalIx, SignalState<S>> = HashMap::new();
    let mut ready_state: HashMap<SignalIx, u8> = HashMap::new();
    for signal in aig.id_map.keys() {
        state.insert(signal.clone(), SignalState::Unknown);
        match aig.id_map.get(signal) {
            Some(AigInstruction::Input) => {
                ready_state.insert(signal.clone(), 0);
            }
            Some(AigInstruction::Latch(_)) => {
                ready_state.insert(signal.clone(), 0);
            }
            Some(AigInstruction::And(_, _)) => {
                ready_state.insert(signal.clone(), 2);
            }
            Some(AigInstruction::Output(_)) => {
                ready_state.insert(signal.clone(), 1);
            }
            _ => panic!("Invalid AIG instruction"),
        };
    }
    for (signal, value) in &inputs {
        state.insert(*signal, value.clone());
    }

    fn get_to_compute(aig: &AigerGraph, mut ready_state: HashMap<SignalIx, u8>, to_fire_nodes: HashSet<SignalIx>) -> Vec<SignalIx> {
        let mut successors: HashSet<SignalIx> = HashSet::new();
        // traverse all successors
        for signal in to_fire_nodes {
            let node = aig.id_to_node.get(&signal).unwrap();
            for succ in aig.graph.edges_directed(*node, petgraph::Direction::Outgoing) {
                let succ_node = succ.target();
                let succ_signal = aig.node_to_id.get(&succ_node).unwrap();
                successors.insert(*succ_signal);
                ready_state.get_mut(succ_signal).unwrap().sub(1);
            }
        }

        let mut to_compute: Vec<SignalIx> = vec![];
        for signal in successors {
            if ready_state.get(&signal).unwrap() == &0 {
                to_compute.push(signal);
            }
        }

        to_compute
    }

    let to_compute = get_to_compute(&aig, ready_state.clone(), inputs.keys().cloned().collect());
    while to_compute.len() > 0 {
        for signal in to_compute {
            let asm = aig.id_map.get(&signal).unwrap();
            match asm {
                AigInstruction::And(a, b) => {
                    let a_state = state.get(a.idx.borrow()).unwrap();
                    let b_state = state.get(a.idx.borrow()).unwrap();
                    let new_state = a_state.and(b_state.clone());
                    state.insert(signal, new_state);
                }
                AigInstruction::Output(a) => {
                    let a_state = state.get(a).unwrap();
                    state.insert(signal, a_state.clone());
                }
                _ => panic!("Invalid AIG instruction"),
            }
        }
        let to_compute = get_to_compute(&aig, ready_state.clone(), to_compute.into_iter().collect());
    }

    todo!()
}
