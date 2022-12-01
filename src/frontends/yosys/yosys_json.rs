use crate::frontends::firrtl::ir::Type::UInt;
use crate::frontends::yosys::rtlil::Circuit;
use crate::ir::graph_ir::GraphIRNodeType::{Gather, Input, Inst, Scatter};
use crate::ir::graph_ir::{GraphIRNode, Instance, ModuleGraph, NodeIx};
use num::BigInt;
use std::collections::HashMap;

pub trait FromYosysJson {
    fn from_yosys_json(json: String) -> ModuleGraph;
}

impl FromYosysJson for ModuleGraph {
    fn from_yosys_json(json_str: String) -> ModuleGraph {
        let json_str = json_str.replace("\"0\"", "0");
        let json_str = json_str.replace("\"x\"", "0");
        let json_str = json_str.replace("\"1\"", "1");
        let c: Circuit = serde_json::from_str(&json_str).unwrap();
        let module_names = c.modules.keys().collect::<Vec<_>>();
        assert_eq!(module_names.len(), 1);
        let module_name = module_names[0];
        let m = c.modules.get(module_name).unwrap();
        let mut mod_g = ModuleGraph::new(module_name.clone());

        let mut net_namespace: HashMap<usize, NodeIx> = HashMap::new();
        // 1. Add all wires to the graph
        for n in &m.netnames {
            // add a wire node to the graph
            let name = n.0.clone();
            let bits = n.1.bits.clone();
            for (i, b) in bits.iter().enumerate() {
                if (*b == 0) {
                    continue;
                }
                //     let zero_in_node = GraphIRNode {
                //         id: "zero_in".to_string(),
                //         tpe: UInt(1),
                //         node_type: crate::ir::graph_ir::GraphIRNodeType::Input,
                //     };
                //     let zero_in_node_ix = mod_g.graph.add_node(zero_in_node);
                //     net_namespace.insert(i, zero_in_node_ix);
                // }
                let b_name = format!("{}[{}]", name.clone(), i);
                let wire_node = GraphIRNode {
                    id: b_name,
                    tpe: UInt(1),
                    node_type: crate::ir::graph_ir::GraphIRNodeType::Wire,
                };
                let wire_node_ix = mod_g.add_node(wire_node);
                // add to net_namespace
                net_namespace.insert(*b, wire_node_ix);
            }
        }

        let zero_in_node = GraphIRNode {
            id: "zero_in".to_string(),
            tpe: UInt(1),
            node_type: crate::ir::graph_ir::GraphIRNodeType::Input,
        };
        let zero_in_node_ix = mod_g.graph.add_node(zero_in_node);
        net_namespace.insert(0, zero_in_node_ix);

        // 2. Add all lut2 cells to the graph with wires as inputs and outputs
        // iterate over all cells
        for c in m.cells.iter() {
            let cell_name = c.0.clone();
            let cell = c.1;
            let tpe = cell.type_.clone();
            let params = cell.parameters.clone();
            let mut input_port_names: Vec<_> = cell
                .port_directions
                .iter()
                .filter(|(_, v)| **v == "input")
                .map(|(k, _)| k.clone())
                .collect();
            let mut output_port_names: Vec<_> = cell
                .port_directions
                .iter()
                .filter(|(_, v)| **v == "output")
                .map(|(k, _)| k.clone())
                .collect();
            // sort the input and output port names
            input_port_names.sort();
            output_port_names.sort();

            let input_gathers: Vec<_> = input_port_names
                .iter()
                .enumerate()
                .map(|(_, p)| {
                    let inputs = cell.connections.get(p).unwrap().clone();
                    let input_nodes = inputs
                        .iter()
                        .map(|i| {
                            *net_namespace.get(i).unwrap_or_else(|| {
                                panic!("Could not find input {} for cell {}", i, cell_name)
                            })
                        })
                        .collect::<Vec<_>>();
                    let gather_width = input_nodes.len();
                    let gather_node = GraphIRNode {
                        id: format!("{}[{}]", cell_name.clone(), p),
                        tpe: UInt(gather_width as u64),
                        node_type: Gather(input_nodes.clone()),
                    };
                    let gather_nix = mod_g.add_node(gather_node);
                    for i in input_nodes {
                        mod_g.add_edge(i, gather_nix);
                    }
                    gather_nix
                })
                .collect();

            let output_scatters: Vec<_> = output_port_names
                .iter()
                .enumerate()
                .map(|(_, p)| {
                    let outputs = cell
                        .connections
                        .get(p)
                        .unwrap_or_else(|| {
                            panic!("No output port found for cell {}", cell_name);
                        })
                        .clone();
                    let output_nodes = outputs
                        .iter()
                        .map(|i| *net_namespace.get(i).unwrap())
                        .collect::<Vec<_>>();
                    let scatter_width = output_nodes.len();
                    let scatter_node = GraphIRNode {
                        id: format!("{}[{}]", cell_name.clone(), p),
                        tpe: UInt(scatter_width as u64),
                        node_type: Scatter(output_nodes.clone()),
                    };
                    let scatter_nix = mod_g.add_node(scatter_node);
                    for i in output_nodes {
                        mod_g.add_edge(scatter_nix, i);
                    }
                    scatter_nix
                })
                .collect();

            let inst = Instance {
                instance_name: tpe.to_string(),
                parameters: params,
                inputs: input_gathers.clone(),
                outputs: output_scatters.clone(),
            };
            let inst_node_ir = GraphIRNode {
                id: format!("{}[{}]", cell_name.clone(), "instA"),
                tpe: UInt(1),
                node_type: Inst(inst),
            };
            let inst_node_ix = mod_g.add_node(inst_node_ir);
            for i in input_gathers {
                mod_g.add_edge(i, inst_node_ix);
            }
            for o in output_scatters {
                mod_g.add_edge(inst_node_ix, o);
            }
        }

        for x in m.ports.iter() {
            let port_name = x.0.clone();
            let port = x.1;
            let width = port.bits.len();
            let port_node_ir = match port.direction.as_str() {
                "input" => GraphIRNode {
                    id: port_name.clone(),
                    tpe: UInt(width as u64),
                    node_type: Input,
                },
                "output" => GraphIRNode {
                    id: port_name.clone(),
                    tpe: UInt(width as u64),
                    node_type: crate::ir::graph_ir::GraphIRNodeType::Output,
                },
                _ => panic!("Only input and output ports are supported"),
            };
            let bits_node: Vec<_> = port
                .bits
                .iter()
                .map(|b| net_namespace.get(b))
                .filter(|b| b.is_some())
                .map(|b| *b.unwrap())
                .collect();
            // if (port_name == "io_sumOut") {
            //     println!("bits: {:?}", port.bits);
            //     println!("bits_node: {:?}", bits_node);
            // }
            let port_node_ix = mod_g.add_node(port_node_ir);
            match port.direction.as_str() {
                "input" => {
                    let scatter_node = GraphIRNode {
                        id: format!("{}_scatter", port_name),
                        tpe: UInt(1),
                        node_type: Scatter(bits_node.clone()),
                    };

                    let scatter_node_ix = mod_g.add_node(scatter_node);
                    mod_g.add_edge_ref(&port_node_ix, &scatter_node_ix);
                    bits_node.iter().for_each(|b| {
                        mod_g.add_edge_ref(&scatter_node_ix, b);
                    });
                }
                "output" => {
                    let gather_node = GraphIRNode {
                        id: format!("{}_gather", port_name),
                        tpe: UInt(1),
                        node_type: Gather(bits_node.clone()),
                    };
                    let gather_node_ix = mod_g.add_node(gather_node);
                    bits_node.iter().for_each(|b| {
                        mod_g.add_edge_ref(b, &gather_node_ix);
                    });
                    mod_g.add_edge_ref(&gather_node_ix, &port_node_ix);
                }
                _ => panic!("Only input and output ports are supported"),
            }
        }

        mod_g
    }
}
