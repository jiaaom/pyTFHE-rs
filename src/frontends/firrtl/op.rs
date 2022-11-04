use std::fmt;

use crate::frontends::firrtl::ir::Type;
use crate::frontends::firrtl::ir::Type::{Const, SInt, UInt};
use crate::translate::check::WithCheckReferences;
use crate::translate::graph_ir::NodeIx;

#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash)]
pub enum PrimOp<T: Clone> {
    Add(T, T),
    Sub(T, T),
    Mul(T, T),
    Div(T, T),
    Rem(T, T),
    Lt(T, T),
    Leq(T, T),
    Gt(T, T),
    Geq(T, T),
    Eq(T, T),
    Neq(T, T),
    Pad(T, T),
    AsUInt(T, T),
    AsSInt(T, T),
    AsClock(T),
    AsAsyncReset(T),
    Shl(T, T),
    Shr(T, T),
    Dshl(T, T),
    Dshr(T, T),
    Cvt(T),
    Neg(T),
    Not(T),
    And(T, T),
    Or(T, T),
    Xor(T, T),
    Andr(T),
    Orr(T),
    Xorr(T),
    Cat(T, T),
    Bits(T, T, T),
    Head(T, T),
    Tail(T, T),
    Mux(T, T, T),
}

impl<T: Clone> fmt::Display for PrimOp<T> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            PrimOp::Add(_a, _b) => write!(f, "add"),
            PrimOp::Sub(_a, _b) => write!(f, "sub"),
            PrimOp::Mul(_a, _b) => write!(f, "mul"),
            PrimOp::Div(_a, _b) => write!(f, "div"),
            PrimOp::Rem(_a, _b) => write!(f, "rem"),
            PrimOp::Lt(_a, _b) => write!(f, "lt"),
            PrimOp::Leq(_a, _b) => write!(f, "leq"),
            PrimOp::Gt(_a, _b) => write!(f, "gt"),
            PrimOp::Geq(_a, _b) => write!(f, "geq"),
            PrimOp::Eq(_a, _b) => write!(f, "eq"),
            PrimOp::Neq(_a, _b) => write!(f, "neq"),
            PrimOp::Pad(_a, _b) => write!(f, "pad"),
            PrimOp::AsUInt(_a, _b) => write!(f, "asUInt"),
            PrimOp::AsSInt(_a, _b) => write!(f, "asSInt"),
            PrimOp::AsClock(_a) => write!(f, "asClock"),
            PrimOp::AsAsyncReset(_a) => write!(f, "asAsyncReset"),
            PrimOp::Shl(_a, _b) => write!(f, "shl"),
            PrimOp::Shr(_a, _b) => write!(f, "shr"),
            PrimOp::Dshl(_a, _b) => write!(f, "dshl"),
            PrimOp::Dshr(_a, _b) => write!(f, "dshr"),
            PrimOp::Cvt(_a) => write!(f, "cvt"),
            PrimOp::Neg(_a) => write!(f, "neg"),
            PrimOp::Not(_a) => write!(f, "not"),
            PrimOp::And(_a, _b) => write!(f, "and"),
            PrimOp::Or(_a, _b) => write!(f, "or"),
            PrimOp::Xor(_a, _b) => write!(f, "xor"),
            PrimOp::Andr(_a) => write!(f, "andr"),
            PrimOp::Orr(_a) => write!(f, "orr"),
            PrimOp::Xorr(_a) => write!(f, "xorr"),
            PrimOp::Cat(_a, _b) => write!(f, "cat"),
            PrimOp::Bits(_a, _b, _c) => write!(f, "bits"),
            PrimOp::Head(_a, _b) => write!(f, "head"),
            PrimOp::Tail(_a, _b) => write!(f, "tail"),
            PrimOp::Mux(_a, _b, _c) => write!(f, "mux"),
        }
    }
}

