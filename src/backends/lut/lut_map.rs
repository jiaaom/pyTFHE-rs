use crate::error::MapError;
use crate::frontends::firrtl::ir::Type::UInt;
use crate::passes::wire_map::{get_gather_bits, get_scatter_bits};
use crate::translate::graph_ir::GraphIRNodeType::Inst;
use crate::translate::graph_ir::{GraphIRNode, Instance, ModuleGraph};
use std::collections::HashMap;

fn gate_to_lut_bits(gate: String) -> u8 {
    match gate.as_str() {
        "$_XOR_" => 0b0110,
        "$_AND_" => 0b0001,
        "$_OR_" => 0b0111,
        "$_NAND_" => 0b1110,
        "$_NOR_" => 0b1000,
        "$_XNOR_" => 0b1001,
        "$_ORNOT_" => 0b1010,
        "$_ANDNOT_" => 0b0100,
        "$_NOT_" => 0b0010,
        _ => panic!("Unknown gate type: {}", gate),
    }
}

pub fn lut_map(mod_g: &mut ModuleGraph) -> Result<(), MapError> {
    // filter all instances in mod_g
    let inst_nodes: Vec<_> = mod_g
        .graph
        .node_indices()
        .filter(|n| {
            let node = mod_g.node_weight(*n).unwrap();
            matches!(node.node_type, Inst(_))
        })
        .collect();
    for i in inst_nodes.iter() {
        let node = mod_g.node_weight(*i).unwrap().clone();
        let gate_id = node.id.clone();
        let inst = match node.node_type {
            Inst(inst) => inst,
            _ => unreachable!(),
        };
        let lut_bits = gate_to_lut_bits(inst.instance_name.clone());
        let in_a_vec = get_gather_bits(mod_g, inst.inputs[0])?;
        let in_b_vec = if inst.inputs.len() == 1 {
            get_gather_bits(mod_g, inst.inputs[0])?
        } else {
            get_gather_bits(mod_g, inst.inputs[1])?
        };
        // let in_b_vec = get_gather_bits(mod_g, inst.inputs[1])?;
        let out_vec = get_scatter_bits(mod_g, inst.outputs[0])?;
        assert_eq!(in_a_vec.len(), 1);
        assert_eq!(in_b_vec.len(), 1);
        assert_eq!(out_vec.len(), 1);
        let in_a = in_a_vec[0];
        let in_b = in_b_vec[0];
        let out = out_vec[0];
        let param: HashMap<String, String> = vec![("lut".to_string(), lut_bits.to_string())]
            .into_iter()
            .collect();
        let lut_inst = Instance {
            instance_name: "lut".to_string(),
            parameters: param,
            inputs: vec![in_a, in_b],
            outputs: vec![out],
        };
        let lut_node = GraphIRNode {
            id: format!("{}_lut", gate_id),
            node_type: Inst(lut_inst),
            tpe: UInt(1),
        };
        let lut_node_ix = mod_g.add_node(lut_node);
        mod_g.add_edge(in_a, lut_node_ix);
        // mod_g.update_references(lut_node_ix, inst.inputs[0], in_a);
        mod_g.add_edge(in_b, lut_node_ix);
        // mod_g.update_references(lut_node_ix, inst.inputs[1], in_b);
        mod_g.add_edge(lut_node_ix, out);
        mod_g.remove_node(*i);
        for i in inst.inputs {
            mod_g.remove_node(i);
        }
        for i in inst.outputs {
            mod_g.remove_node(i);
        }
    }

    Ok(())
}
