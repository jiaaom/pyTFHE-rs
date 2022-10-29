use crate::aiger::aiger::SignalIx;
use std::fmt::Debug;
use std::collections::HashMap;
use crate::simulate::signal_state::{SignalState, WithBooleanLogic};

pub fn generate_random_input<S: Clone + Debug>(inputs: Vec<SignalIx>)
                                           -> HashMap<SignalIx, SignalState<S>>
    where
        SignalState<S>: WithBooleanLogic,
{
    let mut input_map: HashMap<SignalIx, SignalState<S>> = HashMap::new();
    for input in inputs {
        input_map.insert(input, SignalState::imm(rand::random()));
    }
    input_map
}