impl<T: Clone> PrimOp<T> {
    pub fn map<N: Clone>(&self, mut func: impl FnMut(&T) -> N) -> PrimOp<N> {
        match self {
            PrimOp::Add(a, b) => PrimOp::Add(func(a), func(b)),
            PrimOp::Sub(a, b) => PrimOp::Sub(func(a), func(b)),
            PrimOp::Mul(a, b) => PrimOp::Mul(func(a), func(b)),
            PrimOp::Div(a, b) => PrimOp::Div(func(a), func(b)),
            PrimOp::Rem(a, b) => PrimOp::Rem(func(a), func(b)),
            PrimOp::Lt(a, b) => PrimOp::Lt(func(a), func(b)),
            PrimOp::Leq(a, b) => PrimOp::Leq(func(a), func(b)),
            PrimOp::Gt(a, b) => PrimOp::Gt(func(a), func(b)),
            PrimOp::Geq(a, b) => PrimOp::Geq(func(a), func(b)),
            PrimOp::Eq(a, b) => PrimOp::Eq(func(a), func(b)),
            PrimOp::Neq(a, b) => PrimOp::Neq(func(a), func(b)),
            PrimOp::Pad(a, b) => PrimOp::Pad(func(a), func(b)),
            PrimOp::AsUInt(a, b) => PrimOp::AsUInt(func(a), func(b)),
            PrimOp::AsSInt(a, b) => PrimOp::AsSInt(func(a), func(b)),
            PrimOp::AsClock(a) => PrimOp::AsClock(func(a)),
            PrimOp::AsAsyncReset(a) => PrimOp::AsAsyncReset(func(a)),
            PrimOp::Shl(a, b) => PrimOp::Shl(func(a), func(b)),
            PrimOp::Shr(a, b) => PrimOp::Shr(func(a), func(b)),
            PrimOp::Dshl(a, b) => PrimOp::Dshl(func(a), func(b)),
            PrimOp::Dshr(a, b) => PrimOp::Dshr(func(a), func(b)),
            PrimOp::Cvt(a) => PrimOp::Cvt(func(a)),
            PrimOp::Neg(a) => PrimOp::Neg(func(a)),
            PrimOp::Not(a) => PrimOp::Not(func(a)),
            PrimOp::And(a, b) => PrimOp::And(func(a), func(b)),
            PrimOp::Or(a, b) => PrimOp::Or(func(a), func(b)),
            PrimOp::Xor(a, b) => PrimOp::Xor(func(a), func(b)),
            PrimOp::Andr(a) => PrimOp::Andr(func(a)),
            PrimOp::Orr(a) => PrimOp::Orr(func(a)),
            PrimOp::Xorr(a) => PrimOp::Xorr(func(a)),
            PrimOp::Cat(a, b) => PrimOp::Cat(func(a), func(b)),
            PrimOp::Bits(a, b, c) => PrimOp::Bits(func(a), func(b), func(c)),
            PrimOp::Head(a, b) => PrimOp::Head(func(a), func(b)),
            PrimOp::Tail(a, b) => PrimOp::Tail(func(a), func(b)),
            PrimOp::Mux(a, b, c) => PrimOp::Mux(func(a), func(b), func(c)),
        }
    }
}

