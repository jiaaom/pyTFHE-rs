use clap::Parser;
use flate2::read::GzDecoder;
use std::io::Read;
use tnfs::backends::lut::lut_asm_gen::WithConvertToLUTAsm;
use tnfs::ir::graph_ir::ModuleGraph;
use tnfs::runner::simulate::fuzzing::RandomInputGen;
use tnfs::runner::simulate::lut_sim::lut_sim;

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

    let mod_g_ix_map = ModuleGraph::from_lut_asm_bytes(&*decompressed_bytes);
    let mut mod_g = mod_g_ix_map.mod_g;
    let input_map = mod_g.generate_random_input();
    let state = lut_sim(&mut mod_g, input_map).unwrap();

    println!("State: {:?}", state);
}
