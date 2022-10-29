use std::fmt;

use crate::firrtl::ir::Type;
use crate::firrtl::ir::Type::{Const, SInt, UInt};
use crate::graph_ir::graph::NodeIx;

#[derive(Debug)]
pub enum PrimOp<T> {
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

impl<T: Clone> Clone for PrimOp<T> {
    fn clone(&self) -> Self {
        match self {
            PrimOp::Add(a, b) => PrimOp::Add(a.clone(), b.clone()),
            PrimOp::Sub(a, b) => PrimOp::Sub(a.clone(), b.clone()),
            PrimOp::Mul(a, b) => PrimOp::Mul(a.clone(), b.clone()),
            PrimOp::Div(a, b) => PrimOp::Div(a.clone(), b.clone()),
            PrimOp::Rem(a, b) => PrimOp::Rem(a.clone(), b.clone()),
            PrimOp::Lt(a, b) => PrimOp::Lt(a.clone(), b.clone()),
            PrimOp::Leq(a, b) => PrimOp::Leq(a.clone(), b.clone()),
            PrimOp::Gt(a, b) => PrimOp::Gt(a.clone(), b.clone()),
            PrimOp::Geq(a, b) => PrimOp::Geq(a.clone(), b.clone()),
            PrimOp::Eq(a, b) => PrimOp::Eq(a.clone(), b.clone()),
            PrimOp::Neq(a, b) => PrimOp::Neq(a.clone(), b.clone()),
            PrimOp::Pad(a, b) => PrimOp::Pad(a.clone(), b.clone()),
            PrimOp::AsUInt(a, b) => PrimOp::AsUInt(a.clone(), b.clone()),
            PrimOp::AsSInt(a, b) => PrimOp::AsSInt(a.clone(), b.clone()),
            PrimOp::AsClock(a) => PrimOp::AsClock(a.clone()),
            PrimOp::AsAsyncReset(a) => PrimOp::AsAsyncReset(a.clone()),
            PrimOp::Shl(a, b) => PrimOp::Shl(a.clone(), b.clone()),
            PrimOp::Shr(a, b) => PrimOp::Shr(a.clone(), b.clone()),
            PrimOp::Dshl(a, b) => PrimOp::Dshl(a.clone(), b.clone()),
            PrimOp::Dshr(a, b) => PrimOp::Dshr(a.clone(), b.clone()),
            PrimOp::Cvt(a) => PrimOp::Cvt(a.clone()),
            PrimOp::Neg(a) => PrimOp::Neg(a.clone()),
            PrimOp::Not(a) => PrimOp::Not(a.clone()),
            PrimOp::And(a, b) => PrimOp::And(a.clone(), b.clone()),
            PrimOp::Or(a, b) => PrimOp::Or(a.clone(), b.clone()),
            PrimOp::Xor(a, b) => PrimOp::Xor(a.clone(), b.clone()),
            PrimOp::Andr(a) => PrimOp::Andr(a.clone()),
            PrimOp::Orr(a) => PrimOp::Orr(a.clone()),
            PrimOp::Xorr(a) => PrimOp::Xorr(a.clone()),
            PrimOp::Cat(a, b) => PrimOp::Cat(a.clone(), b.clone()),
            PrimOp::Bits(a, b, c) => PrimOp::Bits(a.clone(), b.clone(), c.clone()),
            PrimOp::Head(a, b) => PrimOp::Head(a.clone(), b.clone()),
            PrimOp::Tail(a, b) => PrimOp::Tail(a.clone(), b.clone()),
            PrimOp::Mux(a, b, c) => PrimOp::Mux(a.clone(), b.clone(), c.clone()),
        }
    }
}

impl<T> fmt::Display for PrimOp<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> fmt::Result {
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
            _ => write!(f, "Unknown OP"),
        }
    }
}

