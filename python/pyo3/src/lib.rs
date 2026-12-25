//! The pyo3 extension module `pyrmathcombustion._native_pyo3` over the combustion crate.
//!
//! This first part holds the exception classes. They have the names, bases, fields and status
//! numbers of the ctypes layer (`python/pyrmathcombustion/_errors.py`).
#![forbid(unsafe_code)]

//! The functions follow, one Rust file for each source module of the crate, with the names,
//! parameters and f64 and f32 forms of the ctypes layer (`python/pyrmathcombustion/_functions.py`).

pub mod call;
pub mod errors;
pub mod falloff;
pub mod keep;
pub mod linalg;
pub mod rocket_gamma;

use pyo3::prelude::*;

/// The module `pyrmathcombustion._native_pyo3`.
#[cfg_attr(not(feature = "free-threaded"), pymodule(name = "_native_pyo3"))]
#[cfg_attr(
    feature = "free-threaded",
    pymodule(name = "_native_pyo3", gil_used = false)
)]
fn native_pyo3(module: &Bound<'_, PyModule>) -> PyResult<()> {
    errors::register(module)?;
    call::register(module)?;
    falloff::register(module)?;
    rocket_gamma::register(module)?;
    linalg::register(module)
}
