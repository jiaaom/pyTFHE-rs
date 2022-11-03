use crate::backends::aiger::aiger_data_structure::{AigerGraph, AigerGraphGen};
use std::fs;

#[test]
fn test_aiger() {
    // read from add.aig to string
    let aig_str = fs::read_to_string("test_files/add.aig").expect("Unable to read file");
    let aiger = AigerGraph::from_aiger(aig_str);
    let bin = aiger.to_bin();
    // iterate bin as 16 bytes groups
    for i in 0..bin.len() / 16 {
        let mut inst_bin = vec![];
        for j in 0..16 {
            inst_bin.push(bin[i * 16 + j]);
        }
        print!("{}\t|\t", i);
        for x in inst_bin {
            print!("{:02X?}", x);
        }
        println!();
    }
}

#[test]
fn test_save_load_bin() {
    // read from add.aig to string
    let aig_str = fs::read_to_string("test_files/add.aig").expect("Unable to read file");
    let aiger = AigerGraph::from_aiger(aig_str);
    println!("aiger: {:?}", aiger);
    let bin = aiger.to_bin();
    println!("bin len: {}", bin.len());
    let aiger2 = AigerGraph::from_bin(bin.clone());
    let _aiger2_bin = aiger2.to_bin();
}

#[test]
fn test_dot_output() {
    // read from add.aig to string
    let aig_str = fs::read_to_string("test_files/add.aig").expect("Unable to read file");
    let aiger = AigerGraph::from_aiger(aig_str);
    let dot = aiger.to_dot();
    // write to file
    fs::write("test_files/add.dot", dot).expect("Unable to write file");
}
