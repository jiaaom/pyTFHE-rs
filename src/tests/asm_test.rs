use crate::backends::lut::lut_asm_gen::WithConvertToLUTAsm;
use crate::backends::lut::lut_map::{lut_map, dff_map};
use crate::common::compression::{read_compressed, write_compressed};
use crate::frontends::yosys::yosys_json::FromYosysJson;
use crate::ir::graph_ir::ModuleGraph;
use crate::passes::clean::{clean_io, clean_wires};
use crate::passes::io_map::io_map;
use crate::runner::simulate::fuzzing::RandomInputGen;
use crate::runner::simulate::lut_sim::lut_sim;
use std::fs;
use crate::ir::check::check_reference_ok;

#[test]
fn test_lut_to_bytes() {
    let json_str = fs::read_to_string("test_files/Counter.gates.json").expect("Unable to read file");
    let mut mod_g = ModuleGraph::from_yosys_json(json_str);
	dff_map(&mut mod_g).unwrap();
    lut_map(&mut mod_g).unwrap();
    io_map(&mut mod_g).unwrap();
	clean_wires(&mut mod_g).unwrap();
	check_reference_ok(&mod_g).unwrap();
	let dot_str = mod_g.to_dot();
	fs::write("test_files/Counter.gates.dot", dot_str).unwrap();

    let asm_bytes = mod_g.to_lut_asm_bytes();
    println!("Bytes: {:?}", asm_bytes);
}

#[test]
fn test_lut_asm_save_load() {
    fn verify_node_predecessors(mod_g: &mut ModuleGraph, node_name: String) {
        // filter nodes
        let nodes = mod_g
            .graph
            .node_indices()
            .filter(|n| mod_g.node_weight(*n).unwrap().id == node_name)
            .collect::<Vec<_>>();

        // get predecessors of nodes
        for n in nodes {
            let predecessors = mod_g
                .graph
                .neighbors_directed(n, petgraph::Direction::Incoming)
                .collect::<Vec<_>>();
            let node_weight = mod_g.node_weight(n).unwrap();
            println!(
                "Predecessors of {}({:?}): {:?}",
                mod_g.node_weight(n).unwrap().id,
                node_weight,
                predecessors
            );
        }
        println!("");
    }
    let json_str = fs::read_to_string("test_files/Sum3D.gates.json").expect("Unable to read file");
    let mut mod_g = ModuleGraph::from_yosys_json(json_str);
    verify_node_predecessors(&mut mod_g, "io_sumOut[31]".to_string());
    lut_map(&mut mod_g).unwrap();
    verify_node_predecessors(&mut mod_g, "io_sumOut[31]".to_string());
    io_map(&mut mod_g).unwrap();
    verify_node_predecessors(&mut mod_g, "io_sumOut[31]".to_string());
    clean_wires(&mut mod_g).unwrap();
    // clean_io(&mut mod_g).unwrap();
    verify_node_predecessors(&mut mod_g, "io_sumOut[31]".to_string());

    let _input_map = mod_g.generate_random_input();
    let asm_bytes = mod_g.to_lut_asm_bytes();

    // println!("{:?}", mod_g.graph);

    write_compressed("test_files/Sum3D.tasm".to_string(), asm_bytes).unwrap();
    let loaded_asm_bytes = read_compressed("test_files/Sum3D.tasm".to_string()).unwrap();

    let mod_g_ix_map = ModuleGraph::from_lut_asm_bytes(&*loaded_asm_bytes);
    let mut mod_g2 = mod_g_ix_map.mod_g;
    // println!("Mod Graph: {:?}", mod_g2.graph);
    // save dot to file
    let input_map = mod_g2.generate_random_input();
    let _states = lut_sim(&mut mod_g2, input_map).unwrap();
    // println!("states: {:?}", states)
}

#[test]
fn test_compression() {
    let mut random_bytes = Vec::new();
    for _i in 0..1000 {
        random_bytes.push(rand::random::<u8>());
    }

    let fname = "test_files/random_bytes".to_string();
    write_compressed(fname.clone(), random_bytes.clone()).unwrap();
    let read_bytes = read_compressed(fname).unwrap();
    assert_eq!(random_bytes, read_bytes);
}
