use crate::backends::aiger::aiger::SignalIx;
use crate::graph_ir::graph_ir::GraphIRNodeType::Input;
use crate::graph_ir::graph_ir::{ModuleGraph, NodeIx};
use crate::runner::simulate::signal_state::{SignalState, WithBooleanLogic};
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

pub trait RandomInputGen<T, S>
where
    T: Clone + Debug,
    S: Clone + Debug,
    SignalState<S>: WithBooleanLogic,
{
    fn generate_random_input(&self) -> HashMap<T, SignalState<S>>;
}

impl RandomInputGen<NodeIx, bool> for ModuleGraph {
    fn generate_random_input(&self) -> HashMap<NodeIx, SignalState<bool>> {
        let mut input_map: HashMap<NodeIx, SignalState<bool>> = HashMap::new();
        // iterate through all nodes
        for node in self.graph.node_indices() {
            // if node is an input, generate a random value
            let node_weight = self.graph.node_weight(node).unwrap();
            match &node_weight.node_type {
                Input => {
                    input_map.insert(node, SignalState::imm(rand::random()));
                }
                _ => {}
            }
        }
        input_map
    }
}
