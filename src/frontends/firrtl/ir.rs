use crate::frontends::firrtl::op::PrimOp;
use num::bigint::BigInt;
use std::fmt::Display;

#[derive(Debug)]
pub enum Direction {
    Input,
    Output,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Type {
    Clock,
    AsyncReset,
    Reset,
    UInt(u64),
    SInt(u64),
    Const(u64),
    Unknown,
}

impl Type {
    pub fn get_width(&self) -> u64 {
        match self {
            Type::Clock => 1,
            Type::AsyncReset => 1,
            Type::Reset => 1,
            Type::UInt(i) => *i,
            Type::SInt(i) => *i,
            Type::Const(i) => *i,
            Type::Unknown => 0,
        }
    }
}

impl Display for Type {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Type::Clock => write!(f, "Clock"),
            Type::AsyncReset => write!(f, "AsyncReset"),
            Type::Reset => write!(f, "Reset"),
            Type::UInt(i) => write!(f, "UInt<{}>", i),
            Type::SInt(i) => write!(f, "SInt<{}>", i),
            Type::Const(i) => write!(f, "Const<{}>", i),
            Type::Unknown => write!(f, "Unknown"),
        }
    }
}

impl Clone for Type {
    fn clone(&self) -> Self {
        match self {
            Type::Clock => Type::Clock,
            Type::AsyncReset => Type::AsyncReset,
            Type::Reset => Type::Reset,
            Type::UInt(width) => Type::UInt(*width),
            Type::SInt(width) => Type::SInt(*width),
            Type::Const(width) => Type::Const(*width),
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
            ID::ID(a) => ID::ID(a.clone()),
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
    Connect {
        sink: ID,
        source: Expression,
        info: String,
    },
    Node {
        id: ID,
        expr: Expression,
        info: String,
    },
}

#[derive(Debug)]
pub struct Port {
    pub dir: Direction,
    pub id: String,
    pub tpe: Type,
}

#[derive(Debug)]
pub enum Module {
    Module {
        id: String,
        ports: Vec<Port>,
        statements: Vec<Statement>,
    },
    ExtModule {
        id: String,
        ports: Vec<Port>,
    },
}

impl Module {
    pub fn get_ports(&self) -> &Vec<Port> {
        match self {
            Module::Module { ports, .. } => ports,
            Module::ExtModule { ports, .. } => ports,
        }
    }

    pub fn get_id(&self) -> &String {
        match self {
            Module::Module { id, .. } => id,
            Module::ExtModule { id, .. } => id,
        }
    }
}

#[derive(Debug)]
pub struct Circuit {
    pub main: String,
    pub modules: Vec<Module>,
}
