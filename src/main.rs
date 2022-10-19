use std::fs;
use tree_sitter::{Parser, Language, Tree, Node};


fn traverse_tree(tree: Tree) {
    fn traverse_node(node: Node) {
        // Iterate through the node's children
        let mut cursor = node.walk();
        for child in node.children(&mut cursor) {
            // Print the child's type
            println!("{}", child.kind());
            let text = child.utf8_text().unwrap();
            // Recurse into the child
            traverse_node(child);
        }
    }

    traverse_node(tree.root_node())
}

fn main() {
    let mut parser = tree_sitter::Parser::new();
    let source_code: String = fs::read_to_string("add.fir").unwrap();
    parser
        .set_language(tree_sitter_firrtl::language())
        .expect("Error loading firrtl language");
    let tree = parser.parse(source_code, None).unwrap();
    let root_node = tree.root_node();

    traverse_tree(tree);
}
