use std::collections::HashMap;
use std::hash::Hash;
use petgraph::Graph;
use petgraph::prelude::StableDiGraph;
use crate::graph_ir::graph::{NodeIx, NodeIxDatatype};

#[derive(Debug)]
pub struct SignalSource<T> {
    idx: T,
    invert: bool,
}

#[derive(Debug)]
pub enum AigOp<T> {
    And(SignalSource<T>, SignalSource<T>),
    Latch(SignalSource<T>),
    Input,
    Output(SignalSource<T>),
}

#[derive(Debug)]
pub struct AigNode<W, T> {
    pub id: Option<W>,
    pub op: AigOp<T>,
}

pub type AigerGraphType = StableDiGraph<AigNode<u64, NodeIx>, (), NodeIxDatatype>;

#[derive(Debug)]
pub struct AigerGraph {
    pub graph: AigerGraphType,
    pub id_map: HashMap<u64, NodeIx>,
}

pub trait AigerGraphGen {
    fn new() -> AigerGraph;

    fn from_aiger(aiger_str: String) -> AigerGraph;

    fn parse_idx_ivt(num: u64) -> (u64, bool);

    fn to_aiger(&self) -> String;

    fn to_asm<W>(&self) -> Vec<AigOp<W>>;

    fn from_asm<W>(asm: Vec<AigOp<W>>) -> AigerGraph;

    fn to_bin(&self) -> Vec<u8>;

    fn from_bin(bin: Vec<u8>) -> AigerGraph;

    fn add_node(&mut self, node: AigNode<u64, NodeIx>) -> NodeIx;

    fn add_edge(&mut self, src: NodeIx, dst: NodeIx) -> ();
}

impl AigerGraphGen for AigerGraph {
    fn new() -> AigerGraph {
        // AigerGraph::default()
        let g = AigerGraphType::default();
        AigerGraph {
            graph: g,
            id_map: HashMap::new(),
        }
    }

    fn add_node(&mut self, node: AigNode<u64, NodeIx>) -> NodeIx {
        let node_id = node.id.clone();
        let idx: NodeIx = self.graph.add_node(node);
        if let Some(id) = node_id {
            self.id_map.insert(id, idx);
        }
        idx
    }

    fn add_edge(&mut self, src: NodeIx, dst: NodeIx) -> () {
        self.graph.add_edge(src, dst, ());
    }

    fn parse_idx_ivt(num: u64) -> (u64, bool) {
        let invert = num & 1 == 1;
        let idx = num >> 1;
        (idx, invert)
    }

    fn from_aiger(aiger_str: String) -> AigerGraph {
        todo!()
        // let split_lines: Vec<&str> = aiger_str.split("\n").collect();
        // let first_line = split_lines[0].split(" ").collect::<Vec<&str>>();
        // let (M, I, L, O, A) = (
        //     first_line[1].parse::<u64>().unwrap(),
        //     first_line[2].parse::<u64>().unwrap(),
        //     first_line[3].parse::<u64>().unwrap(),
        //     first_line[4].parse::<u64>().unwrap(),
        //     first_line[5].parse::<u64>().unwrap(),
        // );
        // let input_lines = split_lines[1..(I + 1) as usize].to_vec();
        // let latch_lines = split_lines[(I + 1) as usize..(I + L + 1) as usize].to_vec();
        // let output_lines = split_lines[(I + L + 1) as usize..(I + L + O + 1) as usize].to_vec();
        // let and_lines = split_lines[(I + L + O + 1) as usize..(I + L + O + A + 1) as usize].to_vec();
        //
        // let mut g = AigerGraph::new();
        // // add all nodes first, then connections
        // // add input nodes
        // for i in input_lines {
        //     let (idx, ivt) = AigerGraph::parse_idx_ivt(i.parse::<u64>().unwrap());
        //     assert_eq!(ivt, false);
        //     g.add_node(AigNode {
        //         id: Some(idx),
        //         op: AigOp::Input,
        //     });
        // }
        // // add latch nodes
        // for i in latch_lines {
        //     let splited = i.split(" ").collect::<Vec<&str>>();
        //     let (to, from) = (
        //         splited[0].parse::<u64>().unwrap(),
        //         splited[1].parse::<u64>().unwrap(),
        //     );
        //     let (from_idx, from_ivt) = AigerGraph::parse_idx_ivt(from);
        //     let (to_idx, to_ivt) = AigerGraph::parse_idx_ivt(to);
        //     let from_nodeix = g.id_map.get(&from_idx).unwrap();
        //     assert_eq!(to_ivt, false);
        //     g.add_node(AigNode {
        //         id: Some(to_idx),
        //         op: AigOp::Latch(SignalSource { idx: from_nodeix.clone(), invert: from_ivt }),
        //     });
        // }
        // // add output nodes
        // for i in output_lines {
        //     let (idx, ivt) = AigerGraph::parse_idx_ivt(i.parse::<u64>().unwrap());
        //     let nodeix = g.id_map.get(&idx).unwrap();
        //     g.add_node(AigNode {
        //         id: None,
        //         op: AigOp::Output(SignalSource { idx: nodeix.clone(), invert: ivt }),
        //     });
        // }
        //
        // g
    }

    fn to_aiger(&self) -> String {
        todo!()
    }

    fn to_asm<W>(&self) -> Vec<AigOp<W>> {
        todo!()
    }

    fn from_asm<W>(asm: Vec<AigOp<W>>) -> AigerGraph {
        todo!()
    }

    fn to_bin(&self) -> Vec<u8> {
        todo!()
    }

    fn from_bin(bin: Vec<u8>) -> AigerGraph {
        todo!()
    }
}
