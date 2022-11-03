use clap::Parser;
use flate2::read::GzDecoder;
use std::io::Read;
use std::time::Instant;
use tnfs::backends::aiger::aiger_data_structure::{AigerGraph, AigerGraphGen};
use tnfs::runner::simulate::aig_sim::aig_simulate;
use tnfs::runner::simulate::fuzzing::generate_random_input;

/// TNFS Simulator for Plaintext Simulation on TNFS Binary
#[derive(Parser, Debug)]
#[command(author = "EntropyXu", version, about, long_about = None)]
struct Args {
    /// Input AIGER file
    input: String,

    #[arg(short, long)]
    compress: bool,
}

fn main() {
    let args = Args::parse();

    let asm_bytes = std::fs::read(args.input).expect("Unable to read file");
    let mut gz_dec = GzDecoder::new(&*asm_bytes);
    let mut decompressed_bytes: Vec<u8> = Vec::new();
    if args.compress {
        gz_dec.read_to_end(&mut decompressed_bytes).unwrap();
    } else {
        decompressed_bytes = asm_bytes;
    }

    let aiger = AigerGraph::from_bin(decompressed_bytes);
    println!("Simulating AIGER file {:?}", aiger.config);
    let rand_inputs = generate_random_input(aiger.inputs.clone());

    // start runner
    let now = Instant::now();
    let _out = aig_simulate(aiger, rand_inputs);
    let elapsed = now.elapsed();
    println!("Elapsed: {:.2?}", elapsed);
}
