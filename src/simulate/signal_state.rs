use std::fmt::Debug;
use std::panic;

#[derive(Debug, Clone)]
pub enum SignalState<S: Clone + Debug> {
    Known { value: S },
    Unknown,
}

pub trait WithBooleanLogic {
    fn and(self, other: Self) -> Self;
    fn not(self) -> Self;
}

impl WithBooleanLogic for SignalState<bool> {
    fn and(self, other: Self) -> Self {
        match (self, other) {
            (SignalState::Known { value: a }, SignalState::Known { value: b }) => {
                SignalState::Known { value: a && b }
            }
            _ => panic!("Cannot perform AND on unknown signal state"),
        }
    }

    fn not(self) -> Self {
        match self {
            SignalState::Known { value } => SignalState::Known { value: !value },
            SignalState::Unknown => panic!("Cannot perform NOT on unknown signal state"),
        }
    }
}
