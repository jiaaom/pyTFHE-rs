use crate::backends::aiger::aiger::AigerGraphGen;
use crate::runner::scheduler::greedy_scheduler;
use flate2::read::GzDecoder;
use std::collections::HashMap;
use std::fs;

use crate::backends::lut::lut_asm_gen::WithConvertToLUTAsm;
use crate::backends::lut::lut_map::lut_map;
use crate::common::bimap::BiHashMap;
use crate::common::compression::read_compressed;
use crate::frontends::yosys::yosys_json::FromYosysJson;
use crate::graph_ir::graph_ir::{ModuleGraph, NodeIx};
use crate::passes::clean::clean_wires;
use crate::passes::io_map::io_map;
use crate::runner::lut_scheduler::{lut_greedy_scheduler, py_lut_greedy_scheduler};
use crate::runner::simulate::fuzzing::RandomInputGen;
use crate::runner::simulate::lut_sim::lut_sim;
use std::io::Read;

#[test]
fn test_scheduler() {
    // read MNIST to bytes
    let asm_bytes = std::fs::read("Perceptron").expect("Unable to read file");
    // read from add.aig to string
    let mut gz_dec = GzDecoder::new(&*asm_bytes);
    let mut decompressed_bytes: Vec<u8> = Vec::new();
    gz_dec.read_to_end(&mut decompressed_bytes).unwrap();

    println!("Start Scheduling");
    let schedule = greedy_scheduler(decompressed_bytes, 1);
    println!("Schedule: {:?}", schedule.get(0));
}

#[test]
fn test_lut_scheduler() {
    let json_str = fs::read_to_string("test_files/Adder.gates.json").expect("Unable to read file");
    let mut mod_g = ModuleGraph::from_yosys_json(json_str);
    lut_map(&mut mod_g).unwrap();
    io_map(&mut mod_g).unwrap();
    clean_wires(&mut mod_g).unwrap();

    let input_map = mod_g.generate_random_input();
    let mut dummy_node_id_map: BiHashMap<NodeIx, usize> = BiHashMap::new();
    for nid in mod_g.graph.node_indices() {
        dummy_node_id_map.insert(nid, nid.index());
    }
    println!("{:?}", dummy_node_id_map);
    let schedule = lut_greedy_scheduler(&mut mod_g, dummy_node_id_map);
    println!("Schedule: {:?}", schedule);
}

#[test]
fn test_python_lut_scheduler() {
    let loaded_asm_bytes = read_compressed("test_files/Adder.lut_asm".to_string()).unwrap();

    // let mut mod_g_ix_map = ModuleGraph::from_lut_asm_bytes(&*loaded_asm_bytes);
    // let mut mod_g_with_map = mod_g_ix_map.mod_g;
    // let mut mod_g = mod_g_with_map;
    // let map = mod_g_ix_map.node_ix_map;
    let schedule = py_lut_greedy_scheduler(loaded_asm_bytes);
    println!("Schedule: {:?}", schedule);
}
