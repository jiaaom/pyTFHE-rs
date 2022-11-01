use crate::firrtl::ir::Type;
use crate::firrtl::op::PrimOp;
use crate::graph_ir::graph_ir::GraphIRNodeType::Constant;
use crate::graph_ir::graph_ir::{GraphIRNode, GraphIRNodeType, ModuleGraph, NodeIx};
use num::BigInt;

pub trait GateGen {
    // primitive gate
    fn not(&mut self, node: NodeIx) -> NodeIx;

    // primitive gate
    fn and(&mut self, node_a: NodeIx, node_b: NodeIx) -> NodeIx;

    fn or(&mut self, node_a: NodeIx, node_b: NodeIx) -> NodeIx;

    fn xor(&mut self, node_a: NodeIx, node_b: NodeIx) -> NodeIx;

    fn mux(&mut self, node_a: NodeIx, node_b: NodeIx, node_sel: NodeIx) -> NodeIx;

    fn hadd(&mut self, node_a: NodeIx, node_b: NodeIx) -> (NodeIx, NodeIx);

    fn fadd(&mut self, node_a: NodeIx, node_b: NodeIx, node_cin: NodeIx) -> (NodeIx, NodeIx);

    fn zero(&mut self) -> NodeIx;

    fn one(&mut self) -> NodeIx;
}

impl GateGen for ModuleGraph {
    fn not(self: &mut ModuleGraph, node: NodeIx) -> NodeIx {
        let uuid_str = uuid::Uuid::new_v4().to_string();
        let not_node_weight = GraphIRNode {
            id: uuid_str,
            node_type: GraphIRNodeType::Op(PrimOp::Not(node)),
            tpe: Type::UInt(1),
        };
        let not_node = self.add_node(not_node_weight);
        self.add_edge(node, not_node);
        not_node
    }

    fn and(&mut self, node_a: NodeIx, node_b: NodeIx) -> NodeIx {
        let uuid_str = uuid::Uuid::new_v4().to_string();
        let and_node_weight = GraphIRNode {
            id: uuid_str,
            node_type: GraphIRNodeType::Op(PrimOp::And(node_a, node_b)),
            tpe: Type::UInt(1),
        };
        let and_node = self.add_node(and_node_weight);
        self.add_edge(node_a, and_node);
        self.add_edge(node_b, and_node);
        and_node
    }

    fn or(&mut self, node_a: NodeIx, node_b: NodeIx) -> NodeIx {
        // let uuid_str = uuid::Uuid::new_v4().to_string();
        // let or_node_weight = GraphIRNode {
        //     id: uuid_str,
        //     node_type: GraphIRNodeType::Op(PrimOp::Or(node_a, node_b)),
        //     tpe: Type::UInt(1),
        // };
        // let or_node = self.add_node(or_node_weight);
        // self.add_edge(node_a, or_node);
        // self.add_edge(node_b, or_node);
        let not_a = self.not(node_a);
        let not_b = self.not(node_b);
        let and = self.and(not_a, not_b);
        let not_and = self.not(and);
        not_and
    }

    fn xor(&mut self, node_a: NodeIx, node_b: NodeIx) -> NodeIx {
        // let uuid_str = uuid::Uuid::new_v4().to_string();
        // let xor_node_weight = GraphIRNode {
        //     id: uuid_str,
        //     node_type: GraphIRNodeType::Op(PrimOp::Xor(node_a, node_b)),
        //     tpe: Type::UInt(1),
        // };
        // let xor_node = self.add_node(xor_node_weight);
        // self.add_edge(node_a, xor_node);
        // self.add_edge(node_b, xor_node);
        let and_a_b = self.and(node_a, node_b);
        let nand_a_b = self.not(and_a_b);
        let or_a_b = self.or(node_a, node_b);
        let xor_node = self.and(nand_a_b, or_a_b);
        xor_node
    }

