use std::collections::hash_map::Entry;
use std::collections::HashMap;
use std::iter::Map;
use num::{BigInt, Signed};
use petgraph::graph::{node_index, NodeIndex};
use crate::firrtl::ir::{Circuit, Expression, ID, Module, Port, Statement};
use crate::firrtl::ir::Module::ExtModule;
use crate::graph_ir::graph::{GraphIR, GraphIRNode, GraphIRNodeType, ModuleGraph, Namespace};
use uuid::Uuid;
use crate::error::TranslateError;
use crate::firrtl::ir::Expression::Ref;
use crate::firrtl::op::PrimOp;
use crate::firrtl::ir::Type::{*};

pub fn translate_op(mod_g: &mut ModuleGraph, op: PrimOp<Box<Expression>>) -> Result<NodeIndex, TranslateError> {
    match op {
        PrimOp::Add(a, b) => {
            let a = translate_expr(mod_g, *a)?;
            let b = translate_expr(mod_g, *b)?;
            let node = GraphIRNode {
                id: Uuid::new_v4().to_string(),
                node_type: GraphIRNodeType::Op(PrimOp::Add(a, b)),
                tpe: Unknown,
            };
            let n = mod_g.add_node(node);
            mod_g.add_edge(a, n);
            mod_g.add_edge(b, n);
            Ok(n)
        }
        PrimOp::Tail(a, b) => {
            let a = translate_expr(mod_g, *a)?;
            let b = translate_expr(mod_g, *b)?;
            let node = GraphIRNode {
                id: Uuid::new_v4().to_string(),
                node_type: GraphIRNodeType::Op(PrimOp::Tail(a, b)),
                tpe: Unknown,
            };
            let n = mod_g.add_node(node);
            mod_g.add_edge(a, n);
            mod_g.add_edge(b, n);
            Ok(n)
        }
        PrimOp::Head(a, b) => {
            let a = translate_expr(mod_g, *a)?;
            let b = translate_expr(mod_g, *b)?;
            let node = GraphIRNode {
                id: Uuid::new_v4().to_string(),
                node_type: GraphIRNodeType::Op(PrimOp::Head(a, b)),
                tpe: Unknown,
            };
            let n = mod_g.add_node(node);
            mod_g.add_edge(a, n);
            mod_g.add_edge(b, n);
            Ok(n)
        }
        PrimOp::Sub(a, b) => {
            let a = translate_expr(mod_g, *a)?;
            let b = translate_expr(mod_g, *b)?;
            let node = GraphIRNode {
                id: Uuid::new_v4().to_string(),
                node_type: GraphIRNodeType::Op(PrimOp::Sub(a, b)),
                tpe: Unknown,
            };
            let n = mod_g.add_node(node);
            mod_g.add_edge(a, n);
            mod_g.add_edge(b, n);
            Ok(n)
        }
        PrimOp::Mul(a, b) => {
            let a = translate_expr(mod_g, *a)?;
            let b = translate_expr(mod_g, *b)?;
            let node = GraphIRNode {
                id: Uuid::new_v4().to_string(),
                node_type: GraphIRNodeType::Op(PrimOp::Mul(a, b)),
                tpe: Unknown,
            };
            let n = mod_g.add_node(node);
            mod_g.add_edge(a, n);
            mod_g.add_edge(b, n);
            Ok(n)
        }
        PrimOp::Bits(a, b, c) => {
            let a = translate_expr(mod_g, *a)?;
            let b = translate_expr(mod_g, *b)?;
            let c = translate_expr(mod_g, *c)?;
            let node = GraphIRNode {
                id: Uuid::new_v4().to_string(),
                node_type: GraphIRNodeType::Op(PrimOp::Bits(a, b, c)),
                tpe: Unknown,
            };
            let n = mod_g.add_node(node);
            mod_g.add_edge(a, n);
            mod_g.add_edge(b, n);
            mod_g.add_edge(c, n);
            Ok(n)
        }
        PrimOp::Dshl(a, b) => {
            let a = translate_expr(mod_g, *a)?;
            let b = translate_expr(mod_g, *b)?;
            let node = GraphIRNode {
                id: Uuid::new_v4().to_string(),
                node_type: GraphIRNodeType::Op(PrimOp::Dshl(a, b)),
                tpe: Unknown,
            };
            let n = mod_g.add_node(node);
            mod_g.add_edge(a, n);
            mod_g.add_edge(b, n);
            Ok(n)
        }
        PrimOp::Dshr(a, b) => {
            let a = translate_expr(mod_g, *a)?;
            let b = translate_expr(mod_g, *b)?;
            let node = GraphIRNode {
                id: Uuid::new_v4().to_string(),
                node_type: GraphIRNodeType::Op(PrimOp::Dshr(a, b)),
                tpe: Unknown,
            };
            let n = mod_g.add_node(node);
            mod_g.add_edge(a, n);
            mod_g.add_edge(b, n);
            Ok(n)
        }
        PrimOp::And(a, b) => {
            let a = translate_expr(mod_g, *a)?;
            let b = translate_expr(mod_g, *b)?;
            let node = GraphIRNode {
                id: Uuid::new_v4().to_string(),
                node_type: GraphIRNodeType::Op(PrimOp::And(a, b)),
                tpe: Unknown,
            };
            let n = mod_g.add_node(node);
            mod_g.add_edge(a, n);
            mod_g.add_edge(b, n);
            Ok(n)
        }
        PrimOp::Or(a, b) => {
            let a = translate_expr(mod_g, *a)?;
            let b = translate_expr(mod_g, *b)?;
            let node = GraphIRNode {
                id: Uuid::new_v4().to_string(),
                node_type: GraphIRNodeType::Op(PrimOp::Or(a, b)),
                tpe: Unknown,
            };
            let n = mod_g.add_node(node);
            mod_g.add_edge(a, n);
            mod_g.add_edge(b, n);
            Ok(n)
        }
        PrimOp::Xor(a, b) => {
            let a = translate_expr(mod_g, *a)?;
            let b = translate_expr(mod_g, *b)?;
            let node = GraphIRNode {
                id: Uuid::new_v4().to_string(),
                node_type: GraphIRNodeType::Op(PrimOp::Xor(a, b)),
                tpe: Unknown,
            };
            let n = mod_g.add_node(node);
            mod_g.add_edge(a, n);
            mod_g.add_edge(b, n);
            Ok(n)
        }
        PrimOp::Not(a) => {
            let a = translate_expr(mod_g, *a)?;
            let node = GraphIRNode {
                id: Uuid::new_v4().to_string(),
                node_type: GraphIRNodeType::Op(PrimOp::Not(a)),
                tpe: Unknown,
            };
            let n = mod_g.add_node(node);
            mod_g.add_edge(a, n);
            Ok(n)
        }
        PrimOp::Lt(a, b) => {
            let a = translate_expr(mod_g, *a)?;
            let b = translate_expr(mod_g, *b)?;
            let node = GraphIRNode {
                id: Uuid::new_v4().to_string(),
                node_type: GraphIRNodeType::Op(PrimOp::Lt(a, b)),
                tpe: Unknown,
            };
            let n = mod_g.add_node(node);
            mod_g.add_edge(a, n);
            mod_g.add_edge(b, n);
            Ok(n)
        }
        PrimOp::Leq(a, b) => {
            let a = translate_expr(mod_g, *a)?;
            let b = translate_expr(mod_g, *b)?;
            let node = GraphIRNode {
                id: Uuid::new_v4().to_string(),
                node_type: GraphIRNodeType::Op(PrimOp::Leq(a, b)),
                tpe: Unknown,
            };
            let n = mod_g.add_node(node);
            mod_g.add_edge(a, n);
            mod_g.add_edge(b, n);
            Ok(n)
        }
        PrimOp::Eq(a, b) => {
            let a = translate_expr(mod_g, *a)?;
            let b = translate_expr(mod_g, *b)?;
            let node = GraphIRNode {
                id: Uuid::new_v4().to_string(),
                node_type: GraphIRNodeType::Op(PrimOp::Eq(a, b)),
                tpe: Unknown,
            };
            let n = mod_g.add_node(node);
            mod_g.add_edge(a, n);
            mod_g.add_edge(b, n);
            Ok(n)
        }
        PrimOp::Neq(a, b) => {
            let a = translate_expr(mod_g, *a)?;
            let b = translate_expr(mod_g, *b)?;
            let node = GraphIRNode {
                id: Uuid::new_v4().to_string(),
                node_type: GraphIRNodeType::Op(PrimOp::Neq(a, b)),
                tpe: Unknown,
            };
            let n = mod_g.add_node(node);
            mod_g.add_edge(a, n);
            mod_g.add_edge(b, n);
            Ok(n)
        }
        PrimOp::Geq(a, b) => {
            let a = translate_expr(mod_g, *a)?;
            let b = translate_expr(mod_g, *b)?;
            let node = GraphIRNode {
                id: Uuid::new_v4().to_string(),
                node_type: GraphIRNodeType::Op(PrimOp::Geq(a, b)),
                tpe: Unknown,
            };
            let n = mod_g.add_node(node);
            mod_g.add_edge(a, n);
            mod_g.add_edge(b, n);
            Ok(n)
        }
        PrimOp::Gt(a, b) => {
            let a = translate_expr(mod_g, *a)?;
            let b = translate_expr(mod_g, *b)?;
            let node = GraphIRNode {
                id: Uuid::new_v4().to_string(),
                node_type: GraphIRNodeType::Op(PrimOp::Gt(a, b)),
                tpe: Unknown,
            };
            let n = mod_g.add_node(node);
            mod_g.add_edge(a, n);
            mod_g.add_edge(b, n);
            Ok(n)
        }
        _ => Err(TranslateError::new(format!("Unsupported op: {:?}", op)))
    }
}