impl PrimOp<Type> {
    pub fn out_type(&self) -> Type {
        match self {
            // Add
            PrimOp::Add(UInt(e1), UInt(e2)) => UInt(e1.max(e2) + 1),
            PrimOp::Add(SInt(e1), SInt(e2)) => SInt(e1.max(e2) + 1),
            PrimOp::Add(UInt(e1), SInt(e2)) => SInt(e1.max(e2) + 1),
            PrimOp::Add(SInt(e1), UInt(e2)) => SInt(e1.max(e2) + 1),

            // Sub
            PrimOp::Sub(UInt(e1), UInt(e2)) => UInt(e1.max(e2) + 1),
            PrimOp::Sub(SInt(e1), SInt(e2)) => SInt(e1.max(e2) + 1),
            PrimOp::Sub(UInt(e1), SInt(e2)) => SInt(e1.max(e2) + 1),
            PrimOp::Sub(SInt(e1), UInt(e2)) => SInt(e1.max(e2) + 1),

            // Mul
            PrimOp::Mul(UInt(e1), UInt(e2)) => UInt(e1 + e2),
            PrimOp::Mul(SInt(e1), SInt(e2)) => SInt(e1 + e2),
            PrimOp::Mul(UInt(e1), SInt(e2)) => SInt(e1 + e2),
            PrimOp::Mul(SInt(e1), UInt(e2)) => SInt(e1 + e2),

            // Div
            PrimOp::Div(UInt(e1), UInt(_e2)) => UInt(*e1),
            PrimOp::Div(SInt(e1), SInt(_e2)) => SInt(e1 + 1),
            PrimOp::Div(UInt(e1), SInt(_e2)) => SInt(e1 + 1),
            PrimOp::Div(SInt(e1), UInt(_e2)) => SInt(*e1),

            // Mod
            // FIXME
            // Rem
            // FIXME

            // Lt
            PrimOp::Lt(_, _) => UInt(1),
            PrimOp::Leq(_, _) => UInt(1),
            PrimOp::Gt(_, _) => UInt(1),
            PrimOp::Geq(_, _) => UInt(1),
            PrimOp::Eq(_, _) => UInt(1),
            PrimOp::Neq(_, _) => UInt(1),

            // Pad
            PrimOp::Pad(UInt(e1), Const(n)) => UInt(*e1.max(n)),
            PrimOp::Pad(SInt(e1), Const(n)) => SInt(*e1.max(n)),
            PrimOp::Pad(UInt(_e1), _) => panic!("Pad width must be a constant"),

            // asUInt
            // FIXME
            // asSInt
            // FIXME
            // asClock
            // FIXME

            // shl
            PrimOp::Shl(UInt(e1), Const(n)) => UInt(e1 + n),
            PrimOp::Shl(SInt(e1), Const(n)) => SInt(e1 + n),

            // shr
            PrimOp::Shr(UInt(e1), Const(n)) => {
                assert!(e1 >= n);
                UInt(e1 - n)
            }
            PrimOp::Shr(SInt(e1), Const(n)) => {
                assert!(e1 >= n);
                SInt(e1 - n)
            }

            // dshl
            PrimOp::Dshl(UInt(e1), UInt(e2)) => UInt(e1 + 2_u64.pow(*e2 as u32)),
            PrimOp::Dshl(SInt(e1), UInt(e2)) => SInt(e1 + 2_u64.pow(*e2 as u32)),
            PrimOp::Dshl(_, _) => panic!("Invalid dshl op: {}", self),

            // dshr
            PrimOp::Dshr(UInt(e1), UInt(_e2)) => UInt(*e1),
            PrimOp::Dshr(SInt(e1), UInt(_e2)) => SInt(*e1),
            PrimOp::Dshr(_, _) => panic!("Invalid dshr op: {}", self),

            // and or xor
            PrimOp::And(UInt(e1), UInt(e2)) => UInt(*e1.max(e2)),
            PrimOp::And(SInt(e1), SInt(e2)) => UInt(*e1.max(e2)),
            PrimOp::And(UInt(e1), SInt(e2)) => UInt(*e1.max(e2)),
            PrimOp::And(SInt(e1), UInt(e2)) => UInt(*e1.max(e2)),
            PrimOp::Or(UInt(e1), UInt(e2)) => UInt(*e1.max(e2)),
            PrimOp::Or(SInt(e1), SInt(e2)) => UInt(*e1.max(e2)),
            PrimOp::Or(UInt(e1), SInt(e2)) => UInt(*e1.max(e2)),
            PrimOp::Or(SInt(e1), UInt(e2)) => UInt(*e1.max(e2)),
            PrimOp::Xor(UInt(e1), UInt(e2)) => UInt(*e1.max(e2)),
            PrimOp::Xor(SInt(e1), SInt(e2)) => UInt(*e1.max(e2)),
            PrimOp::Xor(UInt(e1), SInt(e2)) => UInt(*e1.max(e2)),
            PrimOp::Xor(SInt(e1), UInt(e2)) => UInt(*e1.max(e2)),

            // not
            PrimOp::Not(UInt(e1)) => UInt(*e1),
            PrimOp::Not(SInt(e1)) => UInt(*e1),

            // Bits
            PrimOp::Bits(UInt(_e1), Const(n), Const(m)) => UInt(*n - *m + 1),
            PrimOp::Bits(SInt(_e1), Const(n), Const(m)) => UInt(*n - *m + 1),

            // Head
            PrimOp::Head(UInt(_e1), Const(n)) => UInt(*n),
            PrimOp::Head(SInt(_e1), Const(n)) => UInt(*n),

            // Tail
            PrimOp::Tail(UInt(e1), Const(n)) => UInt(*e1 - *n),
            PrimOp::Tail(SInt(e1), Const(n)) => UInt(*e1 - *n),

            // Mux
            PrimOp::Mux(UInt(1), UInt(e1), UInt(e2)) => UInt(*e1.max(e2)),
            PrimOp::Mux(UInt(1), SInt(e1), SInt(e2)) => SInt(*e1.max(e2)),
            PrimOp::Mux(_, _, _) => panic!("Mux condition must be a UInt(1)"),

            _ => panic!("Unknown PrimOp {}", self),
        }
    }
}
impl PrimOp<NodeIx> {
    pub fn update_reference(&mut self, orig: NodeIx, new: NodeIx) {
        *self = match self {
            PrimOp::Add(a, b) => PrimOp::Add(
                if a == &orig { new } else { *a },
                if b == &orig { new } else { *b },
            ),
            PrimOp::Sub(a, b) => PrimOp::Sub(
                if a == &orig { new } else { *a },
                if b == &orig { new } else { *b },
            ),
            PrimOp::Mul(a, b) => PrimOp::Mul(
                if a == &orig { new } else { *a },
                if b == &orig { new } else { *b },
            ),
            PrimOp::Div(a, b) => PrimOp::Div(
                if a == &orig { new } else { *a },
                if b == &orig { new } else { *b },
            ),
            PrimOp::Rem(a, b) => PrimOp::Rem(
                if a == &orig { new } else { *a },
                if b == &orig { new } else { *b },
            ),
            PrimOp::Lt(a, b) => PrimOp::Lt(
                if a == &orig { new } else { *a },
                if b == &orig { new } else { *b },
            ),
            PrimOp::Leq(a, b) => PrimOp::Leq(
                if a == &orig { new } else { *a },
                if b == &orig { new } else { *b },
            ),
            PrimOp::Gt(a, b) => PrimOp::Gt(
                if a == &orig { new } else { *a },
                if b == &orig { new } else { *b },
            ),
            PrimOp::Geq(a, b) => PrimOp::Geq(
                if a == &orig { new } else { *a },
                if b == &orig { new } else { *b },
            ),
            PrimOp::Eq(a, b) => PrimOp::Eq(
                if a == &orig { new } else { *a },
                if b == &orig { new } else { *b },
            ),
            PrimOp::Neq(a, b) => PrimOp::Neq(
                if a == &orig { new } else { *a },
                if b == &orig { new } else { *b },
            ),
            PrimOp::Pad(a, b) => PrimOp::Pad(
                if a == &orig { new } else { *a },
                if b == &orig { new } else { *b },
            ),
            PrimOp::AsUInt(a, b) => PrimOp::AsUInt(
                if a == &orig { new } else { *a },
                if b == &orig { new } else { *b },
            ),
            PrimOp::AsSInt(a, b) => PrimOp::AsSInt(
                if a == &orig { new } else { *a },
                if b == &orig { new } else { *b },
            ),
            PrimOp::Shl(a, b) => PrimOp::Shl(
                if a == &orig { new } else { *a },
                if b == &orig { new } else { *b },
            ),
            PrimOp::Shr(a, b) => PrimOp::Shr(
                if a == &orig { new } else { *a },
                if b == &orig { new } else { *b },
            ),
            PrimOp::Dshl(a, b) => PrimOp::Dshl(
                if a == &orig { new } else { *a },
                if b == &orig { new } else { *b },
            ),
            PrimOp::Dshr(a, b) => PrimOp::Dshr(
                if a == &orig { new } else { *a },
                if b == &orig { new } else { *b },
            ),
            PrimOp::Cvt(a) => PrimOp::Cvt(if a == &orig { new } else { *a }),
            PrimOp::And(a, b) => PrimOp::And(
                if a == &orig { new } else { *a },
                if b == &orig { new } else { *b },
            ),
            PrimOp::Or(a, b) => PrimOp::Or(
                if a == &orig { new } else { *a },
                if b == &orig { new } else { *b },
            ),
            PrimOp::Xor(a, b) => PrimOp::Xor(
                if a == &orig { new } else { *a },
                if b == &orig { new } else { *b },
            ),
            PrimOp::Not(a) => PrimOp::Not(if a == &orig { new } else { *a }),
            PrimOp::Cat(a, b) => PrimOp::Cat(
                if a == &orig { new } else { *a },
                if b == &orig { new } else { *b },
            ),
            PrimOp::Head(a, b) => PrimOp::Head(
                if a == &orig { new } else { *a },
                if b == &orig { new } else { *b },
            ),
            PrimOp::Tail(a, b) => PrimOp::Tail(
                if a == &orig { new } else { *a },
                if b == &orig { new } else { *b },
            ),
            PrimOp::Bits(a, b, c) => PrimOp::Bits(
                if a == &orig { new } else { *a },
                if b == &orig { new } else { *b },
                if c == &orig { new } else { *c },
            ),
            PrimOp::Mux(a, b, c) => PrimOp::Mux(
                if a == &orig { new } else { *a },
                if b == &orig { new } else { *b },
                if c == &orig { new } else { *c },
            ),
            PrimOp::AsClock(a) => PrimOp::AsClock(if a == &orig { new } else { *a }),
            PrimOp::AsAsyncReset(a) => PrimOp::AsAsyncReset(if a == &orig { new } else { *a }),
            PrimOp::Neg(a) => PrimOp::Neg(if a == &orig { new } else { *a }),
            PrimOp::Andr(a) => PrimOp::Andr(if a == &orig { new } else { *a }),
            PrimOp::Orr(a) => PrimOp::Orr(if a == &orig { new } else { *a }),
            PrimOp::Xorr(a) => PrimOp::Xorr(if a == &orig { new } else { *a }),
        }
    }
}

