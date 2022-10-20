use tree_sitter::{Node, Tree};
use crate::firrtl::error::TraversalError;
use crate::firrtl::ir::{Circuit, Module, Statement, Expression, Type, Port, Direction, ID};
use crate::firrtl::ir::Direction::Input;
use crate::firrtl::ir::Type::UInt;


pub fn traverse_port(node: Node, source_code: &[u8]) -> Result<Port, TraversalError> {
    let node_type = node.kind();
    if node_type == "port" {
        Ok(Port {
            dir: Input,
            id: "".to_string(),
            tpe: UInt(0),
        })
    } else {
        Err(TraversalError::new(format!("Expected port, got {}", node_type), node.start_position().row))
    }
}

pub fn traverse_statement(node: Node, source_code: &[u8]) -> Result<Statement, TraversalError> {
    let node_type = node.kind();
    if node_type == "simple_stmt" {
        Ok(Statement::Connect {
            sink: ID::ID("".to_string()),
            source: Expression::IntLit {
                val: vec![0],
                width: 0,
            },
            info: "".to_string(),
        })
    } else {
        Err(TraversalError::new(format!("Expected simple_stmt, got {}", node_type), node.start_position().row))
    }
}

pub fn traverse_module(node: Node, source_code: &[u8]) -> Result<Module, TraversalError> {
    let node_type = node.kind();
    if node_type == "module" {
        let module_name_node = node.child(1).unwrap();
        let module_name = module_name_node.utf8_text(source_code)?;
        let mut cursor = node.walk();
        let port_nodes = node.children(&mut cursor).filter(|n| n.kind() == "port");
        let ports = port_nodes.map(|port_node| traverse_port(port_node, source_code)).collect::<Result<Vec<Port>, TraversalError>>()?;
        let stmt_nodes = node.children(&mut cursor).filter(|n| n.kind() == "simple_stmt");
        let stmts = stmt_nodes.map(|stmt_node| traverse_statement(stmt_node, source_code)).collect::<Result<Vec<Statement>, TraversalError>>()?;
        println!("{:?}", stmts);

        Ok(Module::Module {
            id: module_name.to_string(),
            ports: ports,
            statements: stmts,
        })
    } else {
        Err(TraversalError::new(format!("Expected module, got {}", node_type), node.start_position().row))
    }
}

pub fn traverse_circuit(node: Node, source_code: &[u8]) -> Result<Circuit, TraversalError> {
    let node_type = node.kind();
    let node_text = node.utf8_text(source_code)?;
    match node_type {
        "circuit" => {
            let circuit_name_node = node.child(1).unwrap();
            let circuit_name = circuit_name_node.utf8_text(source_code)?;
            let mut cursor = node.walk();
            let module_nodes = node.children(&mut cursor).skip(3);
            let modules = module_nodes.map(|node| traverse_module(node, source_code)).collect::<Result<Vec<Module>, TraversalError>>()?;
            Ok(Circuit {
                main: circuit_name.to_string(),
                modules: modules,
            })
        }
        _ => Err(TraversalError::new(format!("Unexpected node type: {}", node_type), node.start_position().row)),
    }
}

pub fn traverse(tree: Tree, source_code: &[u8]) -> Result<Circuit, TraversalError> {
    let root_node = tree.root_node();
    let child_count = root_node.child_count();
    if child_count == usize::from(0 | child_count > 1) {
        let err_msg = format!("Unexpected number of children: {}", child_count);
        return Err(TraversalError::new(err_msg, root_node.start_position().row));
    }
    let child = root_node.child(0).unwrap();
    traverse_circuit(child, source_code)
}
