use std::any::Any;
use std::collections::HashSet;
use std::fs;
use std::fs::File;
use std::io::Write;
use petgraph::dot::{Config, Dot};
use tree_sitter::{Parser, Language, Tree, Node};
use snfs::firrtl::traverse::{traverse, traverse_circuit};
use snfs::graph_ir::check::weakly_connected_components;
use snfs::graph_ir::infer_type::infer_type;
use snfs::graph_ir::translate::translate_circuit;
use snfs::map::wire_map::wire_map;


fn main() {
    let mut parser = tree_sitter::Parser::new();
    let source_code: String = fs::read_to_string("./test_fir/Adder.lo.fir").unwrap();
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
                wire_map(&mut m);

                let dot_str = format!("{}", Dot::with_config(&m.graph, &[Config::EdgeNoLabel]));
                let dot_file_name = format!("{}.dot", mod_name);
                let mut f = File::create(dot_file_name).unwrap();
                f.write_all(dot_str.as_bytes()).expect("TODO: panic message");
            }
        }
    }
}
