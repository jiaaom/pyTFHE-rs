use crate::frontends::yosys::rtlil::Circuit;
use crate::frontends::yosys::yosys_json::*;
use crate::frontends::yosys::yosys_op_map::yosys_op_map;
use crate::passes::io_map::io_map;
use crate::translate::graph_ir::ModuleGraph;
use std::fs;

#[test]
fn yosys_json_load_test() {
    // read from add.aig to string
    let json_str = fs::read_to_string("test_files/Adder.gates.json").expect("Unable to read file");
    let lut_graph = ModuleGraph::from_yosys_json(json_str);
    let dot = lut_graph.to_dot();
    // write to file
    fs::write("test_files/Adder.lut.dot", dot).expect("Unable to write file");
}

#[test]
fn yosys_op_pass() {
    // read from add.aig to string
    let json_str = fs::read_to_string("test_files/Adder.gates.json").expect("Unable to read file");
    let mut mod_g = ModuleGraph::from_yosys_json(json_str);
    yosys_op_map(&mut mod_g).unwrap();
    io_map(&mut mod_g).unwrap();
    let dot = mod_g.to_dot();
    // write to file
    fs::write("test_files/Adder.lut.dot", dot).expect("Unable to write file");
    let json_str = fs::read_to_string("test_files/Adder.lut.json").expect("Unable to read file");
    let p: Circuit = serde_json::from_str(&json_str).unwrap();
    // let lut_graph = LUTGraph::<LUT2>::from_yosys_json(json_str);
    // println!("lut_graph: {:?}", lut_graph);
    println!("p: {:#?}", p);
}
