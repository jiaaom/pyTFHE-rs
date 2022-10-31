use crate::aiger::aiger::{AigerGraph, AigerGraphGen};
use crate::runner::scheduler::greedy_scheduler;
use flate2::read::{GzDecoder, GzEncoder};
use flate2::Compression;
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
