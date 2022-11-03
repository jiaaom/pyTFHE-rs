use crate::error::TraversalError;
use crate::frontends::firrtl::ir::Expression::*;
use crate::frontends::firrtl::ir::Type::*;
use crate::frontends::firrtl::ir::{
    Circuit, Direction, Expression, Module, Port, Statement, Type, ID,
};
use crate::frontends::firrtl::op::PrimOp::*;
use num::bigint::BigInt;
use tree_sitter::{Node, Tree};

pub fn print_node(base_name: &str, node: Node, source: &[u8]) {
    println!(
        "{} :{}({})",
        base_name,
        node.kind(),
        node.utf8_text(source).unwrap()
    );
}

pub fn print_all_children(base_name: &str, node: Node, source: &[u8]) {
    let mut cursor = node.walk();
    for (i, child) in node.children(&mut cursor).enumerate() {
        print_node(&format!("{}_{}", base_name, i), child, source);
    }
}

pub fn traverse_width(node: Node, source_code: &[u8]) -> Result<u64, TraversalError> {
    let width_str = node.utf8_text(source_code).unwrap();
    match width_str.parse::<u64>() {
        Ok(width) => Ok(width),
        Err(_) => Err(TraversalError::new(
            "Could not parse width".to_string(),
            node.start_position().row,
        )),
    }
}

pub fn traverse_dir(node: Node, source_code: &[u8]) -> Result<Direction, TraversalError> {
    let node_type = node.kind();
    if node_type == "dir" {
        let dir = node.child(0).unwrap();
        let dir_str = dir.utf8_text(source_code).unwrap();
        match dir_str {
            "input" => Ok(Direction::Input),
            "output" => Ok(Direction::Output),
            _ => Err(TraversalError::new(
                format!("Expected direction: {}", dir_str),
                node.start_position().row,
            )),
        }
    } else {
        Err(TraversalError::new(
            format!("Expected dir, got {}", node_type),
            node.start_position().row,
        ))
    }
}

pub fn traverse_tpe(node: Node, source_code: &[u8]) -> Result<Type, TraversalError> {
    let node_type = node.kind();
    if (node_type == "type") || (node_type == "litType") {
        let tpe_str = node.child(0).unwrap().utf8_text(source_code).unwrap();
        let width_val = match node.child(1) {
            Some(width) => {
                if width.kind() != "<" {
                    return Err(TraversalError::new(
                        format!("Expected <, got {}", width.kind()),
                        width.start_position().row,
                    ));
                }
                let lit = node.child(2).unwrap();
                let lit_val = traverse_width(lit, source_code)?;
                Some(lit_val)
            }
            _ => None,
        };
        match tpe_str {
            "Clock" => Ok(Clock),
            "AsyncReset" => Ok(AsyncReset),
            "Reset" => Ok(Reset),
            "UInt" => Ok(UInt(width_val.unwrap())),
            "SInt" => Ok(SInt(width_val.unwrap())),
            _ => Err(TraversalError::new(
                format!("Unexpected tpe: {}", tpe_str),
                node.start_position().row,
            )),
        }
    } else {
        Err(TraversalError::new(
            format!("Expected type, got {}", node_type),
            node.start_position().row,
        ))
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
        Ok(Port { dir, id, tpe })
    } else {
        Err(TraversalError::new(
            format!("Traverse Port: Expected port, got {}", node_type),
            node.start_position().row,
        ))
    }
}

pub fn traverse_id(node: Node, source_code: &[u8]) -> Result<ID, TraversalError> {
    let node_type = node.kind();
    match node_type {
        "id" => {
            let id = node.utf8_text(source_code).unwrap().to_string();
            Ok(ID::ID(id))
        }
        "exp" => {
            let node_child = node.child(0).unwrap();
            traverse_id(node_child, source_code)
        }
        _ => Err(TraversalError::new(
            format!("Unexpected node type: {}", node_type),
            node.start_position().row,
        )),
    }
}