pub fn translate_new_id(mod_g: &mut ModuleGraph, id: ID) -> Result<NodeIndex, TranslateError> {
    let id_str = id.to_string();
    let node = GraphIRNode {
        id: id_str.clone(),
        node_type: GraphIRNodeType::Wire(Unknown),
        tpe: Unknown,
    };
    let n = mod_g.add_node(node);

    Ok(n)
}

pub fn translate_expr(mod_g: &mut ModuleGraph, expression: Expression) -> Result<NodeIndex, TranslateError> {
    match expression {
        Expression::Ref(id) => {
            let id_str = id.to_string();
            match mod_g.namespace.get(&*id_str) {
                Some(node_index) => Ok(*node_index),
                None => Err(TranslateError::new(format!("Unknown id: {}, \n namespace: {}", id_str, mod_g.namespace.keys().map(|s| s.to_string()).collect::<Vec<String>>().join(", "))))
            }
        }
        Expression::Literal(t, i) => {
            let uuid_str = Uuid::new_v4().to_string();
            let node = GraphIRNode {
                id: uuid_str,
                node_type: crate::graph_ir::graph::GraphIRNodeType::Constant(t.clone(), i),
                tpe: t,
            };
            Ok(mod_g.add_node(node))
        }
        Expression::IntLit(i) => {
            let tpe = if i < BigInt::from(0) {
                let width = (i.abs().bits() + 1) as u64;
                SInt(width)
            } else {
                let width = (i.bits()) as u64;
                UInt(width)
            };
            let uuid_str = Uuid::new_v4().to_string();
            let node = GraphIRNode {
                id: uuid_str,
                node_type: crate::graph_ir::graph::GraphIRNodeType::Constant(tpe.clone(), i),
                tpe,
            };
            Ok(mod_g.add_node(node))
        }
        Expression::Op(op) => {
            Ok(translate_op(mod_g, op)?)
        }
        Expression::Mux(cond, t, f) => {
            let cond = translate_expr(mod_g, *cond)?;
            let t = translate_expr(mod_g, *t)?;
            let f = translate_expr(mod_g, *f)?;
            let mux_op = PrimOp::Mux(cond, t, f);
            let node = GraphIRNode {
                id: Uuid::new_v4().to_string(),
                node_type: GraphIRNodeType::Op(mux_op),
                tpe: Unknown,
            };
            let n = mod_g.add_node(node);
            mod_g.add_edge(cond, n);
            mod_g.add_edge(t, n);
            mod_g.add_edge(f, n);

            Ok(n)
        }
    }
}

