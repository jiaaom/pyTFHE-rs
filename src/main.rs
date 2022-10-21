use std::any::Any;
use std::collections::HashSet;
use std::fs;
use tree_sitter::{Parser, Language, Tree, Node};
use snfs::firrtl::traverse::{traverse, traverse_circuit};
use snfs::graph_ir::translate::translate_circuit;


fn main() {
    let mut parser = tree_sitter::Parser::new();
    let source_code: String = fs::read_to_string("test_fir/Adder.lo.fir").unwrap();
    parser
        .set_language(tree_sitter_firrtl::language())
        .expect("Error loading firrtl language");
    let tree = parser.parse(&source_code, None).unwrap();
    let root_node = tree.root_node();

    // println!("{}", root_node.to_sexp());
    let circuit = traverse(tree, source_code.as_bytes()).unwrap();
    // println!("{:#?}", circuit);
    let g = translate_circuit(circuit);
    for m in g {
        println!("{:#?}", m);
    }
}
