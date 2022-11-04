use crate::common::bimap::BiHashMap;
use crate::graph_ir::graph_ir::{EdgeIx, NodeIx, NodeIxDatatype};
use petgraph::dot::{Config, Dot};
use petgraph::stable_graph::StableDiGraph;
use pyo3::prelude::*;
use std::collections::HashMap;
use std::fmt::Display;
use std::usize;

pub type SignalIx = usize;

#[derive(Debug, Eq, PartialEq, Ord, PartialOrd, Copy, Clone)]
#[pyclass]
pub struct SignalSource {
    pub idx: SignalIx,
    pub invert: bool,
}

impl SignalSource {
    pub fn to_bin(&self) -> Vec<u8> {
        let i = if self.invert {
            self.idx * 2 + 1
        } else {
            self.idx * 2
        };
        i.to_be_bytes().to_vec()
    }

    pub fn to_usize(&self) -> usize {
        if self.invert {
            self.idx * 2 + 1
        } else {
            self.idx * 2
        }
    }

    pub fn from_bin(bin: Vec<u8>) -> Self {
        let i = u64::from_be_bytes(bin.try_into().unwrap());
        let invert = i % 2 == 1;
        let idx = (i / 2) as usize;
        SignalSource { idx, invert }
    }
}

#[derive(Debug, Eq, PartialEq, Ord, PartialOrd, Copy, Clone)]
pub enum AigInstruction {
    Header,
    Input,
    Latch(SignalSource),
    Output(SignalSource),
    And(SignalSource, SignalSource),

    Unknown,
}

impl AigInstruction {
    pub fn to_bin(&self) -> Vec<u8> {
        match self {
            AigInstruction::Header => 0_usize.to_be_bytes().to_vec().repeat(2),
            AigInstruction::Input => (!0_usize).to_be_bytes().to_vec().repeat(2),
            AigInstruction::Latch(s) => {
                let lhs = (!0_usize).to_be_bytes().to_vec();
                let rhs = s.to_bin();
                [lhs, rhs].concat()
            }
            AigInstruction::Output(s) => {
                let lhs = (!1_usize).to_be_bytes().to_vec();
                let rhs = s.to_bin();
                [lhs, rhs].concat()
            }
            AigInstruction::And(s1, s2) => {
                let lhs = s1.to_bin();
                let rhs = s2.to_bin();
                [lhs, rhs].concat()
            }
            _ => panic!("Unknown instruction"),
        }
    }

    pub fn from_bin(bin: Vec<u8>) -> Self {
        assert_eq!(bin.len(), 16);
        let lhs_bin = bin[0..8].to_vec();
        let rhs_bin = bin[8..16].to_vec();
        let lhs_usize = usize::from_be_bytes(lhs_bin.clone().try_into().unwrap());
        let rhs_usize = usize::from_be_bytes(rhs_bin.clone().try_into().unwrap());
        if (lhs_usize == 0) & (rhs_usize == 0) {
            AigInstruction::Header
        } else if (lhs_usize == !0_usize) & (rhs_usize == !0_usize) {
            AigInstruction::Input
        } else if lhs_usize == !1_usize {
            AigInstruction::Output(SignalSource::from_bin(rhs_bin))
        } else if lhs_usize == !0_usize {
            AigInstruction::Latch(SignalSource::from_bin(rhs_bin))
        } else {
            AigInstruction::And(
                SignalSource::from_bin(lhs_bin),
                SignalSource::from_bin(rhs_bin),
            )
        }
    }
}

#[derive(Debug, Clone)]
pub struct AigerGraphEdge {}

impl Display for AigerGraphEdge {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "")
    }
}

pub type AigerGraphType = StableDiGraph<usize, AigerGraphEdge, NodeIxDatatype>;

#[derive(Debug, Clone)]
pub struct AigerGraph {
    pub graph: AigerGraphType,
    pub id_map: HashMap<SignalIx, AigInstruction>,
    pub id_to_node: BiHashMap<SignalIx, NodeIx>,
    // pub node_to_id: HashMap<NodeIx, SignalIx>,
    pub config: (u64, u64, u64, u64, u64),
    pub inputs: Vec<SignalIx>,
    pub outputs: Vec<SignalIx>,
    pub symbols: BiHashMap<SignalIx, String>,
}

pub trait AigerGraphGen {
    fn new() -> Self;

    fn from_aiger(aiger_str: String) -> AigerGraph;

    fn parse_idx_ivt(num: u64) -> (u64, bool);

    fn to_aiger(&self) -> String;

    fn to_asm(&self) -> Vec<AigInstruction>;

    fn from_asm(asm: Vec<AigInstruction>) -> AigerGraph;

    fn to_bin(&self) -> Vec<u8>;

    fn from_bin(bin: Vec<u8>) -> AigerGraph;

    fn add_node(&mut self, id: SignalIx, inst: AigInstruction) -> NodeIx;

    fn add_edge(&mut self, src: NodeIx, dst: NodeIx) -> EdgeIx;

    fn to_dot(&self) -> String;