pub fn traverse_expr(node: Node, source_code: &[u8]) -> Result<Expression, TraversalError> {
    fn traverse_literal(node: Node, source_code: &[u8]) -> Result<Expression, TraversalError> {
        let tpe_node = node.child(0).unwrap();
        let lit_node = node.child(2).unwrap();
        let tpe = traverse_tpe(tpe_node, source_code)?;
        let lit_str = lit_node.utf8_text(source_code).unwrap();
        // remove " from lit_str
        let lit_str = &lit_str[1..lit_str.len() - 1];
        let first_char = lit_str.chars().next().unwrap();
        let lit_val = match first_char {
            'h' => {
                let hex_str = &lit_str[1..];
                BigInt::parse_bytes(hex_str.as_bytes(), 16).unwrap()
            }
            'b' => {
                let bin_str = &lit_str[1..];
                BigInt::parse_bytes(bin_str.as_bytes(), 2).unwrap()
            }
            _ => BigInt::parse_bytes(lit_str.as_bytes(), 10).unwrap(),
        };

        Ok(Literal(tpe, lit_val))
    }
    fn traverse_ref(node: Node, source_code: &[u8]) -> Result<Expression, TraversalError> {
        let id = traverse_id(node.child(0).unwrap(), source_code)?;
        Ok(Ref(id))
    }
    fn traverse_op(node: Node, source_code: &[u8]) -> Result<Expression, TraversalError> {
        // print_all_children("prim", node, source_code);
        let op = node.child(0).unwrap().utf8_text(source_code).unwrap();
        let mut cursor = node.walk();
        let exp_nodes = node
            .children(&mut cursor)
            .filter(|n| (n.kind() == "exp") || (n.kind() == "intLit"));
        let exps = exp_nodes
            .map(|n| traverse_expr(n, source_code))
            .collect::<Result<Vec<Expression>, TraversalError>>()?;
        macro_rules! prime_op_bin {
            ($op:ident) => {
                Ok(Op($op(
                    Box::new(exps[0].clone()),
                    Box::new(exps[1].clone()),
                )))
            };
        }
        match op {
            // "add" => Ok(Op(Add(Box::new(exps[0].clone()), Box::new(exps[1].clone())))),
            "add" => prime_op_bin!(Add),
            "mul" => Ok(Op(Mul(
                Box::new(exps[0].clone()),
                Box::new(exps[1].clone()),
            ))),
            "sub" => Ok(Op(Sub(
                Box::new(exps[0].clone()),
                Box::new(exps[1].clone()),
            ))),
            "div" => Ok(Op(Div(
                Box::new(exps[0].clone()),
                Box::new(exps[1].clone()),
            ))),
            "rem" => Ok(Op(Rem(
                Box::new(exps[0].clone()),
                Box::new(exps[1].clone()),
            ))),
            "lt" => Ok(Op(Lt(Box::new(exps[0].clone()), Box::new(exps[1].clone())))),
            "leq" => Ok(Op(Leq(
                Box::new(exps[0].clone()),
                Box::new(exps[1].clone()),
            ))),
            "gt" => Ok(Op(Gt(Box::new(exps[0].clone()), Box::new(exps[1].clone())))),
            "geq" => Ok(Op(Geq(
                Box::new(exps[0].clone()),
                Box::new(exps[1].clone()),
            ))),
            "eq" => Ok(Op(Eq(Box::new(exps[0].clone()), Box::new(exps[1].clone())))),
            "neq" => Ok(Op(Neq(
                Box::new(exps[0].clone()),
                Box::new(exps[1].clone()),
            ))),
            "pad" => Ok(Op(Pad(
                Box::new(exps[0].clone()),
                Box::new(exps[1].clone()),
            ))),
            "shl" => Ok(Op(Shl(
                Box::new(exps[0].clone()),
                Box::new(exps[1].clone()),
            ))),
            "shr" => Ok(Op(Shr(
                Box::new(exps[0].clone()),
                Box::new(exps[1].clone()),
            ))),
            "and" => Ok(Op(And(
                Box::new(exps[0].clone()),
                Box::new(exps[1].clone()),
            ))),
            "or" => Ok(Op(Or(Box::new(exps[0].clone()), Box::new(exps[1].clone())))),
            "xor" => Ok(Op(Xor(
                Box::new(exps[0].clone()),
                Box::new(exps[1].clone()),
            ))),
            "not" => Ok(Op(Not(Box::new(exps[0].clone())))),
            "neg" => Ok(Op(Neg(Box::new(exps[0].clone())))),
            "bits" => Ok(Op(Bits(
                Box::new(exps[0].clone()),
                Box::new(exps[1].clone()),
                Box::new(exps[2].clone()),
            ))),
            "head" => Ok(Op(Head(
                Box::new(exps[0].clone()),
                Box::new(exps[1].clone()),
            ))),
            "tail" => Ok(Op(Tail(
                Box::new(exps[0].clone()),
                Box::new(exps[1].clone()),
            ))),
            "dshl" => Ok(Op(Dshl(
                Box::new(exps[0].clone()),
                Box::new(exps[1].clone()),
            ))),
            "dshr" => Ok(Op(Dshr(
                Box::new(exps[0].clone()),
                Box::new(exps[1].clone()),
            ))),
            _ => Err(TraversalError::new(
                format!("Not implemented op: {}", op),
                node.start_position().row,
            )),
        }
    }
    fn traverse_mux(node: Node, source_code: &[u8]) -> Result<Expression, TraversalError> {
        let mux_tpe = node.child(0).unwrap().kind();

        match mux_tpe {
            "mux" => {
                let cond = traverse_expr(node.child(2).unwrap(), source_code)?;
                let tval = traverse_expr(node.child(4).unwrap(), source_code)?;
                let fval = traverse_expr(node.child(6).unwrap(), source_code)?;
                Ok(Expression::Mux(
                    Box::new(cond),
                    Box::new(tval),
                    Box::new(fval),
                ))
            }
            _ => Err(TraversalError::new(
                format!("Unexpected mux type: {}", mux_tpe),
                node.start_position().row,
            )),
        }
    }

    fn traverse_int_lit(node: Node, source_code: &[u8]) -> Result<Expression, TraversalError> {
        let int_lit_str = node.utf8_text(source_code).unwrap();
        let int_lit = BigInt::parse_bytes(int_lit_str.as_bytes(), 10).unwrap();
        Ok(IntLit(int_lit))
    }

    let node_type = node.kind();
    let child0 = node.child(0).unwrap();
    let child0_type = node.child(0).unwrap().kind();
    match node_type {
        "exp" => match child0_type {
            "litType" => traverse_literal(node, source_code),
            "id" => traverse_ref(node, source_code),
            "mux" => traverse_mux(node, source_code),
            "primop" => traverse_op(node, source_code),
            _ => Err(TraversalError::new(
                format!(
                    "When traverse_expr: Expect Unexpected node type: {} ({})",
                    child0_type,
                    child0.utf8_text(source_code).unwrap()
                ),
                node.start_position().row,
            )),
        },
        "intLit" => traverse_int_lit(node, source_code),
        _ => Err(TraversalError::new(
            format!("Expected exp, got {}", node_type),
            node.start_position().row,
        )),
    }
}

