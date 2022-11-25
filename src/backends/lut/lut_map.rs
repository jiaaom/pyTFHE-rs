use crate::error::MapError;
use crate::frontends::firrtl::ir::Type::UInt;
use crate::ir::graph_ir::GraphIRNodeType::{Inst, Output, Input, Scatter, Gather};
use crate::ir::graph_ir::{GraphIRNode, Instance, ModuleGraph};
use crate::passes::wire_map::{get_gather_bits, get_scatter_bits};
use std::collections::HashMap;

pub fn dff_map(mod_g: &mut ModuleGraph) -> Result<(), MapError> {
    let dff_nodes: Vec<_> = mod_g
        .graph
        .node_indices()
        .filter(|n| {
            let node = mod_g.node_weight(*n).unwrap();
            matches!(node.node_type, Inst(_))
        })
		.filter(|n| {
			let node = mod_g.node_weight(*n).unwrap();
			let inst = match &node.node_type {
				Inst(inst) => inst,
				_ => unreachable!(),
			};
			// let a = inst.instance_name.starts_with("$");
			// let b = inst.instance_name.contains("DFF");
			// a and b
			inst.instance_name == "$_DFF_P_"
		})
        .collect();
	
	for n in dff_nodes.clone() {
		let node = mod_g.node_weight(n).unwrap();
		let inst = match &node.node_type {
			Inst(inst) => inst,
			_ => unreachable!(),
		};

		// let d_node = predecessors[1];
		let d_node = inst.inputs[1];
		let q_node = inst.outputs[0];

		let output_node = GraphIRNode{
			node_type: Output,
			id: node.id.clone() + "_out_ff",
			tpe: UInt(1),
		};

		let input_node = GraphIRNode{
			node_type: Input,
			id: node.id.clone() + "_in_ff",
			tpe: UInt(1),
		};

		// let input_scatter_node = GraphIRNode{
			// node_type: Scatter(vec![q_node]),
			// id: node.id.clone() + "_in_scatter",
			// tpe: UInt(1),
		// };
//
		// let output_gather_node = GraphIRNode{
			// node_type: Gather(vec![d_node]),
			// id: node.id.clone() + "_out_gather",
			// tpe: UInt(1),
		// };

		let output_nid = mod_g.add_node(output_node);
		let input_nid = mod_g.add_node(input_node);
		// let scatter_nid = mod_g.add_node(input_scatter_node);
		// let gather_nid = mod_g.add_node(output_gather_node);

		// for n's predecessor
		// let predecessors = mod_g.graph.neighbors_directed(n, petgraph::Direction::Incoming).collect::<Vec<_>>();
		// let successors = mod_g.graph.neighbors_directed(n, petgraph::Direction::Outgoing).collect::<Vec<_>>();
		// for p in predecessors {
			// mod_g.update_references(p, n, gather_nid);
		// }
		// for s in successors {
			// mod_g.update_references(s, n, scatter_nid);
		// }

		mod_g.remove_node(n);
		// mod_g.add_edge(d_node, gather_nid);
		// mod_g.add_edge(gather_nid, output_nid);
//
		// mod_g.add_edge(input_nid, scatter_nid);
		// mod_g.add_edge(scatter_nid, q_node);
		mod_g.add_edge(d_node, output_nid);
		mod_g.add_edge(input_nid, q_node);
	}

	println!("{} dff nodes", dff_nodes.len());

	Ok(())
}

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
