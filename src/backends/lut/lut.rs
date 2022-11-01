use crate::backends::aiger::aiger::SignalIx;

trait LUTType {
    fn num_inputs(&self) -> usize;
    fn num_outputs(&self) -> usize;
}

#[derive(Debug, Clone)]
struct LUT2 {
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

type LUTGraph<L: LUTType> = petgraph::graph::Graph<L, ()>;

trait LUTGraphGen<L: LUTType> {
    fn new() -> Self;
}
