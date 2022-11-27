use crate::common::bimap::BiHashMap;
use crate::frontends::firrtl::ir::Type::UInt;
use crate::ir::graph_ir::{GraphIRNode, GraphIRNodeType, Instance, ModuleGraph, NodeIx};
use std::collections::HashMap;
use uuid::Uuid;

pub trait WithConvertToBytes {
    fn to_bytes(&self) -> Vec<u8>;
    fn from_bytes(bytes: &[u8]) -> Self;
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Copy)]
pub enum LUTInstruction {
    Header,
    Input,
    Output(usize),
    LUT(usize, usize, u32),
}

impl WithConvertToBytes for LUTInstruction {
    fn to_bytes(&self) -> Vec<u8> {
        let (lhs, rhs): (usize, usize) = match self {
            LUTInstruction::Header => (0, 0),
            LUTInstruction::Input => (!0, !0),
            LUTInstruction::Output(idx) => (!0, *idx << 2),
            LUTInstruction::LUT(idx0, idx1, lut) => {
                assert!(*lut < 16_u32);
                let lut_0_1 = lut >> 2;
                let lut_2_3 = lut % 4;
                let lhs = (idx0 << 2) + lut_2_3 as usize;
                let rhs = (idx1 << 2) + lut_0_1 as usize;
                (lhs, rhs)
            }
        };
        vec![lhs.to_be_bytes(), rhs.to_be_bytes()].concat()
    }

    fn from_bytes(bytes: &[u8]) -> Self {
        let lhs = usize::from_be_bytes(bytes[0..8].try_into().unwrap());
        let rhs = usize::from_be_bytes(bytes[8..16].try_into().unwrap());
        if lhs == 0 && rhs == 0 {
            LUTInstruction::Header
        } else if lhs == !0 && rhs == !0 {
            LUTInstruction::Input
        } else if lhs == !0 {
            LUTInstruction::Output(rhs >> 2)
        } else {
            let lut_2_3 = lhs % 4;
            let lut_0_1 = rhs % 4;
            let lut = (lut_0_1 << 2) + lut_2_3;
            let idx0 = lhs >> 2;
            let idx1 = rhs >> 2;
            LUTInstruction::LUT(idx0, idx1, lut as u32)
        }
    }
}

pub struct ModGWithNodeIxMap {
    pub mod_g: ModuleGraph,
    pub node_ix_map: BiHashMap<NodeIx, usize>,
}

pub trait WithConvertToLUTAsm {
    fn to_lut_asm(&self) -> Vec<LUTInstruction>;
    fn from_lut_asm(asm: Vec<LUTInstruction>) -> ModGWithNodeIxMap;
    fn to_lut_asm_bytes(&self) -> Vec<u8>;
    fn from_lut_asm_bytes(bytes: &[u8]) -> ModGWithNodeIxMap;
}

impl WithConvertToLUTAsm for ModuleGraph {
    fn to_lut_asm(&self) -> Vec<LUTInstruction> {
        // assign index to all nodes
        fn next_idx(counter: &mut usize) -> usize {
            let idx = *counter;
            *counter += 1;
            idx
        }
        let mut counter = 1;
        let mut node_ix_to_idx: HashMap<NodeIx, usize> = HashMap::new();

        // input nodes
        for n in self.graph.node_indices() {
            let node = self.graph.node_weight(n).unwrap();
            if node.node_type == GraphIRNodeType::Input {
                node_ix_to_idx.insert(n, next_idx(&mut counter));
            }
        }

        // lut nodes
        for n in self.graph.node_indices() {
            let node = self.graph.node_weight(n).unwrap();
            if let GraphIRNodeType::Inst(_) = &node.node_type {
                node_ix_to_idx.insert(n, next_idx(&mut counter));
            }
        }

        // output nodes
        for n in self.graph.node_indices() {
            let node = self.graph.node_weight(n).unwrap();
            if node.node_type == GraphIRNodeType::Output {
                node_ix_to_idx.insert(n, next_idx(&mut counter));
            }
        }

        // iterate through all nodes
        let mut lut_asm: HashMap<usize, LUTInstruction> = HashMap::new();
        let mut num_inputs = 0;
        let mut num_outputs = 0;
        let mut num_gates = 0;
        lut_asm.insert(0, LUTInstruction::Header);
        for n in self.graph.node_indices() {
            let node = self.graph.node_weight(n).unwrap();
            match &node.node_type {
                GraphIRNodeType::Input => {
                    num_inputs += 1;
                    let idx = node_ix_to_idx.get(&n).unwrap();
                    lut_asm.insert(*idx, LUTInstruction::Input);
                }
                GraphIRNodeType::Output => {
                    num_outputs += 1;
                    let predecessors = self.graph.neighbors_directed(n, petgraph::Incoming);
                    let unique_predecessor = predecessors.clone().next().unwrap();
                    let pred_nid = node_ix_to_idx
                        .get(&unique_predecessor)
                        .unwrap_or_else(|| &0);
                    let idx = node_ix_to_idx.get(&n).unwrap();
                    lut_asm.insert(*idx, LUTInstruction::Output(*pred_nid));
                }
                GraphIRNodeType::Inst(inst) => {
                    num_gates += 1;
                    let in_a_nid = inst.inputs[0];
                    let in_b_nid = inst.inputs[1];
                    let in_a_idx = node_ix_to_idx.get(&in_a_nid).unwrap_or_else(|| panic!("inst_id: {}, node_id: {}", inst.instance_name, node.id));
                    let in_b_idx = node_ix_to_idx.get(&in_b_nid).unwrap_or_else(|| panic!("inst_id: {}", inst.instance_name));
                    let lut: u32 = inst.parameters.get("lut").unwrap().parse().unwrap();
                    let idx = node_ix_to_idx.get(&n).unwrap();
                    lut_asm.insert(*idx, LUTInstruction::LUT(*in_a_idx, *in_b_idx, lut));
                }
                _ => {}
            }
        }

        let mut lut_vec: Vec<LUTInstruction> = Vec::new();
        for i in 0..lut_asm.len() {
            lut_vec.push(*lut_asm.get(&i).unwrap());
        }

        println!(
            "num_inputs: {}, num_outputs: {}, num_gates: {}",
            num_inputs, num_outputs, num_gates
        );
        lut_vec
    }

