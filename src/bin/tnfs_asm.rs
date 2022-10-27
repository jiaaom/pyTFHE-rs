use std::fs;
use clap::Parser;
use tnfs::aiger::aiger::{AigerGraph, AigerGraphGen};

/// TNFS Assembler that turns an Aiger file into a TNFS binary
#[derive(Parser, Debug)]
#[command(author="EntropyXu", version, about, long_about = None)]
struct Args {
    /// Output binary filename
    #[arg(short, default_value = "t.out")]
    output: String,

    /// Enable Yosys Latch Format Fix
    #[arg(short, long)]
    yosys: bool,

    /// Input AIGER file
    input: String,
}

fn main() {
    let args = Args::parse();

    let aig_str = fs::read_to_string(args.input.clone()).expect(format!("Unable to read input file {}", args.input).as_str());
    let aiger = AigerGraph::from_aiger(aig_str);
    let bin = aiger.to_bin();

    std::fs::write(args.output.clone(), bin).expect(format!("Unable to create file {}", args.output).as_str());
}