use crate::backends::aiger::aiger_data_structure::AigInstruction::*;
use crate::backends::aiger::aiger_data_structure::{
    AigInstruction, AigerGraph, AigerGraphGen, SignalIx, SignalSource,
};
use crate::runner::simulate::aig_sim::get_to_compute;
use pyo3::prelude::*;
use std::collections::{HashMap, HashSet};

trait Scheduler {
    fn new(aig: &AigerGraph, batch_size: usize, num_workers: usize) -> Self;

    fn schedule(&self) -> Vec<AigInstruction>;
}

pub fn greedy_scheduler(
    aig_bytes: Vec<u8>,
    _batch_size: usize,
) -> Vec<(SignalSource, SignalSource, SignalSource)> {
    let aig = AigerGraph::from_bin(aig_bytes);
    let mut ready_state: HashMap<SignalIx, u8> = HashMap::new();

    for signal in aig.id_map.keys() {
        match aig.id_map.get(signal) {
            Some(AigInstruction::Input) => {
                ready_state.insert(*signal, 0);
            }
            Some(AigInstruction::Latch(_)) => {
                ready_state.insert(*signal, 0);
            }
            Some(AigInstruction::And(_, _)) => {
                ready_state.insert(*signal, 2);
            }
            Some(AigInstruction::Output(_)) => {
                ready_state.insert(*signal, 1);
            }
            _ => panic!("Invalid AIG instruction"),
        };
    }

    let inputs: HashSet<_> = HashSet::from_iter(aig.inputs.clone());

    let mut counter = 0;

    let mut schedule: Vec<(SignalSource, SignalSource, SignalSource)> = Vec::new();

    let mut to_compute = get_to_compute(&aig, &mut ready_state, inputs);
    while !to_compute.is_empty() {
        for signal in &to_compute {
            counter += 1;
            let asm = aig.id_map.get(signal).unwrap();
            match asm {
                And(a, b) => {
                    schedule.push((
                        SignalSource {
                            idx: *signal,
                            invert: false,
                        },
                        *a,
                        *b,
                    ));
                }
                Output(a) => {
                    println!("output: {:?}", a);
                    schedule.push((
                        SignalSource {
                            idx: *signal,
                            invert: false,
                        },
                        *a,
                        SignalSource {
                            idx: 0,
                            invert: true,
                        },
                    ));
                }
                _ => panic!("Unsupported AIG instruction"),
            }
        }
        to_compute = get_to_compute(
            &aig,
            &mut ready_state,
            to_compute.clone().into_iter().collect(),
        );
    }

    println!("Schedule length: {}", counter);

    schedule
}

#[pyfunction]
pub fn py_greedy_scheduler(aig_bytes: Vec<u8>, batch_size: usize) -> Vec<(usize, usize, usize)> {
    let schedule = greedy_scheduler(aig_bytes, batch_size);
    schedule
        .iter()
        .map(|ss| (ss.0.to_usize(), ss.1.to_usize(), ss.2.to_usize()))
        .collect()
}
