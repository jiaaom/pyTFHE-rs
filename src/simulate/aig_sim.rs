use crate::aiger::aiger::*;
use std::borrow::Borrow;
use std::collections::{HashMap, HashSet};
use std::fmt::Debug;

use crate::simulate::signal_state::{SignalState, WithBooleanLogic};
use petgraph::visit::EdgeRef;

pub fn aig_simulate<S: Clone + Debug>(
    aig: AigerGraph,
    inputs: HashMap<SignalIx, SignalState<S>>,
) -> HashMap<SignalIx, SignalState<S>>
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

    fn get_to_compute(
        aig: &AigerGraph,
        ready_state: &mut HashMap<SignalIx, u8>,
        to_fire_nodes: HashSet<SignalIx>,
    ) -> Vec<SignalIx> {
        // println!("to_fire_nodes: {:?}", to_fire_nodes);
        let mut successors: HashSet<SignalIx> = HashSet::new();
        // traverse all successors
        for signal in to_fire_nodes {
            let node = aig.id_to_node.get(&signal).unwrap();
            for succ in aig
                .graph
                .edges_directed(*node, petgraph::Direction::Outgoing)
            {
                // println!("succ: {:?}", succ);
                let succ_node = succ.target();
                let succ_signal = aig.id_to_node.get_rev(&succ_node).unwrap();
                successors.insert(*succ_signal);
                let not_ready_count = ready_state.get_mut(succ_signal).unwrap();
                *not_ready_count -= 1;
            }
        }

        let mut to_compute: Vec<SignalIx> = vec![];
        for signal in successors {
            let _not_ready_num = ready_state.get(&signal).unwrap();
            if ready_state.get(&signal).unwrap() == &0 {
                to_compute.push(signal);
            }
        }

        to_compute
    }

    let mut counter = 0;
    let mut to_compute = get_to_compute(&aig, &mut ready_state, inputs.keys().cloned().collect());
    while !to_compute.is_empty() {
        for signal in &to_compute {
            counter += 1;
            let asm = aig.id_map.get(&signal).unwrap();
            match asm {
                AigInstruction::And(a, _b) => {
                    // println!("{} <- a: {:?}, b: {:?}", signal, a.idx.clone(), b.idx.clone());
                    let a_state = state.get(a.idx.borrow()).unwrap().clone();
                    let b_state = state.get(a.idx.borrow()).unwrap().clone();
                    let new_state = a_state.and(b_state);
                    state.insert(*signal, new_state);
                }
                AigInstruction::Output(a) => {
                    let a_state = state.get(a.idx.borrow()).unwrap().clone();
                    state.insert(*signal, a_state.clone());
                }
                _ => panic!("Invalid AIG instruction"),
            }
        }
        to_compute = get_to_compute(
            &aig,
            &mut ready_state,
            to_compute.clone().into_iter().collect(),
        );
    }

    // println!("State: {:?}", state);
    println!("Counter: {}", counter);
    state
}