pub fn translate_statement(mod_g: &mut ModuleGraph, statement: Statement) -> Result<(), TranslateError> {
    match statement {
        Statement::Connect { sink, source, info } => {
            let id_node = translate_expr(mod_g, Ref(sink))?;
            let expr_node = translate_expr(mod_g, source)?;
            mod_g.add_edge(expr_node, id_node);
        }
        Statement::Node { id, expr, info } => {
            let id_node = translate_new_id(mod_g, id)?;
            let expr_node = translate_expr(mod_g, expr)?;
            mod_g.add_edge(expr_node, id_node);
        }
    }
    Ok(())
}

pub fn translate_module(module: Module) -> Result<ModuleGraph, TranslateError> {
    fn translate_ports(mod_g: &mut ModuleGraph, ports: &Vec<crate::firrtl::ir::Port>) {
        for port in ports {
            let port_node = GraphIRNode {
                id: port.id.clone(),
                node_type: match port.dir {
                    crate::firrtl::ir::Direction::Input => crate::graph_ir::graph::GraphIRNodeType::Input(port.tpe.clone()),
                    crate::firrtl::ir::Direction::Output => crate::graph_ir::graph::GraphIRNodeType::Output(port.tpe.clone()),
                },
                tpe: port.tpe.clone(),
            };
            mod_g.add_node(port_node);
        }
    }

    let mut mod_g = ModuleGraph::new(module.get_id().to_string());
    // add_ports
    translate_ports(&mut mod_g, module.get_ports());

    // add statements
    match module {
        Module::Module { statements, .. } => {
            for statement in statements {
                translate_statement(&mut mod_g, statement)?;
            }
        }
        ExtModule { .. } => {}
    }

    Ok(mod_g)
}

pub fn translate_circuit(c: Circuit) -> Vec<Result<ModuleGraph, TranslateError>> {
    c.modules.into_iter().map(translate_module).collect()
}
