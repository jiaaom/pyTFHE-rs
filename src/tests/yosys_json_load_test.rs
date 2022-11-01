use crate::backends::lut::lut::*;
use crate::backends::lut::lut_graph_gen::*;
use std::fs;

#[test]
fn yosys_json_load_test() {
    // read from add.aig to string
    let json_str = fs::read_to_string("test_files/add.json").expect("Unable to read file");
    let lut_graph = LUTGraph::<LUT2>::from_yosys_json(json_str);
    println!("lut_graph: {:?}", lut_graph);
}
