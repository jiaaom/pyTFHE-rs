use clap::builder::Str;
use clap::Parser;
use petgraph::dot::{Config, Dot};
use std::env::args;
use std::fs;
use std::fs::File;
use std::io::Write;
use std::process::exit;
use tnfs::aiger::aig_map::aig_map;
use tnfs::aiger::aiger::AigerGraphGen;
use tnfs::firrtl::traverse::traverse;
use tnfs::graph_ir::infer_type::infer_type;
use tnfs::graph_ir::translate::translate_circuit;
use tnfs::map::clean::clean_wires;
use tnfs::map::connection_map::{connection_map, remove_wires};
use tnfs::map::io_map::io_map;
use tnfs::map::op_map::op_map;
use tnfs::map::wire_map::wire_map;

/// TNFS Logic Synthesizer
#[derive(Parser, Debug)]
#[command(author = "EntropyXu", version, about, long_about = None)]
struct Args {
    /// Input AIGER file
    input: String,

    /// which stage to output
    x: Option<String>,

    /// Output base name
    #[arg(short, default_value = None)]
    output: Option<String>,
}

fn main() {
    let args = Args::parse();

    let mut parser = tree_sitter::Parser::new();
    let source_code: String = fs::read_to_string(args.input).unwrap();
    parser
        .set_language(tree_sitter_firrtl::language())
        .expect("Error loading firrtl language");
    let tree = parser.parse(&source_code, None).unwrap();

    let circuit = traverse(tree, source_code.as_bytes()).unwrap();
    let g = translate_circuit(circuit);
    for m in g {
        match m {
            Err(e) => println!("Error: {}", e),
            _ => {
                let mut m = m.unwrap();
                let mod_name = m.module_name.clone();
                infer_type(&mut m).unwrap();
                remove_wires(&mut m);
                connection_map(&mut m);
                wire_map(&mut m).unwrap();
                op_map(&mut m).unwrap();
                io_map(&mut m).unwrap();
                clean_wires(&mut m).unwrap();
                let dot_str = m.to_dot();
                let dot_file_name = format!("{}.dot", mod_name);
                let mut f = File::create(dot_file_name).unwrap();
                f.write_all(dot_str.as_bytes())
                    .expect("TODO: panic message");

                let aig = aig_map(&mut m).unwrap();

                let aig_dot_str = aig.to_dot();
                let aig_dot_file_name = format!("{}_aig.dot", mod_name);
                let mut f_aig = File::create(aig_dot_file_name).unwrap();
                f_aig
                    .write_all(aig_dot_str.as_bytes())
                    .expect("TODO: panic message");
            }
        }
    }
}
