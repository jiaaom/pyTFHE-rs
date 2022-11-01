use crate::backends::lut::lut::*;

impl LUTGraphGen for LUTGraph<LUT2> {
    type LUT = LUT2;

    fn new() -> Self {
        LUTGraph::new()
    }

    fn from_yosys_json(json_str: String) -> Self {
        let json: serde_json::Value = serde_json::from_str(&json_str).unwrap();
        println!("json: {:?}", json);
        LUTGraph::new()
    }
}