    fn add_edge_by_id(&mut self, src: SignalIx, dst: SignalIx) -> EdgeIx;
}

impl AigerGraphGen for AigerGraph {
    fn new() -> AigerGraph {
        // AigerGraph::default()
        let g = AigerGraphType::default();
        AigerGraph {
            graph: g,
            inputs: Vec::new(),
            outputs: Vec::new(),
            id_map: HashMap::new(),
            id_to_node: BiHashMap::new(),
            symbols: BiHashMap::new(),
            config: (0, 0, 0, 0, 0),
        }
    }

    fn add_node(&mut self, id: SignalIx, inst: AigInstruction) -> NodeIx {
        let node = self.graph.add_node(id);
        // check id not exist in passes
        // assert_eq!(self.id_map.contains_key(&id), false);
        assert!(!self.id_map.contains_key(&id));
        // assert_eq!(self.id_to_node.contains_key(&id), false);
        assert!(!self.id_to_node.contains_key(&id));
        // assert_eq!(self.id_to_node.contains_key_rev(&node), false);
        assert!(!self.id_to_node.contains_key_rev(&node));
        self.id_map.insert(id, inst);
        self.id_to_node.insert(id, node);
        // self.node_to_id.insert(node, id);
        node
    }

    fn add_edge(&mut self, src: NodeIx, dst: NodeIx) -> EdgeIx {
        self.graph.add_edge(src, dst, AigerGraphEdge {})
    }

    fn add_edge_by_id(&mut self, src: SignalIx, dst: SignalIx) -> EdgeIx {
        let src_node = self.id_to_node.get(&src).unwrap();
        let dst_node = self.id_to_node.get(&dst).unwrap();
        self.graph.add_edge(*src_node, *dst_node, AigerGraphEdge {})
    }

    fn parse_idx_ivt(num: u64) -> (u64, bool) {
        let invert = num & 1 == 1;
        let idx = num >> 1;
        (idx, invert)
    }

    fn from_aiger(aiger_str: String) -> AigerGraph {
        let split_lines: Vec<&str> = aiger_str.split("\n").collect();
        let first_line = split_lines[0].split(" ").collect::<Vec<&str>>();
        let (m, i, l, o, a) = (
            first_line[1].parse::<u64>().unwrap(),
            first_line[2].parse::<u64>().unwrap(),
            first_line[3].parse::<u64>().unwrap(),
            first_line[4].parse::<u64>().unwrap(),
            first_line[5].parse::<u64>().unwrap(),
        );
        let mut max_node_idx = m as usize + 1;
        fn get_next_idx(max_node_idx: &mut usize) -> usize {
            let ret = *max_node_idx;
            *max_node_idx += 1;
            ret
        }
        let input_lines = split_lines[1..(i + 1) as usize].to_vec();
        let latch_lines = split_lines[(i + 1) as usize..(i + l + 1) as usize].to_vec();
        let output_lines = split_lines[(i + l + 1) as usize..(i + l + o + 1) as usize].to_vec();
        let and_lines =
            split_lines[(i + l + o + 1) as usize..(i + l + o + a + 1) as usize].to_vec();

        let mut g = AigerGraph::new();
        g.config = (m, i, l, o, a);
        // add all nodes first, then connections
        // add input nodes
        for i in input_lines {
            let (idx, ivt) = AigerGraph::parse_idx_ivt(i.parse::<u64>().unwrap());
            assert_eq!(ivt, false);
            g.inputs.push(idx as SignalIx);
            g.add_node(idx as usize, AigInstruction::Input);
        }
        // add latch nodes
        let latch_nodes: Vec<NodeIx> = latch_lines
            .iter()
            .map(|i| {
                let splited = i.split(" ").collect::<Vec<&str>>();
                let (to, from) = (
                    splited[0].parse::<u64>().unwrap(),
                    splited[1].parse::<u64>().unwrap(),
                );
                let (from_idx, from_ivt) = AigerGraph::parse_idx_ivt(from);
                let (to_idx, to_ivt) = AigerGraph::parse_idx_ivt(to);
                assert_eq!(to_ivt, false);
                g.add_node(
                    to_idx as usize,
                    AigInstruction::Latch(SignalSource {
                        idx: from_idx as usize,
                        invert: from_ivt,
                    }),
                )
            })
            .collect();
        // add and nodes
        let and_nodes: Vec<NodeIx> = and_lines
            .iter()
            .map(|i| {
                let splited = i.split(" ").collect::<Vec<&str>>();
                let (to, from1, from2) = (
                    splited[0].parse::<u64>().unwrap(),
                    splited[1].parse::<u64>().unwrap(),
                    splited[2].parse::<u64>().unwrap(),
                );
                let (from1_idx, from1_ivt) = AigerGraph::parse_idx_ivt(from1);
                let (from2_idx, from2_ivt) = AigerGraph::parse_idx_ivt(from2);
                let (to_idx, to_ivt) = AigerGraph::parse_idx_ivt(to);
                assert_eq!(to_ivt, false);
                g.add_node(
                    to_idx as usize,
                    AigInstruction::And(
                        SignalSource {
                            idx: from1_idx as usize,
                            invert: from1_ivt,
                        },
                        SignalSource {
                            idx: from2_idx as usize,
                            invert: from2_ivt,
                        },
                    ),
                )
            })
            .collect();

        // add output nodes
        let output_nodes = output_lines
            .iter()
            .map(|i| {
                let (idx, ivt) = AigerGraph::parse_idx_ivt(i.parse::<u64>().unwrap());
                let out_idx = get_next_idx(&mut max_node_idx);
                g.outputs.push(out_idx as SignalIx);
                g.add_node(
                    out_idx as usize,
                    AigInstruction::Output(SignalSource {
                        idx: idx as usize,
                        invert: ivt,
                    }),
                )
            })
            .collect::<Vec<NodeIx>>();

        // chain and_nodes, latch_nodes, output_nodes
        let all_nodes = and_nodes
            .iter()
            .chain(latch_nodes.iter())
            .chain(output_nodes.iter());
        // add edges
        for x in all_nodes {
            let node = g.graph.node_weight(*x).unwrap();
            let inst = g.id_map.get(&node).unwrap();
            match inst {
                AigInstruction::And(src1, src2) => {
                    let src1_node = g.id_to_node.get(&src1.idx).unwrap().clone();
                    let src2_node = g.id_to_node.get(&src2.idx).unwrap().clone();
                    g.add_edge(src1_node, *x);
                    g.add_edge(src2_node, *x);
                }
                AigInstruction::Latch(src) => {
                    let src_node = g.id_to_node.get(&src.idx).unwrap().clone();
                    g.add_edge(src_node, *x);
                }
                AigInstruction::Output(src) => {
                    let src_node = g.id_to_node.get(&src.idx).unwrap().clone();
                    g.add_edge(src_node, *x);
                }
                _ => panic!("not and"),
            }
        }

        g
    }