impl<T> PrimOp<T> {
    pub fn map<N>(&self, mut func: impl FnMut(&T) -> N) -> PrimOp<N> {
        match self {
            PrimOp::Add(a, b) => PrimOp::Add(func(a.clone()), func(b.clone())),
            PrimOp::Sub(a, b) => PrimOp::Sub(func(a.clone()), func(b.clone())),
            PrimOp::Mul(a, b) => PrimOp::Mul(func(a.clone()), func(b.clone())),
            PrimOp::Div(a, b) => PrimOp::Div(func(a.clone()), func(b.clone())),
            PrimOp::Rem(a, b) => PrimOp::Rem(func(a.clone()), func(b.clone())),
            PrimOp::Lt(a, b) => PrimOp::Lt(func(a.clone()), func(b.clone())),
            PrimOp::Leq(a, b) => PrimOp::Leq(func(a.clone()), func(b.clone())),
            PrimOp::Gt(a, b) => PrimOp::Gt(func(a.clone()), func(b.clone())),
            PrimOp::Geq(a, b) => PrimOp::Geq(func(a.clone()), func(b.clone())),
            PrimOp::Eq(a, b) => PrimOp::Eq(func(a.clone()), func(b.clone())),
            PrimOp::Neq(a, b) => PrimOp::Neq(func(a.clone()), func(b.clone())),
            PrimOp::Pad(a, b) => PrimOp::Pad(func(a.clone()), func(b.clone())),
            PrimOp::AsUInt(a, b) => PrimOp::AsUInt(func(a.clone()), func(b.clone())),
            PrimOp::AsSInt(a, b) => PrimOp::AsSInt(func(a.clone()), func(b.clone())),
            PrimOp::AsClock(a) => PrimOp::AsClock(func(a.clone())),
            PrimOp::AsAsyncReset(a) => PrimOp::AsAsyncReset(func(a.clone())),
            PrimOp::Shl(a, b) => PrimOp::Shl(func(a.clone()), func(b.clone())),
            PrimOp::Shr(a, b) => PrimOp::Shr(func(a.clone()), func(b.clone())),
            PrimOp::Dshl(a, b) => PrimOp::Dshl(func(a.clone()), func(b.clone())),
            PrimOp::Dshr(a, b) => PrimOp::Dshr(func(a.clone()), func(b.clone())),
            PrimOp::Cvt(a) => PrimOp::Cvt(func(a.clone())),
            PrimOp::Neg(a) => PrimOp::Neg(func(a.clone())),
            PrimOp::Not(a) => PrimOp::Not(func(a.clone())),
            PrimOp::And(a, b) => PrimOp::And(func(a.clone()), func(b.clone())),
            PrimOp::Or(a, b) => PrimOp::Or(func(a.clone()), func(b.clone())),
            PrimOp::Xor(a, b) => PrimOp::Xor(func(a.clone()), func(b.clone())),
            PrimOp::Andr(a) => PrimOp::Andr(func(a.clone())),
            PrimOp::Orr(a) => PrimOp::Orr(func(a.clone())),
            PrimOp::Xorr(a) => PrimOp::Xorr(func(a.clone())),
            PrimOp::Cat(a, b) => PrimOp::Cat(func(a.clone()), func(b.clone())),
            PrimOp::Bits(a, b, c) => {
                PrimOp::Bits(func(a.clone()), func(b.clone()), func(c.clone()))
            }
            PrimOp::Head(a, b) => PrimOp::Head(func(a.clone()), func(b.clone())),
            PrimOp::Tail(a, b) => PrimOp::Tail(func(a.clone()), func(b.clone())),
            PrimOp::Mux(a, b, c) => PrimOp::Mux(func(a.clone()), func(b.clone()), func(c.clone())),
            _ => panic!("Unknown PrimOp"),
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
                assert_eq!(e1 >= n, true);
                UInt(e1 - n)
            }
            PrimOp::Shr(SInt(e1), Const(n)) => {
                assert_eq!(e1 >= n, true);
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
                if a == &orig { new.clone() } else { a.clone() },
                if b == &orig { new.clone() } else { b.clone() },
            ),
            PrimOp::Sub(a, b) => PrimOp::Sub(
                if a == &orig { new.clone() } else { a.clone() },
                if b == &orig { new.clone() } else { b.clone() },
            ),
            PrimOp::Mul(a, b) => PrimOp::Mul(
                if a == &orig { new.clone() } else { a.clone() },
                if b == &orig { new.clone() } else { b.clone() },
            ),
            PrimOp::Div(a, b) => PrimOp::Div(
                if a == &orig { new.clone() } else { a.clone() },
                if b == &orig { new.clone() } else { b.clone() },
            ),
            PrimOp::Rem(a, b) => PrimOp::Rem(
                if a == &orig { new.clone() } else { a.clone() },
                if b == &orig { new.clone() } else { b.clone() },
            ),
            PrimOp::Lt(a, b) => PrimOp::Lt(
                if a == &orig { new.clone() } else { a.clone() },
                if b == &orig { new.clone() } else { b.clone() },
            ),
            PrimOp::Leq(a, b) => PrimOp::Leq(
                if a == &orig { new.clone() } else { a.clone() },
                if b == &orig { new.clone() } else { b.clone() },
            ),
            PrimOp::Gt(a, b) => PrimOp::Gt(
                if a == &orig { new.clone() } else { a.clone() },
                if b == &orig { new.clone() } else { b.clone() },
            ),
            PrimOp::Geq(a, b) => PrimOp::Geq(
                if a == &orig { new.clone() } else { a.clone() },
                if b == &orig { new.clone() } else { b.clone() },
            ),
            PrimOp::Eq(a, b) => PrimOp::Eq(
                if a == &orig { new.clone() } else { a.clone() },
                if b == &orig { new.clone() } else { b.clone() },
            ),
            PrimOp::Neq(a, b) => PrimOp::Neq(
                if a == &orig { new.clone() } else { a.clone() },
                if b == &orig { new.clone() } else { b.clone() },
            ),
            PrimOp::Pad(a, b) => PrimOp::Pad(
                if a == &orig { new.clone() } else { a.clone() },
                if b == &orig { new.clone() } else { b.clone() },
            ),
            PrimOp::AsUInt(a, b) => PrimOp::AsUInt(
                if a == &orig { new.clone() } else { a.clone() },
                if b == &orig { new.clone() } else { b.clone() },
            ),
            PrimOp::AsSInt(a, b) => PrimOp::AsSInt(
                if a == &orig { new.clone() } else { a.clone() },
                if b == &orig { new.clone() } else { b.clone() },
            ),
            PrimOp::Shl(a, b) => PrimOp::Shl(
                if a == &orig { new.clone() } else { a.clone() },
                if b == &orig { new.clone() } else { b.clone() },
            ),
            PrimOp::Shr(a, b) => PrimOp::Shr(
                if a == &orig { new.clone() } else { a.clone() },
                if b == &orig { new.clone() } else { b.clone() },
            ),
            PrimOp::Dshl(a, b) => PrimOp::Dshl(
                if a == &orig { new.clone() } else { a.clone() },
                if b == &orig { new.clone() } else { b.clone() },
            ),
            PrimOp::Dshr(a, b) => PrimOp::Dshr(
                if a == &orig { new.clone() } else { a.clone() },
                if b == &orig { new.clone() } else { b.clone() },
            ),
            PrimOp::Cvt(a) => PrimOp::Cvt(if a == &orig { new.clone() } else { a.clone() }),
            PrimOp::And(a, b) => PrimOp::And(
                if a == &orig { new.clone() } else { a.clone() },
                if b == &orig { new.clone() } else { b.clone() },
            ),
            PrimOp::Or(a, b) => PrimOp::Or(
                if a == &orig { new.clone() } else { a.clone() },
                if b == &orig { new.clone() } else { b.clone() },
            ),
            PrimOp::Xor(a, b) => PrimOp::Xor(
                if a == &orig { new.clone() } else { a.clone() },
                if b == &orig { new.clone() } else { b.clone() },
            ),
            PrimOp::Not(a) => PrimOp::Not(if a == &orig { new.clone() } else { a.clone() }),
            PrimOp::Cat(a, b) => PrimOp::Cat(
                if a == &orig { new.clone() } else { a.clone() },
                if b == &orig { new.clone() } else { b.clone() },
            ),
            PrimOp::Head(a, b) => PrimOp::Head(
                if a == &orig { new.clone() } else { a.clone() },
                if b == &orig { new.clone() } else { b.clone() },
            ),
            PrimOp::Tail(a, b) => PrimOp::Tail(
                if a == &orig { new.clone() } else { a.clone() },
                if b == &orig { new.clone() } else { b.clone() },
            ),
            PrimOp::Bits(a, b, c) => PrimOp::Bits(
                if a == &orig { new.clone() } else { a.clone() },
                if b == &orig { new.clone() } else { b.clone() },
                if c == &orig { new.clone() } else { c.clone() },
            ),
            PrimOp::Mux(a, b, c) => PrimOp::Mux(
                if a == &orig { new.clone() } else { a.clone() },
                if b == &orig { new.clone() } else { b.clone() },
                if c == &orig { new.clone() } else { c.clone() },
            ),
            PrimOp::AsClock(a) => PrimOp::AsClock(if a == &orig { new.clone() } else { a.clone() }),
            PrimOp::AsAsyncReset(a) => {
                PrimOp::AsAsyncReset(if a == &orig { new.clone() } else { a.clone() })
            }
            PrimOp::Neg(a) => PrimOp::Neg(if a == &orig { new.clone() } else { a.clone() }),
            PrimOp::Andr(a) => PrimOp::Andr(if a == &orig { new.clone() } else { a.clone() }),
            PrimOp::Orr(a) => PrimOp::Orr(if a == &orig { new.clone() } else { a.clone() }),
            PrimOp::Xorr(a) => PrimOp::Xorr(if a == &orig { new.clone() } else { a.clone() }),
        }
    }
}
