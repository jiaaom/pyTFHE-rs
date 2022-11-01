use serde::{Deserialize, Serialize};
use serde_json::Result;
use serde_json::Value;
use std::collections::HashMap;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Circuit {
    pub creator: String,
    pub modules: HashMap<String, Module>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Module {
    pub attributes: HashMap<String, String>,
    pub ports: HashMap<String, Port>,
    pub cells: HashMap<String, Cell>,
    pub netnames: HashMap<String, Netname>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Port {
    pub direction: String,
    pub bits: Vec<usize>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Cell {
    pub hide_name: usize,
    #[serde(rename = "type")]
    pub type_: String,
    pub parameters: HashMap<String, String>,
    pub attributes: HashMap<String, String>,
    pub port_directions: HashMap<String, String>,
    pub connections: HashMap<String, Vec<usize>>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Netname {
    pub hide_name: usize,
    pub bits: Vec<usize>,
    pub attributes: HashMap<String, String>,
}