    fn from_lut_asm(asm: Vec<LUTInstruction>) -> ModGWithNodeIxMap {
        let mut mod_g = ModuleGraph::new("lut_asm".to_string());
        let mut node_idx_to_ix: BiHashMap<usize, NodeIx> = BiHashMap::new();
        for (i, ins) in asm.iter().enumerate() {
            let uuid = Uuid::new_v4();
            match ins {
                LUTInstruction::Header => {}
                LUTInstruction::Input => {
                    let input_node = GraphIRNode {
                        id: uuid.to_string(),
                        node_type: GraphIRNodeType::Input,
                        tpe: UInt(1),
                    };
                    let input_node_ix = mod_g.graph.add_node(input_node);
                    node_idx_to_ix.insert(i, input_node_ix);
                }
                LUTInstruction::LUT(_, _, lut) => {
                    let parameters: HashMap<String, String> =
                        [("lut".to_string(), lut.to_string())]
                            .iter()
                            .cloned()
                            .collect();
                    let lut_node = GraphIRNode {
                        id: uuid.to_string(),
                        node_type: GraphIRNodeType::Inst(Instance {
                            instance_name: "lut".to_string(),
                            parameters,
                            inputs: vec![],
                            outputs: vec![],
                        }),
                        tpe: UInt(1),
                    };
                    let lut_node_ix = mod_g.graph.add_node(lut_node);
                    node_idx_to_ix.insert(i, lut_node_ix);
                }
                LUTInstruction::Output(idx) => {
                    let output_node = GraphIRNode {
                        id: uuid.to_string(),
                        node_type: GraphIRNodeType::Output,
                        tpe: UInt(1),
                    };
                    let output_node_ix = mod_g.graph.add_node(output_node);
                    let pred_ix = node_idx_to_ix.get(idx).unwrap();
                    mod_g.add_edge(*pred_ix, output_node_ix);
                    node_idx_to_ix.insert(i, output_node_ix);
                }
            }
        }
        for (i, ins) in asm.into_iter().enumerate() {
            if let LUTInstruction::LUT(idx0, idx1, _) = ins {
                let lut_node_ix = node_idx_to_ix.get(&i).unwrap();
                let in_a_node_ix = node_idx_to_ix.get(&idx0).unwrap();
                let in_b_node_ix = node_idx_to_ix.get(&idx1).unwrap();
                // change node
                let lut_node = mod_g.graph.node_weight_mut(*lut_node_ix).unwrap();
                if let GraphIRNodeType::Inst(inst) = &mut lut_node.node_type {
                    inst.inputs = vec![*in_a_node_ix, *in_b_node_ix];
                }
                mod_g.add_edge(*in_a_node_ix, *lut_node_ix);
                mod_g.add_edge(*in_b_node_ix, *lut_node_ix);
            }
        }
        ModGWithNodeIxMap {
            mod_g,
            node_ix_map: node_idx_to_ix.reverse(),
        }
    }

    fn to_lut_asm_bytes(&self) -> Vec<u8> {
        let lut_asm = &self.to_lut_asm();
        let mut lut_asm_bytes = Vec::new();
        for i in lut_asm {
            lut_asm_bytes.extend(i.to_bytes());
        }
        lut_asm_bytes
    }

    fn from_lut_asm_bytes(bytes: &[u8]) -> ModGWithNodeIxMap {
        let mut lut_asm = Vec::new();
        for i in 0..(bytes.len() / 16) {
            let start = i * 16;
            let end = start + 16;
            let lut_inst = LUTInstruction::from_bytes(&bytes[start..end]);
            lut_asm.push(lut_inst);
        }
        Self::from_lut_asm(lut_asm)
    }
}