    fn to_aiger(&self) -> String {
        todo!()
    }

    fn to_bin(&self) -> Vec<u8> {
        let insts = self.to_asm();
        let mut ret = vec![];
        for i in insts {
            let mut inst_bin = i.to_bin();
            assert_eq!(inst_bin.len(), 16);
            ret.append(&mut inst_bin);
        }
        ret
    }

    fn from_bin(bin: Vec<u8>) -> AigerGraph {
        // split bin into 16 bytes
        assert_eq!(bin.len() % 16, 0);
        let mut split_bin = vec![];
        let mut i = 0;
        while i < bin.len() {
            split_bin.push(bin[i..i + 16].to_vec());
            i += 16;
        }
        let asms = split_bin
            .iter()
            .map(|b| AigInstruction::from_bin(b.to_vec()))
            .collect::<Vec<AigInstruction>>();
        AigerGraph::from_asm(asms)
    }

    fn to_asm(&self) -> Vec<AigInstruction> {
        let mut instructions = Vec::new();
        let max_node_idx = self.graph.node_count();
        for i in 1..max_node_idx + 1 {
            let inst = self.id_map.get(&(i as usize)).unwrap();
            // match inst {
            //     AigInstruction::Output(_) => println!("output"),
            //     _ => ()
            // };
            instructions.push(inst.clone());
        }
        // append Header at beginning of asm
        let header = AigInstruction::Header;
        instructions.insert(0, header);
        instructions
    }

    fn from_asm(asm: Vec<AigInstruction>) -> AigerGraph {
        // iterate through asm
        let mut g = AigerGraph::new();
        // emumerate through asm
        let mut m: u64 = 0;
        let mut ii: u64 = 0;
        let mut l: u64 = 0;
        let mut o: u64 = 0;
        let mut a: u64 = 0;
        for (i, inst) in asm.iter().enumerate() {
            match inst {
                AigInstruction::Header => {
                    // do nothing
                    m += 1;
                }
                AigInstruction::Input => {
                    g.add_node(i, AigInstruction::Input);
                    g.inputs.push(i as SignalIx);
                    ii += 1;
                    m += 1;
                }
                AigInstruction::Latch(src) => {
                    g.add_node(i, AigInstruction::Latch(*src));
                    l += 1;
                    m += 1;
                }
                AigInstruction::Output(src) => {
                    g.add_node(i, AigInstruction::Output(*src));
                    g.outputs.push(i as SignalIx);
                    o += 1;
                    m += 1;
                }
                AigInstruction::And(src1, src2) => {
                    let node = g.add_node(i, AigInstruction::And(*src1, *src2));
                    let src1_node = g.id_to_node.get(&src1.idx).unwrap().clone();
                    let src2_node = g.id_to_node.get(&src2.idx).unwrap().clone();
                    g.add_edge(src1_node, node);
                    g.add_edge(src2_node, node);
                    a += 1;
                    m += 1;
                }
                _ => panic!("unknown instruction"),
            }
        }
        g.config = (m, ii, l, o, a);
        g
    }

    fn to_dot(&self) -> String {
        format!("{}", Dot::with_config(&self.graph, &[Config::EdgeNoLabel]))
    }
}
