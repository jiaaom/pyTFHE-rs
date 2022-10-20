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
pub enum Expression {
    Ref(ID),
    IntLit{ val: Vec<u8>, width: u64 }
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
