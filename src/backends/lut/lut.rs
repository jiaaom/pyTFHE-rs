use crate::backends::aiger::aiger::SignalIx;

pub trait LUTType {
    fn num_inputs(&self) -> usize;
    fn num_outputs(&self) -> usize;
}

#[derive(Debug, Clone)]
pub struct LUT2 {
    lut: (bool, bool, bool, bool),
    i0: SignalIx,
    i1: SignalIx,
}

impl LUTType for LUT2 {
    fn num_inputs(&self) -> usize {
        2
    }

    fn num_outputs(&self) -> usize {
        1
    }
}

pub type LUTGraph<L> = petgraph::graph::Graph<L, ()>;

pub trait LUTGraphGen {
    type LUT: LUTType;
    fn new() -> LUTGraph<Self::LUT>;
    fn from_yosys_json(json: String) -> LUTGraph<Self::LUT>;
}
