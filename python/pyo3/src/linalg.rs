//! The functions of the crate module `linalg`, in the f64 and f32 forms of the ctypes layer.

use pyo3::prelude::*;
use ricemath_combustion::Error;

use crate::call::{raise, read, read_f32, write_back};

/// The C parameter names of `solve_dense`.
const DENSE: &[&[&str]] = &[&["n"], &["a"], &["a_len"], &["b"], &["b_len"]];

/// The C library check before the crate call: `n * n` must not overflow.
fn dense<T: ricemath_combustion::Float>(n: usize, a: &mut [T], b: &mut [T]) -> Result<(), Error> {
    if n.checked_mul(n).is_none() {
        return Err(Error::InvalidInput {
            name: "a",
            reason: "matrix dimensions overflow",
        });
    }
    ricemath_combustion::solve_dense(n, a, b)
}

/// Solves a dimensionless dense system in place; b receives the solution. As in the ctypes layer,
/// `a` and `b` receive the native values with `a[:] = ...` and `b[:] = ...` before an error is
/// raised.
///
/// # Errors
///
/// The class of the ctypes layer for the same input.
#[pyfunction]
#[pyo3(signature = (n, a, b))]
pub fn solve_dense(
    py: Python<'_>,
    n: usize,
    a: &Bound<'_, PyAny>,
    b: &Bound<'_, PyAny>,
) -> PyResult<()> {
    let (mut va, mut vb) = (read(a)?, read(b)?);
    let result = py.detach(|| dense(n, &mut va, &mut vb));
    write_back(a, &va)?;
    write_back(b, &vb)?;
    result.map_err(|e| raise(py, &e, DENSE))
}

/// Solves a dimensionless dense system in place; b receives the solution. The f32 form.
///
/// # Errors
///
/// The class of the ctypes layer for the same input.
#[pyfunction]
#[pyo3(signature = (n, a, b))]
pub fn solve_dense_f32(
    py: Python<'_>,
    n: usize,
    a: &Bound<'_, PyAny>,
    b: &Bound<'_, PyAny>,
) -> PyResult<()> {
    let (mut va, mut vb) = (read_f32(a)?, read_f32(b)?);
    let result = py.detach(|| dense(n, &mut va, &mut vb));
    write_back(a, &va)?;
    write_back(b, &vb)?;
    result.map_err(|e| raise(py, &e, DENSE))
}

/// Adds the functions of this source module to the module.
///
/// # Errors
///
/// A Python error of the module.
pub fn register(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_function(wrap_pyfunction!(solve_dense, module)?)?;
    module.add_function(wrap_pyfunction!(solve_dense_f32, module)?)
}
