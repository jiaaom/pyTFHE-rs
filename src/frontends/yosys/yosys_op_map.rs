use crate::error::MapError;
use crate::frontends::firrtl::ir::Type::UInt;
use crate::frontends::firrtl::op::PrimOp;
use crate::frontends::yosys::yosys::Module;
use crate::graph_ir::graph_ir::GraphIRNodeType::{Inst, Op};
use crate::graph_ir::graph_ir::{GraphIRNode, Instance, ModuleGraph, NodeIx};
use crate::passes::wire_map::{get_gather_bits, get_scatter_bits};
use std::collections::HashMap;
use std::fmt::format;

pub fn yosys_gate_to_op_node(
    mod_g: &mut ModuleGraph,
    yosys_gate: String,
    yosys_cell_id: String,
    in_a: NodeIx,
    in_b: NodeIx,
) -> NodeIx {
    match yosys_gate.as_str() {
        "$_XOR_" => {
            let op_node = GraphIRNode {
                id: yosys_cell_id,
                node_type: Op(PrimOp::Xor(in_a, in_b)),
                tpe: UInt(1),
            };
            mod_g.add_node(op_node)
        }
        "$_AND_" => {
            let op_node = GraphIRNode {
                id: yosys_cell_id,
                node_type: Op(PrimOp::And(in_a, in_b)),
                tpe: UInt(1),
            };
            mod_g.add_node(op_node)
        }
        "$_OR_" => {
            let op_node = GraphIRNode {
                id: yosys_cell_id,
                node_type: Op(PrimOp::Or(in_a, in_b)),
                tpe: UInt(1),
            };
            mod_g.add_node(op_node)
        }
        "$_NAND_" => {
            let and_node = GraphIRNode {
                id: format!("{}_and", yosys_cell_id),
                node_type: Op(PrimOp::And(in_a, in_b)),
                tpe: UInt(1),
            };
            let and_idx = mod_g.add_node(and_node);
            let op_node = GraphIRNode {
                id: format!("{}_not", yosys_cell_id),
                node_type: Op(PrimOp::Not(and_idx)),
                tpe: UInt(1),
            };
            mod_g.add_node(op_node)
        }
        "$_NOR_" => {
            let or_node = GraphIRNode {
                id: format!("{}_or", yosys_cell_id),
                node_type: Op(PrimOp::Or(in_a, in_b)),
                tpe: UInt(1),
            };
            let or_idx = mod_g.add_node(or_node);
            let op_node = GraphIRNode {
                id: format!("{}_not", yosys_cell_id),
                node_type: Op(PrimOp::Not(or_idx)),
                tpe: UInt(1),
            };
            mod_g.add_node(op_node)
        }
        "$_XNOR_" => {
            let xor_node = GraphIRNode {
                id: format!("{}_xor", yosys_cell_id),
                node_type: Op(PrimOp::Xor(in_a, in_b)),
                tpe: UInt(1),
            };
            let xor_idx = mod_g.add_node(xor_node);
            let op_node = GraphIRNode {
                id: format!("{}_not", yosys_cell_id),
                node_type: Op(PrimOp::Not(xor_idx)),
                tpe: UInt(1),
            };
            mod_g.add_node(op_node)
        }
        _ => panic!("Unknown gate type: {}", yosys_gate),
    }
}

pub fn yosys_op_map(mod_g: &mut ModuleGraph) -> Result<(), MapError> {
    // filter all instances in mod_g
    let inst_nodes: Vec<_> = mod_g
        .graph
        .node_indices()
        .filter(|n| {
            let node = mod_g.node_weight(*n).unwrap();
            match node.node_type {
                Inst(_) => true,
                _ => false,
            }
        })
        .collect();
    for i in inst_nodes.iter() {
        let node = mod_g.node_weight(*i).unwrap().clone();
        let gate_id = node.id.clone();
        let inst = match node.node_type {
            Inst(inst) => inst,
            _ => unreachable!(),
        };
        let in_a_vec = get_gather_bits(mod_g, inst.inputs[0])?;
        let in_b_vec = get_gather_bits(mod_g, inst.inputs[1])?;
        let out_vec = get_scatter_bits(mod_g, inst.outputs[0])?;
        assert_eq!(in_a_vec.len(), 1);
        assert_eq!(in_b_vec.len(), 1);
        assert_eq!(out_vec.len(), 1);
        let in_a = in_a_vec[0];
        let in_b = in_b_vec[0];
        let out = out_vec[0];
        let op_node = yosys_gate_to_op_node(mod_g, inst.instance_name.clone(), gate_id, in_b, in_a);
        mod_g.add_edge(op_node, out);
        mod_g.add_edge(in_a, op_node);
        mod_g.add_edge(in_b, op_node);
        mod_g.remove_node(*i);
        for i in inst.inputs.iter() {
            mod_g.remove_node(*i);
        }
        for i in inst.outputs.iter() {
            mod_g.remove_node(*i);
        }
    }

    Ok(())
}
