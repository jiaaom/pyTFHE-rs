use crate::backends::lut::lut::*;
use crate::backends::lut::lut_graph_gen::*;
use crate::backends::lut::yosys_json::Circuit;
use std::fs;

#[test]
fn yosys_json_load_test() {
    // read from add.aig to string
    let json_str = fs::read_to_string("test_files/Adder.lut.json").expect("Unable to read file");
    let p: Circuit = serde_json::from_str(&json_str).unwrap();
    // let lut_graph = LUTGraph::<LUT2>::from_yosys_json(json_str);
    // println!("lut_graph: {:?}", lut_graph);
    println!("p: {:#?}", p);
}
