use crate::backends::lut::lut_map::lut_map;
use crate::frontends::yosys::yosys_json::FromYosysJson;
use crate::frontends::yosys::yosys_op_map::yosys_op_map;
use crate::graph_ir::check::check_reference_ok;
use crate::graph_ir::graph_ir::ModuleGraph;
use crate::passes::clean::clean_wires;
use crate::passes::io_map::io_map;
use crate::runner::simulate::fuzzing::*;
use crate::runner::simulate::lut_sim::lut_sim;
use std::fs;

#[test]
fn test_lut_sim() {
    let json_str = fs::read_to_string("test_files/Adder.gates.json").expect("Unable to read file");
    let mut mod_g = ModuleGraph::from_yosys_json(json_str);
    lut_map(&mut mod_g).unwrap();
    io_map(&mut mod_g).unwrap();
    clean_wires(&mut mod_g).unwrap();
    #[cfg(debug_assertions)]
    check_reference_ok(&mod_g).unwrap();

    let input_map = mod_g.generate_random_input();
    let states = lut_sim(&mut mod_g, input_map).unwrap();
    println!("states: {:?}", states);
}