pub fn traverse_statement(node: Node, source_code: &[u8]) -> Result<Statement, TraversalError> {
    fn traverse_node(node: Node, source_code: &[u8]) -> Result<Statement, TraversalError> {
        let node_node = node.child(0).unwrap();
        let _node_node_node = node_node.child(0).unwrap();
        let node_node_sink = node_node.child(1).unwrap();
        let _node_node_eq = node_node.child(2).unwrap();
        let node_node_source = node_node.child(3).unwrap();
        let node_node_info = match node_node.child(4) {
            Some(info) => info.utf8_text(source_code).unwrap().to_string(),
            None => "".to_string(),
        };

        let sink_id = traverse_id(node_node_sink, source_code)?;
        let source_expr = traverse_expr(node_node_source, source_code)?;

        Ok(Statement::Node {
            id: sink_id,
            info: node_node_info,
            expr: source_expr,
        })
    }

    fn traverse_connect(node: Node, source_code: &[u8]) -> Result<Statement, TraversalError> {
        let sink_node = node.child(0).unwrap();
        let sink = traverse_id(sink_node, source_code)?;
        let _assign_str = node.child(1).unwrap().utf8_text(source_code).unwrap();
        let expr_node = node.child(2).unwrap();
        let expr = traverse_expr(expr_node, source_code)?;
        let info = match node.child(3) {
            Some(info_node) => info_node.utf8_text(source_code).unwrap().to_string(),
            _ => "".to_string(),
        };
        Ok(Statement::Connect {
            sink,
            source: expr,
            info,
        })
    }

    let node_type = node.kind();
    if node_type == "simple_stmt" {
        let stmt_node = node.child(0).unwrap();
        let stmt_node_0 = stmt_node.child(0);
        match stmt_node_0.unwrap().kind() {
            "node" => traverse_node(stmt_node, source_code),
            "exp" => traverse_connect(stmt_node, source_code),
            _ => Err(TraversalError::new(
                format!("Expected node or exp, got {}", stmt_node_0.unwrap().kind()),
                stmt_node_0.unwrap().start_position().row,
            )),
        }
    } else {
        Err(TraversalError::new(
            format!("Expected simple_stmt, got {}", node_type),
            node.start_position().row,
        ))
    }
}

