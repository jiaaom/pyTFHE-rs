use serde::{Deserialize, Deserializer, Serialize};
use std::collections::HashMap;
use std::str::FromStr;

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
pub enum BitName {
    Id(usize),
    Str(String),
}

impl FromStr for BitName {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s.starts_with('[') && s.ends_with(']') {
            let s = s.trim_start_matches('[').trim_end_matches(']');
            let s = s.parse::<usize>().map_err(|e| e.to_string())?;
            Ok(BitName::Id(s))
        } else {
            Ok(BitName::Str(s.to_string()))
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Netname {
    pub hide_name: usize,
    // #[serde(deserialize_with = "deserialize_u64_or_empty_string")]
    pub bits: Vec<usize>,
    pub attributes: HashMap<String, String>,
}
