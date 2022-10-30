use crate::aiger::aiger::AigInstruction::*;
use crate::aiger::aiger::{AigerGraphGen, SignalIx};
use crate::runner::aig_sim::get_to_compute;
use crate::runner::signal_state::SignalState;
use pyo3::prelude::*;
use std::collections::{HashMap, HashSet};

#[pyfunction]
pub fn greedy_scheduler(aig_bytes: Vec<u8>, batch_size: usize) -> Vec<(SignalIx, SignalIx)> {
    let aig = crate::aiger::aiger::AigerGraph::from_bin(aig_bytes);
    let mut ready_state: HashMap<SignalIx, u8> = HashMap::new();
    let inputs: HashSet<_> = HashSet::from_iter(aig.inputs.clone());

    let mut counter = 0;
    let mut to_compute = get_to_compute(&aig, &mut ready_state, inputs);
    while !to_compute.is_empty() {
        for signal in &to_compute {
            println!("signal: {:?}", signal);
        }
        to_compute = get_to_compute(
            &aig,
            &mut ready_state,
            to_compute.clone().into_iter().collect(),
        );
    }

    Vec::new()
}
