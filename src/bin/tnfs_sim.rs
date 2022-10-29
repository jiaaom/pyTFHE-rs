use std::fs;
use std::process::exit;
use std::time::Instant;
use tnfs::aiger::aiger::{AigerGraph, AigerGraphGen};
use clap::{arg, Parser};
use tnfs::simulate::aig_sim::aig_simulate;
use tnfs::simulate::fuzzing::generate_random_input;

/// TNFS Simulator for Plaintext Simulation on TNFS Binary
#[derive(Parser, Debug)]
#[command(author = "EntropyXu", version, about, long_about = None)]
struct Args {
    /// Input AIGER file
    input: String,
}


fn main() {
    let args = Args::parse();

    let aig_str = fs::read_to_string(args.input.clone()).expect(format!("Unable to read input file {}", args.input).as_str());
    let aiger = AigerGraph::from_aiger(aig_str);
    println!("Simulating AIGER file {:?}", aiger.config);
    let rand_inputs = generate_random_input(aiger.inputs.clone());
    println!("Random Inputs: {:?}", rand_inputs);

    // start simulate
    let now = Instant::now();
    let out = aig_simulate(aiger, rand_inputs);
    let elapsed = now.elapsed();
    println!("Elapsed: {:.2?}", elapsed);
    // println!("Outputs: {:?}", out);
}
