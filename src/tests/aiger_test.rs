use std::fs;
use crate::aiger::aiger::{*};

#[test]
fn test_aiger() {
    // read from add.aig to string
    let aig_str = fs::read_to_string("test_files/add.aig").expect("Unable to read file");
    let aiger = AigerGraph::from_aiger(aig_str);
    println!("{:?}", aiger);
}