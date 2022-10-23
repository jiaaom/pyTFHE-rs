use std::cell::{RefCell, RefMut};
use std::collections::HashMap;
use std::rc::Rc;
use petgraph::data::DataMap;
use petgraph::graph::NodeIndex;
use petgraph::visit::NodeFiltered;
use crate::error::{ProcessError, TranslateError, TraversalError};
use crate::firrtl::ir::Type;
use crate::firrtl::ir::Type::Unknown;
use crate::firrtl::op::PrimOp;
use crate::graph_ir::graph::{GraphIRNode, GraphIRNodeType, ModuleGraph};



pub fn infer_type(mod_g: &mut ModuleGraph) -> Result<(), ProcessError> {
    // iterate through nodes
    fn get_unknown_nodes(mod_g: &ModuleGraph) ->Vec<NodeIndex> {
        mod_g.graph.node_indices().filter_map(|n| {
            let node = mod_g.graph.node_weight(n).unwrap().clone();
            match node.clone().tpe {
                Unknown => {
                    Some(n)
                },
                _ => None,
            }
        }).collect()
    }

    fn infer_width_from(mod_g: &mut ModuleGraph, node_idx: NodeIndex) -> Result<Type, ProcessError> {
        let node = mod_g.node_weight(node_idx).unwrap().clone();

        // recursion stopping condition
        match node.tpe {
            Unknown => (),
            _ => return Ok(node.tpe)
        }

        let pred_nodes: Vec<NodeIndex> = mod_g.graph.neighbors_directed(node_idx, petgraph::Incoming).collect();

        match node.node_type {
            GraphIRNodeType::Input => {
                panic!("Input node should have been inferred already");
            },
            GraphIRNodeType::Output => {
                panic!("Output node should have been inferred already");
            },
            GraphIRNodeType::Wire => {
                assert_eq!(pred_nodes.len(), 1);
                let pred_tpe = infer_width_from(mod_g, pred_nodes[0])?;
                mod_g.update_type(node_idx, pred_tpe.clone());
                Ok(pred_tpe)
            },
            GraphIRNodeType::Constant(_) => {
                panic!("Constant node should have been inferred already");
            },
            GraphIRNodeType::Register => {
                assert_eq!(pred_nodes.len(), 1);
                infer_width_from(mod_g, pred_nodes[0])
            },
            GraphIRNodeType::Op(op) => {
                infer_op_type(mod_g, node_idx)
            },
            _ => Err(ProcessError::new(format!("Cannot infer width"), node.id.to_string()))
        }
    }

    pub fn infer_op_type(mod_g: &mut ModuleGraph, op_node: NodeIndex) -> Result<Type, ProcessError> {
        let node_data = mod_g.graph[op_node].clone();
        let op= match &node_data.node_type {
            GraphIRNodeType::Op(op) => op,
            _ => return Err(ProcessError::new(
                "internal error: infer_op_type called on non-op node".to_string(),
                node_data.id.clone())),
        };

        let prim_type = op.map(|n| {
            infer_width_from(mod_g, *n).unwrap()
        });
        let out_tpe = prim_type.out_type();
        // println!("Inferred type of {:?} to be {:?}", op, out_tpe);
        mod_g.update_type(op_node, out_tpe.clone());

        Ok(out_tpe)
    }

    let unknown_nodes = get_unknown_nodes(mod_g);
    let to_infer_num = unknown_nodes.len();
    // infer one node
    for node_idx in unknown_nodes.clone() {
        let node = mod_g.graph.node_weight(node_idx).unwrap().clone();
        let inferred_type = infer_width_from(mod_g, node_idx)?;
    }

    // after all nodes are inferred, check if there are any unknown nodes left
    let unknown_nodes = get_unknown_nodes(mod_g);
    assert_eq!(unknown_nodes.len(), 0);
    println!("Inferred {} nodes", to_infer_num);

    Ok(())
}
