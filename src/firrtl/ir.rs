use num::bigint::BigInt;

#[derive(Debug)]
pub enum Direction {
    Input,
    Output,
}

#[derive(Debug)]
pub enum Type {
    Clock,
    AsyncReset,
    Reset,
    UInt(u64),
    SInt(u64),
    Unknown
}

impl Clone for Type {
    fn clone(&self) -> Self {
        match self {
            Type::Clock => Type::Clock,
            Type::AsyncReset => Type::AsyncReset,
            Type::Reset => Type::Reset,
            Type::UInt(width) => Type::UInt(*width),
            Type::SInt(width) => Type::SInt(*width),
            Type::Unknown => Type::Unknown,
        }
    }
}

#[derive(Debug)]
pub enum ID {
    FieldID(String, String),
    ID(String),
}

impl ID {
    pub fn to_string(&self) -> String {
        match self {
            ID::FieldID(id, field) => format!("{}.{}", id, field),
            ID::ID(id) => id.clone(),
        }
    }
}

impl Clone for ID {
    fn clone(&self) -> Self {
        match self {
            ID::FieldID(a, b) => ID::FieldID(a.clone(), b.clone()),
            ID::ID(a) => ID::ID(a.clone())
        }
    }
}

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
}

impl Clone for PrimOp<Box<Expression>> {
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
        }
    }
}



#[derive(Debug)]
pub enum Expression {
    Ref(ID),
    Literal(Type, BigInt),
    IntLit(BigInt),
    // PrimOp(String, Vec<Expression>),
    Op(PrimOp<Box<Expression>>),
    Mux(Box<Expression>, Box<Expression>, Box<Expression>),
}

impl Clone for Expression {
    fn clone(&self) -> Self {
        match self {
            Expression::Ref(id) => Expression::Ref(id.clone()),
            Expression::Literal(t, i) => Expression::Literal(t.clone(), i.clone()),
            Expression::IntLit(i) => Expression::IntLit(i.clone()),
            Expression::Op(op) => Expression::Op(op.clone()),
            Expression::Mux(cond, t, f) => Expression::Mux(cond.clone(), t.clone(), f.clone()),
        }
    }
}

#[derive(Debug)]
pub enum Statement {
    Connect { sink: ID, source: Expression, info: String },
    Node { id: ID, expr: Expression, info: String },
}

#[derive(Debug)]
pub struct Port {
    pub dir: Direction,
    pub id: String,
    pub tpe: Type,
}

#[derive(Debug)]
pub enum Module {
    Module { id: String, ports: Vec<Port>, statements: Vec<Statement> },
    ExtModule { id: String, ports: Vec<Port> },
}

impl Module {
    pub fn get_ports(&self) -> &Vec<Port> {
        match self {
            Module::Module { ports, .. } => ports,
            Module::ExtModule { ports, .. } => ports,
        }
    }

}

#[derive(Debug)]
pub struct Circuit {
    pub main: String,
    pub modules: Vec<Module>,
}
