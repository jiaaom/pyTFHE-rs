use crate::error::MapError;
use crate::ir::graph_ir::ModuleGraph;

pub fn to_unary(mod_g: &mut ModuleGraph) -> Result<(), MapError> {
    // 1. make all tpe to 1 bit
    // 2. remove all constant tail
    // error on all other connection nodes
    Ok(())
}
