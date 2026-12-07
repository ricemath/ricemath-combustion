//! The pyo3 extension module `pyrmcombustion._native_pyo3` over the combustion crate.
//!
//! This first part holds the exception classes. They have the names, bases, fields and status
//! numbers of the ctypes layer (`python/pyrmcombustion/_errors.py`).
#![forbid(unsafe_code)]

pub mod errors;

use pyo3::prelude::*;

/// The module `pyrmcombustion._native_pyo3`.
#[pymodule]
#[pyo3(name = "_native_pyo3")]
fn native_pyo3(module: &Bound<'_, PyModule>) -> PyResult<()> {
    errors::register(module)
}
