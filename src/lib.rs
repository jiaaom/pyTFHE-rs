extern crate core;

pub mod backends;
mod build;
pub mod common;
pub mod error;
pub mod frontends;
pub mod ir;
pub mod passes;
pub mod runner;
mod tests;

use pyo3::prelude::*;

/// A Python module implemented in Rust. The name of this function must match
/// the `lib.name` setting in the `Cargo.toml`, else Python will not be able to
/// import the module.
#[pymodule]
fn tnfs(_py: Python<'_>, m: &PyModule) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(runner::scheduler::py_greedy_scheduler, m)?)
        .unwrap();
    m.add_function(wrap_pyfunction!(
        runner::lut_scheduler::py_lut_greedy_scheduler,
        m
    )?)
    .unwrap();
    Ok(())
}
