use std::collections::HashMap;
use std::iter::Map;
use num::BigInt;
use petgraph::graph::{node_index, NodeIndex};
use crate::firrtl::ir::{Circuit, Expression, ID, Module, Port, Statement};
use crate::firrtl::ir::Module::ExtModule;
use crate::graph_ir::graph::{GraphIR, GraphIRNode, GraphIRNodeType, ModuleGraph, Namespace};
use uuid::Uuid;
use crate::firrtl::ir::Type::{UInt, Unknown};
use crate::firrtl::op::PrimOp;

pub fn translate_op(mod_g: &mut ModuleGraph, op: PrimOp<Box<Expression>>) -> NodeIndex {
    let node = match op {
        PrimOp::Add(a, b) => {
            println!("Add");
            let a = translate_expr(mod_g, *a);
            let b = translate_expr(mod_g, *b);
            let node = GraphIRNode {
                id: Uuid::new_v4().to_string(),
                node_type: GraphIRNodeType::Op(PrimOp::Add(a, b)),
            };
            let n = mod_g.add_node(node);
            mod_g.add_edge(a, n);
            mod_g.add_edge(b, n);
            n
        }
        _ => todo!(),
    };
    node
}

pub fn translate_id(mod_g: &mut ModuleGraph, id: ID) -> NodeIndex {
    let id_str = id.to_string();
    let node_index = mod_g.namespace.get(&*id_str).unwrap();
    *node_index
}

pub fn translate_expr(mod_g: &mut ModuleGraph, expression: Expression) -> NodeIndex {
    // FIXME
    match expression {
        Expression::Ref(id) => {
            let id_str = id.to_string();
            let node_index = mod_g.namespace.get(&*id_str).unwrap();
            *node_index
        }
        Expression::Literal(t, i) => {
            let uuid_str = Uuid::new_v4().to_string();
            let node = GraphIRNode {
                id: uuid_str,
                node_type: crate::graph_ir::graph::GraphIRNodeType::Constant(t, i),
            };
            mod_g.add_node(node)
        }
        Expression::IntLit(i) => {
            let uuid_str = Uuid::new_v4().to_string();
            let node = GraphIRNode {
                id: uuid_str,
                node_type: crate::graph_ir::graph::GraphIRNodeType::Constant(UInt(1), i),
            };
            mod_g.add_node(node)
        }
        Expression::Op(op) => {
            translate_op(mod_g, op)
        }
        Expression::Mux(cond, t, f) => {
            let node = GraphIRNode {
                id: "dummy_mux".to_string(),
                node_type: crate::graph_ir::graph::GraphIRNodeType::Constant(UInt(1), BigInt::from(0)),
            };
            mod_g.add_node(node)
        }
    }
}

pub fn translate_statement(mod_g: &mut ModuleGraph, statement: Statement) {
    match statement {
        Statement::Connect { sink, source, info } => {
            let id_node = translate_id(mod_g, sink);
            let expr_node = translate_expr(mod_g, source);
            println!("Adding edge from {:?} to {:?}", id_node, expr_node);
            mod_g.add_edge(expr_node, id_node);
        }
        Statement::Node { id, expr, info } => {
            // FIXME

        }
    }
}

pub fn translate_module(module: Module) -> ModuleGraph {
    fn translate_ports(mod_g: &mut ModuleGraph, ports: &Vec<crate::firrtl::ir::Port>) {
        for port in ports {
            let port_node = GraphIRNode {
                id: port.id.clone(),
                node_type: match port.dir {
                    crate::firrtl::ir::Direction::Input => crate::graph_ir::graph::GraphIRNodeType::Input(port.tpe.clone()),
                    crate::firrtl::ir::Direction::Output => crate::graph_ir::graph::GraphIRNodeType::Output(port.tpe.clone()),
                },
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
                translate_statement(&mut mod_g, statement);
            }
        }
        ExtModule { .. } => {}
    }

    mod_g
}

pub fn translate_circuit(c: Circuit) -> Vec<ModuleGraph> {
    let main = c.main;

    c.modules.into_iter().map(|m| translate_module(m)).collect()
}