impl WithCheckReferences for PrimOp<NodeIx> {
    fn reference_to_predecessors(&self) -> Vec<NodeIx> {
        match self {
            PrimOp::Add(a, b) => vec![*a, *b],
            PrimOp::Sub(a, b) => vec![*a, *b],
            PrimOp::Mul(a, b) => vec![*a, *b],
            PrimOp::Div(a, b) => vec![*a, *b],
            PrimOp::Rem(a, b) => vec![*a, *b],
            PrimOp::Lt(a, b) => vec![*a, *b],
            PrimOp::Leq(a, b) => vec![*a, *b],
            PrimOp::Gt(a, b) => vec![*a, *b],
            PrimOp::Geq(a, b) => vec![*a, *b],
            PrimOp::Eq(a, b) => vec![*a, *b],
            PrimOp::Neq(a, b) => vec![*a, *b],
            PrimOp::Pad(a, b) => vec![*a, *b],
            PrimOp::AsUInt(a, b) => vec![*a, *b],
            PrimOp::AsSInt(a, b) => vec![*a, *b],
            PrimOp::AsClock(a) => vec![*a],
            PrimOp::AsAsyncReset(a) => vec![*a],
            PrimOp::Shl(a, b) => vec![*a, *b],
            PrimOp::Shr(a, b) => vec![*a, *b],
            PrimOp::Dshl(a, b) => vec![*a, *b],
            PrimOp::Dshr(a, b) => vec![*a, *b],
            PrimOp::Cvt(a) => vec![*a],
            PrimOp::Neg(a) => vec![*a],
            PrimOp::Not(a) => vec![*a],
            PrimOp::And(a, b) => vec![*a, *b],
            PrimOp::Or(a, b) => vec![*a, *b],
            PrimOp::Xor(a, b) => vec![*a, *b],
            PrimOp::Andr(a) => vec![*a],
            PrimOp::Orr(a) => vec![*a],
            PrimOp::Xorr(a) => vec![*a],
            PrimOp::Cat(a, b) => vec![*a, *b],
            PrimOp::Bits(a, b, c) => vec![*a, *b, *c],
            PrimOp::Head(a, b) => vec![*a, *b],
            PrimOp::Tail(a, b) => vec![*a, *b],
            PrimOp::Mux(a, b, c) => vec![*a, *b, *c],
        }
    }

    fn reference_to_successors(&self) -> Vec<NodeIx> {
        todo!()
    }
}