pub fn traverse_module(node: Node, source_code: &[u8]) -> Result<Module, TraversalError> {
    let node_type = node.kind();
    if node_type == "module" {
        let module_name_node = node.child(1).unwrap();
        let module_name = module_name_node.utf8_text(source_code)?;
        let mut cursor = node.walk();
        let port_nodes = node.children(&mut cursor).filter(|n| n.kind() == "port");
        let ports = port_nodes
            .map(|port_node| traverse_port(port_node, source_code))
            .collect::<Result<Vec<Port>, TraversalError>>()?;
        let stmt_nodes = node
            .children(&mut cursor)
            .filter(|n| n.kind() == "simple_stmt");
        let stmts = stmt_nodes
            .map(|stmt_node| traverse_statement(stmt_node, source_code))
            .collect::<Result<Vec<Statement>, TraversalError>>()?;

        Ok(Module::Module {
            id: module_name.to_string(),
            ports,
            statements: stmts,
        })
    } else {
        Err(TraversalError::new(
            format!("Expected module, got {}", node_type),
            node.start_position().row,
        ))
    }
}

pub fn traverse_circuit(node: Node, source_code: &[u8]) -> Result<Circuit, TraversalError> {
    let node_type = node.kind();
    match node_type {
        "circuit" => {
            let circuit_name_node = node.child(1).unwrap();
            let circuit_name = circuit_name_node.utf8_text(source_code)?;
            let mut cursor = node.walk();
            let module_nodes = node.children(&mut cursor).skip(3);
            let modules = module_nodes
                .map(|node| traverse_module(node, source_code))
                .collect::<Result<Vec<Module>, TraversalError>>()?;
            Ok(Circuit {
                main: circuit_name.to_string(),
                modules,
            })
        }
        _ => Err(TraversalError::new(
            format!("Unexpected node type: {}", node_type),
            node.start_position().row,
        )),
    }
}

pub fn traverse(tree: Tree, source_code: &[u8]) -> Result<Circuit, TraversalError> {
    let root_node = tree.root_node();
    let child_count = root_node.child_count();
    if (child_count == 0) || (child_count > 1) {
        for child in root_node.children(&mut root_node.walk()) {
            println!("Child: {}", child.kind());
        }
        let err_msg = format!("Unexpected number of children: {}", child_count);
        return Err(TraversalError::new(err_msg, root_node.start_position().row));
    }
    let child = root_node.child(0).unwrap();
    traverse_circuit(child, source_code)
}
