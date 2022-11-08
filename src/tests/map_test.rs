use crate::frontends::firrtl::traverse::traverse;

use crate::backends::lut::lut_map::lut_map;
use crate::frontends::yosys::yosys_json::FromYosysJson;
use crate::ir::graph_ir::ModuleGraph;
use crate::ir::infer_type::infer_type;
use crate::ir::translate::translate_circuit;
use crate::passes::clean::clean_wires;
use crate::passes::connection_map::{connection_map, remove_wires};
use crate::passes::io_map::io_map;
use crate::passes::op_map::op_map;
use crate::passes::unary::stochastic_bitstream_map::stochastic_bitstream_map;
use crate::passes::unary::to_unary::to_unary;
use crate::passes::wire_map::wire_map;
use petgraph::dot::{Config, Dot};
use std::fs;
use std::fs::File;
use std::io::Write;

#[test]
fn test_map() {
    let mut parser = tree_sitter::Parser::new();
    let source_code: String = fs::read_to_string("./test_files/Adder.lo.fir").unwrap();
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

                let dot_str = format!("{}", Dot::with_config(&m.graph, &[Config::EdgeNoLabel]));
                let dot_file_name = format!("{}.dot", mod_name);
                let mut f = File::create(dot_file_name).unwrap();
                f.write_all(dot_str.as_bytes())
                    .expect("TODO: panic message");
            }
        }
    }
}

#[test]
fn lut_map_test() {
    // read from add.aig to string
    let json_str = fs::read_to_string("test_files/Adder.gates.json").expect("Unable to read file");
    let mut mod_g = ModuleGraph::from_yosys_json(json_str);
    lut_map(&mut mod_g).unwrap();
    io_map(&mut mod_g).unwrap();
    clean_wires(&mut mod_g).unwrap();
    let dot = mod_g.to_dot();
    // write to file
    fs::write("test_files/Adder.lut.dot", dot).expect("Unable to write file");
}

#[ignore]
#[test]
fn bitstream_map_test() {
    let mut parser = tree_sitter::Parser::new();
    let source_code: String = fs::read_to_string("./test_files/Mul.lo.fir").unwrap();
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
                to_unary(&mut m).unwrap();
                // stochastic_bitstream_map(&mut m).unwrap();

                let dot_str = format!("{}", Dot::with_config(&m.graph, &[Config::EdgeNoLabel]));
                let dot_file_name = format!("{}.dot", mod_name);
                let mut f = File::create(dot_file_name).unwrap();
                f.write_all(dot_str.as_bytes())
                    .expect("TODO: panic message");
            }
        }
    }
}
