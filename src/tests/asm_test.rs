use crate::backends::aiger::aiger::AigerGraphGen;
use crate::runner::scheduler::greedy_scheduler;
use flate2::read::GzDecoder;
use std::collections::HashMap;
use std::fs;

use crate::backends::lut::lut_asm_gen::WithConvertToLUTAsm;
use crate::backends::lut::lut_map::lut_map;
use crate::common::bimap::BiHashMap;
use crate::common::compression::{read_compressed, write_compressed};
use crate::frontends::yosys::yosys_json::FromYosysJson;
use crate::graph_ir::graph_ir::{ModuleGraph, NodeIx};
use crate::passes::clean::clean_wires;
use crate::passes::io_map::io_map;
use crate::runner::lut_scheduler::lut_greedy_scheduler;
use crate::runner::simulate::fuzzing::RandomInputGen;
use crate::runner::simulate::lut_sim::lut_sim;
use std::io::{Read, Write};

#[test]
fn test_lut_to_bytes() {
    let json_str = fs::read_to_string("test_files/Adder.gates.json").expect("Unable to read file");
    let mut mod_g = ModuleGraph::from_yosys_json(json_str);
    lut_map(&mut mod_g).unwrap();
    io_map(&mut mod_g).unwrap();
    clean_wires(&mut mod_g).unwrap();

    let input_map = mod_g.generate_random_input();
    let asm_bytes = mod_g.to_lut_asm_bytes();
    println!("Bytes: {:?}", asm_bytes);
}

#[test]
fn test_lut_asm_save_load() {
    let json_str = fs::read_to_string("test_files/Adder.gates.json").expect("Unable to read file");
    let mut mod_g = ModuleGraph::from_yosys_json(json_str);
    lut_map(&mut mod_g).unwrap();
    io_map(&mut mod_g).unwrap();
    clean_wires(&mut mod_g).unwrap();

    let input_map = mod_g.generate_random_input();
    let asm_bytes = mod_g.to_lut_asm_bytes();

    println!("{:?}", mod_g.graph);

    write_compressed("test_files/Adder.lut_asm".to_string(), asm_bytes).unwrap();
    let loaded_asm_bytes = read_compressed("test_files/Adder.lut_asm".to_string()).unwrap();

    let mut mod_g_ix_map = ModuleGraph::from_lut_asm_bytes(&*loaded_asm_bytes);
    let mut mod_g2 = mod_g_ix_map.mod_g;
    println!("Mod Graph: {:?}", mod_g2.graph);
    let dot = mod_g2.to_dot();
    // save dot to file
    let input_map = mod_g2.generate_random_input();
    let states = lut_sim(&mut mod_g2, input_map).unwrap();
    println!("states: {:?}", states);
}

#[test]
fn test_compression() {
    let mut random_bytes = Vec::new();
    for i in 0..1000 {
        random_bytes.push(rand::random::<u8>());
    }

    let fname = "test_files/random_bytes".to_string();
    write_compressed(fname.clone(), random_bytes.clone()).unwrap();
    let mut read_bytes = read_compressed(fname).unwrap();
    assert_eq!(random_bytes, read_bytes);
}
