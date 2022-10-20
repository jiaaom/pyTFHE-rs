use num::bigint::BigInt;

#[derive(Debug)]
pub enum Direction {
    Input,
    Output
}

#[derive(Debug)]
pub enum Type {
    Clock,
    AsyncReset,
    Reset,
    UInt(u64),
    SInt(u64)
}

#[derive(Debug)]
pub enum ID{
    FieldID(String, String),
    ID(String)
}

#[derive(Debug)]
pub enum PrimOp<T> {
    Add(T, T),
    Sub(T, T),
    Mul(T, T),
    Div(T, T),
    Lt(T, T),
    Leq(T, T),
    Gt(T, T),
    Geq(T, T),
    Eq(T, T),
    Neq(T, T),
    And(T, T),
    Or(T, T),
    Xor(T, T),
    Not(T),
    Shl(T, T),
    Shr(T, T),
    Bits(T, T, T),
    Head(T, T),
    Tail(T, T),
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

#[derive(Debug)]
pub enum Statement {
    Connect{ sink: ID, source: Expression, info: String },
    Node{ id: ID, expr: Expression, info: String },
}

#[derive(Debug)]
pub struct Port {
    pub dir: Direction,
    pub id: String,
    pub tpe: Type
}

#[derive(Debug)]
pub enum Module {
    Module{ id: String, ports: Vec<Port>, statements: Vec<Statement> },
    ExtModule{ id: String, ports: Vec<Port> }
}

#[derive(Debug)]
pub struct Circuit {
    pub main: String,
    pub modules: Vec<Module>
}
