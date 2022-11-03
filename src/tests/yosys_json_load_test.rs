<<<<<<< HEAD
use crate::frontends::firrtl::ir::Module::Module;
use crate::frontends::yosys::yosys_json::*;
use crate::frontends::yosys::yosys_op_map::yosys_op_map;
use crate::graph_ir::graph_ir::ModuleGraph;
use crate::passes::clean::clean_wires;
use crate::passes::io_map::io_map;
use crate::backends::lut::lut::*;
use crate::backends::lut::lut_graph_gen::*;
use crate::backends::lut::yosys_json::Circuit;
use std::fs;
use std::process::exit;

#[test]
fn yosys_json_load_test() {
    // read from add.aig to string
<<<<<<< HEAD
    let json_str = fs::read_to_string("test_files/Adder.gates.json").expect("Unable to read file");
    let mut lut_graph = ModuleGraph::from_yosys_json(json_str);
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
