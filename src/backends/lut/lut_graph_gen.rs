use crate::backends::lut::lut::*;

impl LUTGraphGen for LUTGraph<LUT2> {
    type LUT = LUT2;

    fn new() -> Self {
        LUTGraph::new()
    }

    fn from_yosys_json(json_str: String) -> Self {
        LUTGraph::new()
    }
}
