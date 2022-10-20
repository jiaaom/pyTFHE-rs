use tree_sitter::{Node, Tree};
use crate::firrtl::error::TraversalError;
use crate::firrtl::ir::{Circuit, Module, Statement, Expression, Type, Port, Direction, ID};
use crate::firrtl::ir::Direction::Input;
use crate::firrtl::ir::Type::UInt;

pub fn traverse_lit(node: Node, source_code: &[u8]) -> Result<u64, TraversalError> {
    Ok(8)
}

pub fn traverse_dir(node: Node, source_code: &[u8]) -> Result<Direction, TraversalError> {
    let node_type = node.kind();
    if node_type == "dir" {
        let dir = node.child(0).unwrap();
        let dir_str = dir.utf8_text(source_code).unwrap();
        match dir_str {
            "input" => Ok(Direction::Input),
            "output" => Ok(Direction::Output),
            _ => Err(TraversalError::new(format!("Expected direction: {}", dir_str), node.start_position().row)),
        }
    } else {
        Err(TraversalError::new(format!("Expected dir, got {}", node_type), node.start_position().row))
    }
}

pub fn traverse_tpe(node: Node, source_code: &[u8]) -> Result<Type, TraversalError> {
    let node_type = node.kind();
    if node_type == "type" {
        let tpe_str = node.child(0).unwrap().utf8_text(source_code).unwrap();
        let width_val = match node.child(1) {
            Some(width) => {
                if (width.kind() != "<") {
                    return Err(TraversalError::new(format!("Expected <, got {}", width.kind()), width.start_position().row));
                }
                let lit = node.child(2).unwrap();
                let lit_val = traverse_lit(lit, source_code)?;
                Some(lit_val)
            },
            _ => None
        };
        match tpe_str {
            "Clock" => Ok(Type::Clock),
            "AsyncReset" => Ok(Type::AsyncReset),
            "Reset" => Ok(Type::Reset),
            "UInt" => Ok(Type::UInt(width_val.unwrap())),
            "SInt" => Ok(Type::SInt(width_val.unwrap())),
            _ => Err(TraversalError::new(format!("Unexpected tpe: {}", tpe_str), node.start_position().row)),
        }
    } else {
        Err(TraversalError::new(format!("Expected type, got {}", node_type), node.start_position().row))
    }
}

pub fn traverse_port(node: Node, source_code: &[u8]) -> Result<Port, TraversalError> {
    let node_type = node.kind();
    if node_type == "port" {
        let dir_node = node.child(0).unwrap();
        let dir = traverse_dir(dir_node, source_code)?;
        let id_node = node.child(1).unwrap();
        let id = id_node.utf8_text(source_code).unwrap().to_string();
        let type_node = node.child(3).unwrap();
        let tpe = traverse_tpe(type_node, source_code)?;
        Ok(Port {
            dir: dir,
            id: id,
            tpe: tpe,
        })
    } else {
        Err(TraversalError::new(format!("Expected port, got {}", node_type), node.start_position().row))
    }
}

pub fn traverse_expr(node: Node, source_code: &[u8]) -> Result<Expression, TraversalError> {
    let node_type = node.kind();
    if node_type == "exp" {
        Ok(Expression::ID(ID::ID("".to_string())))
    } else {
        Err(TraversalError::new(format!("Expected port, got {}", node_type), node.start_position().row))
    }
}

pub fn traverse_statement(node: Node, source_code: &[u8]) -> Result<Statement, TraversalError> {
    let node_type = node.kind();
    if node_type == "simple_stmt" {
        let stmt_node = node.child(0).unwrap();
        let stmt_node_0 = stmt_node.child(0).unwrap();
        let stmt_node_1 = stmt_node.child(1).unwrap();
        let stmt_node_2 = stmt_node.child(2).unwrap();
        let stmt_node_3 = stmt_node.child(3).unwrap();
        println!("stmt_node_0: {}:{}", stmt_node_0.kind(), stmt_node_0.utf8_text(source_code).unwrap());
        println!("stmt_node_1: {}:{}", stmt_node_1.kind(), stmt_node_1.utf8_text(source_code).unwrap());
        println!("stmt_node_2: {}:{}", stmt_node_2.kind(), stmt_node_2.utf8_text(source_code).unwrap());
        println!("stmt_node_3: {}:{}", stmt_node_3.kind(), stmt_node_3.utf8_text(source_code).unwrap());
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
