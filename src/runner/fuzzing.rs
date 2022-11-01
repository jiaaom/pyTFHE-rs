use crate::backends::aiger::aiger::SignalIx;
use crate::runner::signal_state::{SignalState, WithBooleanLogic};
use std::collections::HashMap;
use std::fmt::Debug;

pub fn generate_random_input<S: Clone + Debug>(
    inputs: Vec<SignalIx>,
) -> HashMap<SignalIx, SignalState<S>>
where
    SignalState<S>: WithBooleanLogic,
{
    let mut input_map: HashMap<SignalIx, SignalState<S>> = HashMap::new();
    for input in inputs {
        input_map.insert(input, SignalState::imm(rand::random()));
    }
    input_map
}
