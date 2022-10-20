use crate::firrtl::ir::Circuit;
use crate::firrtl::ir::Module::ExtModule;
use crate::graph_ir::graph::GraphIR;

pub fn translate_module(module: &Circuit) -> GraphIR {
    let mut graph = GraphIR::new();
    graph
}

pub fn translate_circuit(c: Circuit) -> GraphIR {
    let main = c.main;
    let modules: Vec<_> = c.modules.into_iter().filter(|m| !matches!(m, ExtModule { id, ports })).collect();
    let g = GraphIR::new();
    g
}