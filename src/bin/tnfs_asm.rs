use clap::{arg, Parser};
use std::fs;

use tnfs::backends::lut::lut_asm_gen::WithConvertToLUTAsm;
use tnfs::backends::lut::lut_map::{lut_map, dff_map};
use tnfs::common::compression::write_compressed;
use tnfs::frontends::yosys::yosys_json::FromYosysJson;
use tnfs::ir::graph_ir::ModuleGraph;
use tnfs::passes::clean::clean_wires;
use tnfs::passes::io_map::io_map;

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


    /// Print Assembly Statistics 
    #[arg(short, long, default_value = "false")]
    verbose: bool,

    /// Input AIGER file
    input: String,
}

fn main() {
    let args = Args::parse();

    let json_str = fs::read_to_string(args.input).expect("Unable to read file");
    let mut mod_g = ModuleGraph::from_yosys_json(json_str);

	dff_map(&mut mod_g).unwrap();
    lut_map(&mut mod_g).unwrap();
    io_map(&mut mod_g).unwrap();
    clean_wires(&mut mod_g).unwrap();

    let asm_bytes = mod_g.to_lut_asm_bytes();
    write_compressed(args.output, asm_bytes).unwrap();
}