    fn mux(&mut self, node_sel: NodeIx, node_a: NodeIx, node_b: NodeIx) -> NodeIx {
        // let not_node_str = uuid::Uuid::new_v4().to_string();
        // let and0_node_str = uuid::Uuid::new_v4().to_string();
        // let and1_node_str = uuid::Uuid::new_v4().to_string();
        // let or_node_str = uuid::Uuid::new_v4().to_string();
        //
        // let not_node_weight = GraphIRNode {
        //     id: not_node_str,
        //     node_type: GraphIRNodeType::Op(PrimOp::Not(node_sel)),
        //     tpe: Type::UInt(1),
        // };
        // let not_node = self.add_node(not_node_weight);
        // self.add_edge(node_sel, not_node);
        //
        // let and0_node_weight = GraphIRNode {
        //     id: and0_node_str,
        //     node_type: GraphIRNodeType::Op(PrimOp::And(node_a, not_node)),
        //     tpe: Type::UInt(1),
        // };
        // let and0_node = self.add_node(and0_node_weight);
        // let and1_node_weight = GraphIRNode {
        //     id: and1_node_str,
        //     node_type: GraphIRNodeType::Op(PrimOp::And(node_b, node_sel)),
        //     tpe: Type::UInt(1),
        // };
        // let and1_node = self.add_node(and1_node_weight);
        // let or_node_weight = GraphIRNode {
        //     id: or_node_str,
        //     node_type: GraphIRNodeType::Op(PrimOp::Or(and0_node, and1_node)),
        //     tpe: Type::UInt(1),
        // };
        // let or_node = self.add_node(or_node_weight);
        //
        // self.add_edge(node_a, and0_node);
        // self.add_edge(not_node, and0_node);
        // self.add_edge(node_b, and1_node);
        // self.add_edge(node_sel, and1_node);
        // self.add_edge(and0_node, or_node);
        // self.add_edge(and1_node, or_node);
        // or_node
        let not_sel = self.not(node_sel);
        let and_a_not_sel = self.and(node_a, not_sel);
        let and_b_sel = self.and(node_b, node_sel);
        let mux_node = self.or(and_a_not_sel, and_b_sel);
        mux_node
    }

    fn hadd(&mut self, node_a: NodeIx, node_b: NodeIx) -> (NodeIx, NodeIx) {
        // let carry_node_str = uuid::Uuid::new_v4().to_string();
        // let sum_node_str = uuid::Uuid::new_v4().to_string();
        // let carry_node_weight = GraphIRNode {
        //     id: carry_node_str,
        //     node_type: GraphIRNodeType::Op(PrimOp::And(node_a, node_b)),
        //     tpe: Type::UInt(1),
        // };
        // let carry_node = self.add_node(carry_node_weight);
        // // let sum_node_weight = GraphIRNode {
        // //     id: sum_node_str,
        // //     node_type: GraphIRNodeType::Op(PrimOp::Xor(node_a, node_b)),
        // //     tpe: Type::UInt(1),
        // // };
        // let sum_node = self.xor(node_a, node_b);
        // // let sum_node = self.add_node(sum_node_weight);
        // self.add_edge(node_a, carry_node);
        // self.add_edge(node_b, carry_node);
        // self.add_edge(node_a, sum_node);
        // self.add_edge(node_b, sum_node);
        // (carry_node, sum_node)
        let sum = self.xor(node_a, node_b);
        let carry = self.and(node_a, node_b);
        (carry, sum)
    }

    fn fadd(&mut self, node_a: NodeIx, node_b: NodeIx, node_cin: NodeIx) -> (NodeIx, NodeIx) {
        // let (carry0, sum0) = self.hadd(node_a, node_b);
        // let (carry1, sum1) = self.hadd(sum0, node_cin);
        // let carry_node_str = uuid::Uuid::new_v4().to_string();
        // let carry_node_weight = GraphIRNode {
        //     id: carry_node_str,
        //     node_type: GraphIRNodeType::Op(PrimOp::Or(carry0, carry1)),
        //     tpe: Type::UInt(1),
        // };
        // let carry_node = self.add_node(carry_node_weight);
        //
        // self.add_edge(carry0, carry_node);
        // self.add_edge(carry1, carry_node);
        // (carry_node, sum1)
        let (carry0, sum0) = self.hadd(node_a, node_b);
        let (carry1, sum1) = self.hadd(sum0, node_cin);
        let carry = self.or(carry0, carry1);
        (carry, sum1)
    }

    fn zero(&mut self) -> NodeIx {
        let uuid_str = uuid::Uuid::new_v4().to_string();
        let not_node_weight = GraphIRNode {
            id: uuid_str,
            node_type: Constant(BigInt::from(0)),
            tpe: Type::UInt(1),
        };
        self.add_node(not_node_weight)
    }

    fn one(&mut self) -> NodeIx {
        let uuid_str = uuid::Uuid::new_v4().to_string();
        let not_node_weight = GraphIRNode {
            id: uuid_str,
            node_type: Constant(BigInt::from(1)),
            tpe: Type::UInt(1),
        };
        self.add_node(not_node_weight)
    }
}
